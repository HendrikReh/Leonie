//! One fixed clock for the invitation, flight and landing. The pickups and
//! their visuals share positions, independent of the display frame rate.
use crate::{Journey, heart::ease, lumies::Lumie, movement::Goal, voice::Line};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub use crate::garden::ARCH;
include!("generated/island.rs");

pub const FLY: u64 = 385;
pub const DESCEND: u64 = FLY + 965;
pub const ARRIVE: u64 = DESCEND + 280;
pub const DUST: [Vec2; 8] = [
    vec2(-1.6, 0.),
    vec2(-1.68, 0.91),
    vec2(-1.15, 1.26),
    vec2(1.05, 1.25),
    vec2(1.82, 0.47),
    vec2(1.62, -0.83),
    vec2(0.61, -1.23),
    vec2(-1.4, -0.72),
];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IslandSave {
    pub here: bool,
    pub dust: u8,
    pub bloomed: bool,
    pub luna: bool,
    pub home: bool,
    pub gate: bool,
    pub bear: bool,
}

#[derive(Default, Clone, Copy)]
pub struct Passage {
    /// A replay of an already reached destination cannot move Continue.
    pub replaying: bool,
    pub(crate) route: crate::location::Route,
    pub dust: u8,
    pub bloomed: bool,
    pub bloom_tick: Option<u64>,
    pub first_bloom: Option<u64>,
    /// They know Professor Luna. Since then she lives at the Heart Tree.
    pub luna: bool,
    /// Fips has moved into his house on the tree, see homes.rs
    pub home: bool,
    /// The gate to the Whispering Woods is open, see gate.rs
    pub gate: bool,
    /// They know that the hill there is a sleeping bear, see glade.rs
    pub bear: bool,
    pub landed: Option<u64>,
    pub returned: bool,
    steering: Vec2,
    origin: Vec3,
}

/// A single completed reward, delivered within its fixed tick.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct DustCollected {
    pub tick: u64,
    pub index: usize,
    pub total: u32,
}

pub fn star(i: usize, t: u64) -> Vec3 {
    let v = DUST[i];
    SKY + vec3(
        v.x,
        v.y + 0.65,
        (t as f32 - FLY as f32 - 145. - i as f32 * 102.) * 0.085,
    )
}
pub fn island_floor(mut p: Vec3) -> Vec3 {
    // The blossoms reach over the edge. Whoever falls there drifts back in.
    let edge = EDGE_RADIUS + 1.3 * (p.y - 0.6).clamp(0., 1.);
    let d = (p - CENTER).xz().clamp_length_max(edge);
    p.x = CENTER.x + d.x;
    p.z = d.y;
    // The trunk ends in the crown. In the nest above it nothing stands in the way.
    let thick = TRUNK_RADIUS * ((6.6 - p.y) / 1.2).clamp(0., 1.);
    let trunk = (p - TREE).xz();
    if trunk.length() < thick {
        let v = trunk.try_normalize().unwrap_or(Vec2::Y) * thick;
        p.x = TREE.x + v.x;
        p.z = TREE.z + v.y;
    }
    p
}

impl Journey {
    pub fn travel_time(&self) -> Option<u64> {
        self.passage.start().map(|start| self.tick - start)
    }
    pub fn in_tunnel(&self) -> bool {
        self.location().transit == crate::location::Transit::Flight
    }
    pub fn at_tree(&self) -> bool {
        self.location().place == crate::location::Place::Island
    }
    /// They have been to the Heart Tree, so nobody has to show them the way.
    pub fn knows_tree(&self) -> bool {
        self.passage.returned || self.passage.bloomed || self.passage.dust != 0
    }
    pub fn arch_open(&self) -> f32 {
        if !self.enchanted() || !self.lumies.portal_ready() {
            return 0.;
        }
        self.lumies
            .age(Lumie::Fips, self.tick)
            .map_or(1., |age| ease(age as f32, 340., 540.))
    }
    pub fn try_portal(&mut self, dir: Vec2) {
        if self.access.island_blocked
            || self.arch_open() < 0.99
            || self.passage.start().is_some()
            || self.goal != Goal::Follow
            || self.magic.acting(self.tick)
            || self.player.feet.y > 1.5
            || dir.y >= -0.1
            || (self.player.feet.x - ARCH.x).abs() > 1.14
            || self.player.feet.z > ARCH.z + 0.42
            || self.player.feet.z < ARCH.z - 0.62
        {
            return;
        }
        self.passage.route = crate::location::Route::Portal(self.tick);
        self.passage.origin = self.player.feet;
        self.magic.press = None;
        self.magic.slamming = false;
        self.magic.spring = None;
        self.heart.pulse = None;
        self.heart.air_used = false;
        self.player.jumps.clear();
        self.player.speed = 0.;
        self.player.yaw = PI;
    }

