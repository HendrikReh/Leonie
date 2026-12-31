//! The tub full of magic foam in the bathroom. The foam is dry, so Leonie climbs in with
//! her clothes on and soap bubbles rise. Everything runs on the fixed clock.
use crate::{
    Journey, garden,
    heart::ease,
    home::{PIECES, Piece},
    movement::Goal,
};
use bevy::prelude::*;
use std::f32::consts::PI;

pub const TUB: Vec2 = vec2(3.2, 5.14);
pub const TUB_HALF: Vec2 = vec2(1., 0.53);
/// The foam lies as high as the edge of the tub.
pub const FOAM: f32 = 0.62;

/// Leonie's feet in the foam
const INSIDE: f32 = 0.12;
/// Ina's feet while she bathes, and in the hiding place, where only her nose looks out
pub const SEAT: f32 = 0.20;
pub const NEST: f32 = 0.06;
/// How far Leonie's feet get from the middle of the tub
const ROOM: Vec2 = vec2(0.52, 0.11);
/// Ticks for the way over the edge, and for sinking in from above
const CLIMB: u64 = 64;
const SINK: u64 = 24;
/// Whoever leans against the edge for so long climbs out.
const LEAN: u16 = 42;
/// The longest way of a bubble up to the ceiling
pub const RISE: u64 = 460;

/// A way into the foam or out of it
#[derive(Clone, Copy, Debug)]
struct Hop {
    start: u64,
    ticks: u64,
    from: Vec3,
    to: Vec3,
    inwards: bool,
}

#[derive(Default)]
pub struct Bath {
    hop: Option<Hop>,
    /// Since when Leonie is in the foam
    since: Option<u64>,
    /// Since when she has not moved in it
    rests: u64,
    lean: u16,
    /// The foam was stirred up from the first to the second tick. The bubbles of older
    /// times are still on their way up.
    stirred: Vec<(u64, u64)>,
    /// When she fell into the foam or climbed out of it
    pub splash: Option<(u64, bool)>,
}

/// Whether a place lies above the tub or closer than `reach` to it
pub fn over(p: Vec2, reach: f32) -> bool {
    ((p - TUB).abs() - TUB_HALF).max_element() < reach
}

/// The height at which Ina walks here. She hops over the edge and sinks into the foam.
pub fn rise(p: Vec2) -> f32 {
    let out = (p - TUB).abs() - TUB_HALF;
    let far = if out.max_element() > 0. {
        out.max(Vec2::ZERO).length()
    } else {
        out.max_element()
    };
    let sunk = ease(far, -0.05, -0.40);
    (FOAM + 0.05) * ease(far, 0.30, 0.05) * (1. - sunk) + NEST * sunk
}

impl Journey {
    /// In the foam, not on the way over the edge
    pub fn in_foam(&self) -> bool {
        self.bath.since.is_some() && self.bath.hop.is_none()
    }
    pub fn bathing(&self) -> bool {
        self.bath.since.is_some() || self.bath.hop.is_some()
    }
    /// How far Leonie has sat down in the foam
    pub fn soak(&self, ahead: f32) -> f32 {
        if !self.in_foam() || self.player.speed > 0.1 {
            return 0.;
        }
        ease((self.tick - self.bath.rests) as f32 + ahead, 4., 46.)
    }
    /// How much deeper she sinks than she sits on a floor. She bathes up to her
    /// shoulders. In a hiding place only her nose and her hat look out.
    pub fn foam_depth(&self, ahead: f32) -> f32 {
        self.soak(ahead) * (0.26 * self.ducked(ahead) - 0.14)
    }