    pub fn travel_step(&mut self, t: u64, dir: Vec2) {
        let was = self.player.feet;
        self.player.grounded = false;
        self.heart.glide = t >= FLY;
        self.player.feet = if t < FLY {
            let f = t as f32;
            self.passage
                .origin
                .lerp(ARCH + vec3(0., 0.02, 0.84), ease(f, 0., 72.))
                .lerp(ARCH + vec3(0., 0.36, -0.16), ease(f, 280., 385.))
        } else if t < DESCEND {
            let s = &mut self.passage.steering;
            *s = (*s + vec2(dir.x, -dir.y) * 0.041).clamp(vec2(-2.45, -1.57), vec2(2.45, 1.57));
            SKY + vec3(s.x, s.y, 0.)
        } else if t < ARRIVE {
            let u = ease(t as f32, DESCEND as f32, ARRIVE as f32);
            LAND + vec3(-2.44, 3.7, 4.6) * (1. - u)
        } else {
            self.passage.route = crate::location::Route::Island;
            self.passage.returned = false;
            self.passage.landed = Some(self.tick);
            self.climb = default();
            (self.homes, self.bud) = default();
            self.heart.glide = false;
            self.player.grounded = true;
            LAND
        };
        if (self.player.feet.x - was.x).abs() > 20. {
            self.player.previous = self.player.feet;
        }
    }
    /// The flight advances 0.085 m per tick and stars are 102 ticks apart.
    /// Their 1 m pickup spheres cannot overlap. Reserve the bit before publishing.
    pub(crate) fn collect_dust(&mut self) -> Option<DustCollected> {
        let t = self.travel_time()?;
        if !(FLY..DESCEND).contains(&t) {
            return None;
        }
        let center = self.player.feet + Vec3::Y * 0.65;
        let index = (0..DUST.len()).find(|&i| {
            self.passage.dust & (1 << i) == 0 && (star(i, t) - center).length_squared() < 1.
        })?;
        self.passage.dust |= 1 << index;
        Some(DustCollected {
            tick: self.tick,
            index,
            total: self.passage.dust.count_ones(),
        })
    }

    /// Keep pickups and the last safe checkpoint during a scene. Entry
    /// guards require that the new reveal was false when the scene began.
    pub(crate) fn checkpoint_passage(&self) -> Passage {
        use crate::timeline::Scene;
        let mut passage = self.passage;
        match self.story.map(|run| run.scene) {
            Some(Scene::MoveIn) => passage.home = false,
            Some(Scene::Gate) => passage.gate = false,
            Some(Scene::Bear) => passage.bear = false,
            _ => {}
        }
        passage
    }
    pub fn return_to_garden(&mut self) {
        // Asset failure can force a return between a reveal and its final tick.
        if self.story.is_some() {
            self.passage = self.checkpoint_passage();
            self.story = None;
            self.goal = Goal::Follow;
            self.luna = default();
            self.clearing = default();
        }
        self.passage.route = crate::location::Route::Local;
        self.climb = default();
        (self.homes, self.bud) = default();
        self.passage.returned = true;
        self.passage.landed = None;
        self.passage.bloom_tick = None;
        self.passage.steering = Vec2::ZERO;
        self.heart.pulse = None;
        self.magic.press = None;
        self.player.feet = self.content.spawn;
        self.player.previous = self.player.feet;
        self.heart.companion = self.player.feet + vec3(0.87, 0.58, 0.);
        self.player.speed = 0.;
        self.player.yaw = 0.;
    }
    pub fn tree_wave(&mut self, wave: crate::content::Pulse) {
        if self.wake_bud() {
            return; // In the nest the wave belongs to the bud alone.
        }
        if self.passage.island()
            && self
                .content
                .stone
                .reaction(crate::content::Target::HeartTree)
                .accepts(wave.mode, wave.origin.xz().distance(TREE.xz()), true)
        {
            if !self.passage.bloomed {
                self.passage.first_bloom = Some(self.tick);
            }
            self.passage.bloomed = true;
            self.passage.bloom_tick = Some(self.tick);
        }
    }
    pub fn travel_line(&self) -> Option<Line> {
        if let Some(t) = self.travel_time() {
            return Some(if t < FLY {
                Line::Invite
            } else if t < DESCEND {
                Line::Tunnel
            } else {
                Line::Island
            });
        }
        if self.passage.island() && self.goal != Goal::Hug {
            if self
                .passage
                .bloom_tick
                .is_some_and(|tick| self.tick - tick < 205)
            {
                return Some(Line::Bud);
            }
            if self.passage.bloom_tick.is_none()
                && self
                    .passage
                    .landed
                    .is_some_and(|tick| self.tick - tick < 340)
            {
                return Some(Line::Chapter);
            }
        }
        None
    }
    pub fn flight_camera(&self, t: u64) -> (Vec3, Vec3) {
        if t < FLY {
            let k = ease(t as f32, 255., 385.);
            (
                ARCH + vec3(0., 1.22, 0.),
                vec3(0., 1.22, 5.48) * (1. - k * 0.7),
            )
        } else if t < DESCEND {
            (SKY + Vec3::Y * 0.68, vec3(0., 0., 6.54))
        } else {
            let u = ease(t as f32, DESCEND as f32, ARRIVE as f32);
            (
                CENTER + vec3(0., ISLAND_FOCUS, 0.4),
                ISLAND_VIEW + vec3(0., 1.12, 12.) * (1. - u),
            )
        }
    }
    pub fn fips_position(&self, perch: Vec3, ahead: f32) -> Vec3 {
        let bob = Vec3::Y * (0.14 * (self.tick as f32 * 0.052).sin());
        if let Some(t) = self.travel_time() {
            if t < FLY {
                let goal = ARCH + vec3(-0.67, 1.6, 0.54) + bob
                    - Vec3::Z * ease(t as f32, 235., 320.) * 1.52;
                let from = self.fips_flight(perch, ahead);
                return from.lerp(goal, ease(t as f32, 0., 70.));
            }
            if t < DESCEND {
                return SKY + vec3(-0.88, 1.8, -1.31) + bob;
            }
            let v = ease(t as f32, DESCEND as f32, DESCEND as f32 + 145.);
            return LAND + vec3(-1.08, 0.57, -0.5) + vec3(0., 3., 1.7) * (1. - v) + bob;
        }
        if self.passage.island() {
            let u = self
                .passage
                .landed
                .map_or(1., |tick| ease((self.tick - tick) as f32, 0., 138.));
            let at = (LAND + vec3(-1.08, 0.57, -0.5) + bob).lerp(self.fips_flight(perch, ahead), u)
                + Vec3::Y * 4. * u * (1. - u);
            return self.way_home(Lumie::Fips, at, ahead);
        }
        self.fips_flight(perch, ahead)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ready() -> Journey {
        let mut j = Journey::checkpoint(true);
        j.lumies.rescue(Lumie::Fips, j.tick);
        j.tick += 700;
        j.player.feet = ARCH + Vec3::Z * 0.23;
        j
    }
    #[test]
    fn only_walking_into_the_arch_with_fips_starts_the_trip() {
        let mut j = ready();
        j.try_portal(Vec2::ZERO);
        j.try_portal(Vec2::Y);
        assert!(j.travel_time().is_none());
        j.lumies.saved = 6;
        j.magic.hearts = 127;
        j.try_portal(Vec2::NEG_Y);
        assert!(j.travel_time().is_none());
        j = ready();
        j.try_portal(Vec2::NEG_Y);
        assert_eq!(j.travel_time(), Some(0));
        assert_eq!(j.travel_line(), Some(Line::Invite));
        assert_eq!(j.interaction(), None);
    }
    #[test]
    fn idle_or_fully_steered_flights_land_safely_with_the_same_friends() {
        for steer in [false, true] {
            let mut j = ready();
            if steer {
                j.lumies.saved = 7;
            }
            j.try_portal(Vec2::NEG_Y);
            for t in 1..=ARRIVE {
                j.tick += 1;
                let axis = if steer && (FLY..DESCEND).contains(&t) {
                    let i = (((t - FLY) + 15) / 102).saturating_sub(1).min(7) as usize;
                    ((DUST[i] - j.passage.steering) * vec2(1., -1.) / 0.041).clamp_length_max(1.)
                } else {
                    Vec2::ZERO
                };
                j.travel_step(t, axis);
                j.collect_dust();
                assert_eq!(j.collect_dust(), None);
                j.follow();
                assert!(
                    j.player.feet.is_finite() && j.heart.companion.distance(j.player.feet) < 1.9
                );
                if t == FLY {
                    assert_eq!(j.travel_line(), Some(Line::Tunnel));
                }
                if t == DESCEND + 157 {
                    assert!(j.fips_position(Vec3::ZERO, 0.).y < j.player.feet.y);
                    assert_eq!(j.travel_line(), Some(Line::Island));
                }
            }
            assert!(j.passage.island() && j.player.grounded);
            assert_eq!(j.player.feet, LAND);
            assert_eq!(j.passage.dust, if steer { 255 } else { 0 });
            assert_eq!(j.lumies.saved, if steer { 7 } else { 1 });
            assert_eq!(j.travel_line(), Some(Line::Chapter));
            j.wave(false);
            assert!(!j.passage.bloomed);
            j.player.feet = CENTER;
            j.wave(false);
            assert!(j.passage.bloomed);
            let first = j.passage.first_bloom;
            j.tick += 400;
            j.wave(true);
            assert_eq!(j.passage.first_bloom, first);
            j.return_to_garden();
            assert!(j.enchanted() && j.passage.bloomed);
            assert_eq!(j.travel_time(), None);
            j.player.feet = ARCH;
            j.try_portal(Vec2::NEG_Y);
            assert_eq!(j.travel_time(), Some(0));
        }
    }
    #[test]
    fn island_keeps_feet_on_solid_ground_and_out_of_trunk() {
        for i in 0..360 {
            let a = (i as f32).to_radians();
            for p in [
                CENTER + vec3(a.sin(), 0., a.cos()) * 14.,
                TREE + vec3(a.cos(), 0., a.sin()) * 0.08,
            ] {
                let next = island_floor(p);
                assert!(next.distance(CENTER) < 5.86 && next.distance(TREE) > 1.03);
            }
        }
    }
}