    /// Right beside the tub with free hands or a friend in her arms
    pub(crate) fn at_tub(&self) -> bool {
        !self.outside()
            && self.player.feet.y < 0.2
            && self.bricks.carried.is_none()
            && over(self.player.feet.xz(), 0.66)
    }
    pub(crate) fn hop_in(&mut self) {
        self.sink_from(self.player.feet, CLIMB);
    }
    /// She has landed on the foam, which carries nobody.
    pub(crate) fn sink_in(&mut self) {
        let soft = self.player.grounded
            && self.bricks.carried.is_none()
            && self.goal != Goal::Hug
            && !self.bathing()
            && over(self.player.feet.xz(), 0.05)
            && !garden::outdoors(self.player.feet)
            && (self.player.feet.y - FOAM).abs() < 0.06;
        if soft {
            self.sink_from(self.player.feet, SINK);
        }
    }
    fn sink_from(&mut self, from: Vec3, ticks: u64) {
        let to = from.xz().clamp(TUB - ROOM, TUB + ROOM);
        self.leave_ground(Hop {
            start: self.tick,
            ticks,
            from,
            to: vec3(to.x, INSIDE, to.y),
            inwards: true,
        });
    }
    /// Over the edge, where there is room: to the side she leans to, else to the front
    pub(crate) fn hop_out(&mut self, stick: Vec2) {
        let front = |x: f32| {
            let most = TUB_HALF.x - 0.3;
            let x = x.clamp(TUB.x - most, TUB.x + most);
            vec2(x, TUB.y + TUB_HALF.y + 0.40)
        };
        let end = |s: f32| TUB + vec2(s * (TUB_HALF.x + 0.40), 0.2);
        let x = self.player.feet.x;
        let mut ways = vec![front(x), front(x - 0.7), front(x + 0.7), end(-1.), end(1.)];
        if stick.x.abs() > 0.5 && stick.x.abs() > stick.y.abs() {
            ways.insert(0, end(stick.x.signum()));
        }
        let clear = |p: Vec2| {
            let gap = |q: &Piece| ((p - q.at).abs() - q.size * 0.5).max_element();
            PIECES.iter().all(|q| gap(q) > 0.32)
        };
        let free = |p: &Vec2| self.home.contains(*p) && clear(*p) && !self.bricks.blocks(*p, 0.3);
        let to = ways.iter().copied().find(free).unwrap_or(ways[0]);
        self.leave_ground(Hop {
            start: self.tick,
            ticks: CLIMB,
            from: self.player.feet,
            to: vec3(to.x, 0.01, to.y),
            inwards: false,
        });
        self.bath.splash = Some((self.tick, false));
    }
    fn leave_ground(&mut self, hop: Hop) {
        self.halt();
        let way = hop.to.xz() - hop.from.xz();
        if way.length() > 0.1 {
            self.player.yaw = way.x.atan2(way.y);
        }
        self.bath.since = None;
        self.bath.hop = Some(hop);
    }

    /// One tick in the foam or on the way over the edge. `leave` is a wish to get out.
    pub(crate) fn bathe(&mut self, stick: Vec2, leave: bool) {
        if let Some(hop) = self.bath.hop {
            self.hop_on(hop);
            return;
        }
        let Some(since) = self.bath.since else { return };
        self.player.grounded = true;
        // The end of a round calls her out.
        if leave || self.called_out() && self.tick > since + 70 {
            self.hop_out(stick);
            return;
        }
        let v = stick * 1.3;
        let wish = self.player.feet.xz() + v * 0.01;
        let next = wish.clamp(TUB - ROOM, TUB + ROOM);
        self.bath.lean = if stick.length() > 0.5 && next.distance(self.player.feet.xz()) < 0.002 {
            self.bath.lean + 1
        } else {
            0
        };
        // The wall is behind her.
        if self.bath.lean > LEAN && (stick.y > 0.3 || stick.x.abs() > 0.7) {
            self.hop_out(stick);
            return;
        }
        self.player.feet = vec3(next.x, INSIDE, next.y);
        self.player.speed = if v.length() > 0.15 { v.length() } else { 0. };
        let to = if self.player.speed > 0.1 {
            self.bath.rests = self.tick;
            self.player.step += self.player.speed * 0.032;
            self.stir(60);
            v.x.atan2(v.y)
        } else {
            self.look.bearing()
        };
        let turn = to - self.player.yaw;
        self.player.yaw += turn.sin().atan2(turn.cos()) * 0.12;
    }
    fn hop_on(&mut self, hop: Hop) {
        let t = ((self.tick - hop.start) as f32 / hop.ticks as f32).min(1.);
        // Up beside the edge, over it and down behind it
        let along = if hop.ticks == SINK {
            t
        } else {
            ease(t, 0.12, 0.88)
        };
        let lift = if hop.ticks == SINK {
            0.
        } else {
            let top = FOAM + 0.16 - hop.from.y.lerp(hop.to.y, 0.5);
            top * (PI * ease(t, 0., 1.)).sin().max(0.).powf(0.6)
        };
        self.player.feet = hop.from.lerp(hop.to, along);
        self.player.feet.y = hop.from.y.lerp(hop.to.y, along) + lift;
        self.player.grounded = t >= 1.;
        self.player.speed = 0.;
        if t < 1. {
            return;
        }
        self.player.feet = hop.to;
        self.bath.hop = None;
        self.bath.lean = 0;
        if hop.inwards {
            self.bath.since = Some(self.tick);
            self.bath.rests = self.tick;
            self.bath.splash = Some((self.tick, true));
        }
        self.stir(if hop.inwards { 260 } else { 120 });
    }
    /// Bubbles rise from now on for so many ticks.
    fn stir(&mut self, ticks: u64) {
        let (now, to) = (self.tick, self.tick + ticks);
        self.bath.stirred.retain(|s| s.1 + RISE > now);
        match self.bath.stirred.last_mut() {
            Some(last) if last.1 >= now => last.1 = last.1.max(to),
            _ => self.bath.stirred.push((now, to)),
        }
    }
    /// Whether a bubble rose from the foam at this moment
    pub fn frothy(&self, birth: f32) -> bool {
        let within = |s: &(u64, u64)| (s.0 as f32..=s.1 as f32).contains(&birth);
        self.bath.stirred.iter().any(within)
    }
    /// How far the foam bulges and sways after somebody fell into it or climbed out
    pub fn sway(&self, ahead: f32) -> f32 {
        let Some((t, inwards)) = self.bath.splash else {
            return 0.;
        };
        let t = ((self.tick - t) as f32 + ahead) * 0.01;
        let wave = (-t * 2.2).exp() * (t * 9.5).cos() * (t * 12.).min(1.);
        wave * if inwards { 1. } else { -0.6 }
    }
    /// Ina sits beside her in the foam. Her place and how high her feet are
    pub(crate) fn ina_in_foam(&self) -> Option<Vec2> {
        self.in_foam().then(|| {
            let side = if self.player.feet.x > TUB.x { -1. } else { 1. };
            vec2(
                (self.player.feet.x + side * 0.72).clamp(TUB.x - 0.62, TUB.x + 0.62),
                TUB.y,
            )
        })
    }

    /// Puts Leonie into the foam for the gallery and the tests.
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage_bath(&mut self) {
        self.player.feet = vec3(TUB.x, INSIDE, TUB.y);
        self.player.previous = self.player.feet;
        self.player.grounded = true;
        self.player.speed = 0.;
        self.bath.hop = None;
        self.bath.since = Some(self.tick);
        self.bath.rests = self.tick;
        self.stir(400);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::Home;

    fn beside() -> Journey {
        let mut g = Journey {
            tick: 1000,
            ..default()
        };
        g.player.feet = vec3(3.1, 0.01, 6.1);
        g
    }
    fn wait(g: &mut Journey, ticks: u32, stick: Vec2) {
        for _ in 0..ticks {
            g.tick += 1;
            g.bathe(stick, false);
        }
    }

    #[test]
    fn leonie_climbs_in_sits_down_and_gets_out_again() {
        let mut g = beside();
        assert!(g.at_tub() && !g.bathing());
        g.hop_in();
        let mut top = 0f32;
        for _ in 0..CLIMB {
            let was = g.player.feet;
            wait(&mut g, 1, Vec2::ZERO);
            assert!(
                g.player.feet.distance(was) < 0.09,
                "{was} {}",
                g.player.feet
            );
            top = top.max(g.player.feet.y);
            // She never cuts through the edge.
            if !over(g.player.feet.xz(), 0.) && over(g.player.feet.xz(), 0.12) {
                assert!(g.player.feet.y > 0.4, "{}", g.player.feet);
            }
        }
        assert!(
            g.in_foam() && g.player.grounded && (0.7..1.0).contains(&top),
            "{top}"
        );
        assert_eq!(g.bath.splash.map(|s| s.1), Some(true));
        wait(&mut g, 60, Vec2::ZERO);
        assert_eq!(g.soak(0.), 1.);
        // Wading keeps her in the tub, leaning against its edge leads out.
        wait(&mut g, 30, Vec2::X);
        assert!(g.in_foam() && g.soak(0.) == 0. && over(g.player.feet.xz(), -0.3));
        wait(&mut g, 30, Vec2::ZERO);
        wait(&mut g, 60, Vec2::Y);
        assert!(!g.in_foam());
        wait(&mut g, CLIMB as u32, Vec2::ZERO);
        assert!(!g.bathing() && g.player.grounded && g.player.feet.y == 0.01);
        assert!(Home::default().contains(g.player.feet.xz()) && !over(g.player.feet.xz(), 0.3));
    }

    #[test]
    fn foam_carries_nobody_but_a_builder() {
        let mut g = beside();
        g.player.feet = vec3(3.4, FOAM + 0.01, 5.2);
        g.sink_in();
        assert!(g.bathing());
        wait(&mut g, SINK as u32, Vec2::ZERO);
        assert!(g.in_foam());
        let mut g = beside();
        g.player.feet = vec3(3.4, FOAM + 0.01, 5.2);
        g.bricks.fetch();
        g.sink_in();
        assert!(!g.bathing());
    }

    #[test]
    fn every_way_out_of_the_tub_has_a_free_place() {
        for (x, stick) in [
            (2.7, Vec2::ZERO),
            (3.2, Vec2::Y),
            (3.7, Vec2::ZERO),
            (2.7, -Vec2::X),
            (3.7, Vec2::X),
        ] {
            let mut g = beside();
            g.stage_bath();
            g.player.feet.x = x;
            g.hop_out(stick);
            wait(&mut g, CLIMB as u32, Vec2::ZERO);
            let p = g.player.feet.xz();
            assert!(g.home.contains(p), "{p}");
            for piece in PIECES {
                let gap = ((p - piece.at).abs() - piece.size * 0.5).max_element();
                assert!(gap > 0.3, "{p} {}", piece.at);
            }
        }
    }

    #[test]
    fn ina_hops_over_the_edge() {
        assert_eq!(rise(TUB), NEST);
        assert!(rise(TUB + Vec2::Y * (TUB_HALF.y + 0.02)) > FOAM);
        assert_eq!(rise(TUB + Vec2::Y * 1.), 0.);
        assert_eq!(rise(vec2(-3., 6.)), 0.);
    }
}
