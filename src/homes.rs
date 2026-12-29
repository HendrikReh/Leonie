//! The Lumies find a home in the Heart Tree. Fips moves into a house with a
//! blossom for a hat as soon as Leonie reaches the resting place. A bubble of dew
//! at the roots waits for Blubbi and a tiny door in the trunk for Knöpfchen. They
//! come along when they have been rescued, today or on another day.
//!
//! On the island they live there. In the garden they fly along as before.
use crate::{
    Journey,
    climb::REST,
    glide::noise,
    heart::ease,
    lumies::Lumie,
    luna::{curve, toward, turn, while_},
    movement::Goal,
    portal::TREE,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub const LENGTH: u64 = 640;
/// Start and end of Ina's sentence
pub const WORDS: (u64, u64, &str) = (40, 600, "Fips, schau mal! Ein Haus für dich!");
/// Fips flies off to look at it, and then it is his.
pub const OFF: u64 = 150;
pub const IN: u64 = 430;

const fn by(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(TREE.x + x, y, TREE.z + z)
}
/// The house stands beside the resting place, just where Fussel has taken the
/// blossom, and looks at whoever comes up.
pub const HOUSE: Vec3 = by(-3.76, 2.88, 0.92);
pub const HOUSE_SIZE: f32 = 1.25;
pub const HOUSE_YAW: f32 = -1.15;
/// The leaves between the roots, and how far above them the bubble floats
pub const NEST: Vec3 = by(1.42, 0., 1.28);
pub const BUBBLE: f32 = 0.56;
/// The door in the trunk, as art/insel/krone.py prints it
pub const DOOR: Vec3 = by(0.10, 0.98, 0.653);
pub const DOOR_YAW: f32 = 0.351;

const MARK: Vec3 = by(-5.55, 2.91, 0.55);
const INA: Vec3 = by(-4.85, 3.78, -0.42);
const VIEW: [(Vec3, Vec3); 2] = [
    (by(-4.45, 3.75, 0.20), vec3(-2.1, 0.80, 5.1)),
    (by(-4.15, 3.50, 0.55), vec3(-2.1, 0.45, 3.3)),
];
const DT: f32 = 0.01;

#[derive(Default)]
pub struct Homes {
    start: Option<u64>,
    /// When Fips moved in, for the others who follow him
    moved: Option<u64>,
}

/// Somebody at home, or on the way there
#[derive(Clone, Copy, Debug)]
pub struct Lodging {
    pub at: Vec3,
    pub size: f32,
    pub yaw: f32,
    /// 0 still with the others, 1 at home
    pub share: f32,
    /// Height of the bow on the way there
    pub bow: f32,
}

fn doorway(out: f32) -> Vec3 {
    HOUSE + Quat::from_rotation_y(HOUSE_YAW) * vec3(0., 0.40, out) * HOUSE_SIZE
}

/// Nobody walks through a house or a bubble.
pub fn around(mut p: Vec3) -> Vec3 {
    for (middle, r, low, high) in [(HOUSE, 0.66, 2.0, 4.0), (NEST, 0.72, -1., 0.85)] {
        let away = (p - middle).xz();
        let near = away.length();
        if (low..high).contains(&p.y) && near < r {
            let out = away.try_normalize().unwrap_or(Vec2::NEG_X);
            p += vec3(out.x, 0., out.y) * (r - near).min(0.06);
        }
    }
    p
}

impl Journey {
    /// Ticks since Ina has seen the house
    pub fn moving(&self) -> Option<u64> {
        self.homes.start.map(|start| self.tick - start)
    }
    pub(crate) fn try_moving(&mut self) {
        if self.passage.home
            || !self.passage.luna
            || self.moving().is_some()
            || !self.lumies.has(Lumie::Fips)
            || self.climb.on != Some(REST)
            || !self.grounded
            || self.goal != Goal::Follow
        {
            return;
        }
        self.homes.start = Some(self.tick);
        self.magic.press = None;
        self.heart.glide = false;
        self.halt();
    }
    /// One tick of the scene at the resting place
    pub(crate) fn move_in(&mut self, t: u64) {
        if t == IN {
            self.passage.home = true;
            self.homes.moved = Some(self.tick);
        }
        if t >= LENGTH {
            self.homes.start = None;
            self.speed = 0.;
            return;
        }
        let look = self.lodging(Lumie::Fips, 0.).map_or(HOUSE, |f| f.at);
        self.step_to(MARK, look);
    }
    /// Leonie takes her place in a scene and looks at something.
    pub(crate) fn step_to(&mut self, mark: Vec3, look: Vec3) {
        let way = (mark - self.feet).xz();
        let v = if way.length() < 0.04 {
            Vec2::ZERO
        } else {
            (way * 5.).clamp_length(0.5, 3.2)
        };
        self.feet += vec3(v.x, 0., v.y) * DT;
        self.feet.y += (mark.y - self.feet.y) * 0.2;
        self.speed = v.length();
        let (yaw, haste) = if self.speed > 0. {
            (v.x.atan2(v.y), 0.2)
        } else {
            (toward(self.feet, look), 0.09)
        };
        self.yaw = turn(self.yaw, yaw, haste);
        self.step += self.speed * DT * 3.2;
    }
    pub(crate) fn ina_shows_the_house(&self) -> Option<(Vec3, f32)> {
        self.moving()?;
        let fips = self.lodging(Lumie::Fips, 0.).map_or(HOUSE, |f| f.at);
        Some((INA, toward(self.heart.companion, fips.lerp(HOUSE, 0.5))))
    }
    pub(crate) fn house_camera(&self, t: f32) -> (Vec3, Vec3) {
        let u = ease(t, OFF as f32 + 120., IN as f32 + 30.);
        let [a, b] = VIEW;
        (a.0.lerp(b.0, u), a.1.lerp(b.1, u))
    }

    /// Whether this place in the tree has found its owner
    pub fn lives(&self, who: Lumie) -> bool {
        self.passage.home && self.passage.island && self.lumies.has(who)
    }
    /// Where a Lumie is at home, and how far it has come
    pub fn lodging(&self, who: Lumie, ahead: f32) -> Option<Lodging> {
        if who == Lumie::Fips
            && let Some(t) = self.moving().filter(|t| *t < IN)
        {
            return Some(self.first_look(t as f32 + ahead));
        }
        if !self.lives(who) {
            return None;
        }
        let now = self.tick as f32 + ahead;
        let since = |tick: Option<u64>| tick.map_or(f32::MAX, |start| now - start as f32);
        // After every flight they come along to the landing place first.
        let age = match self.homes.moved {
            Some(_) if who == Lumie::Fips => f32::MAX,
            moved => since(self.passage.landed).min(since(moved)),
        };
        let share = match who {
            Lumie::Fips => ease(age, 150., 380.),
            Lumie::Blubbi => ease(age, 110., 340.),
            Lumie::Knoepfchen => ease(age, 80., 230.),
        };
        let s = now * DT;
        Some(match who {
            Lumie::Fips => {
                // Out of the door for a look when Leonie is close to him
                let near = 1. - ease(self.feet.distance(HOUSE), 1.8, 3.2);
                let nod = 0.03 * (s * 2.3).sin() + 0.10 * near * (s * 4.1).sin().abs();
                let look = toward(HOUSE, self.feet) - HOUSE_YAW;
                let look = ((look + PI).rem_euclid(TAU) - PI).clamp(-0.6, 0.6);
                Lodging {
                    at: doorway(0.30 + 0.12 * near) + Vec3::Y * nod,
                    size: 0.52,
                    yaw: HOUSE_YAW + look * near,
                    share,
                    bow: 2.4,
                }
            }
            Lumie::Blubbi => {
                // Slow rounds in his bubble
                let a = s * 0.62;
                Lodging {
                    at: NEST
                        + vec3(
                            0.10 * a.sin(),
                            BUBBLE - 0.03 + 0.05 * (s * 1.7).sin(),
                            0.05 * a.cos(),
                        ),
                    size: 0.60,
                    yaw: 1.05 * a.cos(),
                    share,
                    bow: 2.4,
                }
            }
            Lumie::Knoepfchen => {
                let out = self.peek(ahead);
                let front = Quat::from_rotation_y(DOOR_YAW);
                let hop = 0.03 * (s * 5.2).sin().abs() * out;
                Lodging {
                    at: DOOR + front * vec3(0.02, -0.06 + hop, -0.10 + 0.27 * out),
                    size: 0.10 + 0.34 * out,
                    yaw: DOOR_YAW + 0.35 * (s * 1.3).sin(),
                    share,
                    bow: 2.4,
                }
            }
        })
    }
    /// Fips once around his house and in through the door
    fn first_look(&self, t: f32) -> Lodging {
        let head = self.heart.companion + Vec3::Y * 0.5;
        let way = [
            head,
            by(-4.70, 4.90, 0.60),
            by(-3.70, 4.85, 1.65),
            by(-2.60, 4.45, 0.95),
            by(-3.25, 4.75, -0.05),
            by(-4.45, 4.10, 0.30),
            doorway(0.75),
            doorway(0.30),
        ];
        let u = ((t - OFF as f32) / (IN - OFF) as f32).clamp(0., 1.);
        let u = u + 0.09 * (u * PI).sin() * (1. - u);
        let ahead = toward(curve(&way, u - 0.03), curve(&way, u + 0.03));
        // He flies in backwards, so that he looks out at once.
        let home = ease(t, IN as f32 - 60., IN as f32 - 15.);
        Lodging {
            at: curve(&way, u),
            size: 0.64 - 0.12 * ease(t, IN as f32 - 70., IN as f32),
            yaw: turn(ahead, HOUSE_YAW, home),
            share: ease(t, OFF as f32 - 20., OFF as f32 + 20.),
            bow: 0.,
        }
    }

    /// How far Knöpfchen looks out of his door: 1 when Leonie is close, and now
    /// and then just because
    pub fn peek(&self, ahead: f32) -> f32 {
        if !self.lives(Lumie::Knoepfchen) {
            return 0.;
        }
        let near = 1. - ease(self.feet.distance(DOOR.with_y(0.)), 2.1, 2.9);
        let now = self.tick as f32 + ahead;
        let round = (now / 1100.).floor();
        let early = 500. * noise(round as u32 ^ 0x2b);
        let t = now - round * 1100. - early;
        near.max(while_(t, 100., 135., 330., 360.))
    }
    /// How wide his door stands open. An empty one is ajar.
    pub fn door_ajar(&self, ahead: f32) -> f32 {
        match self.lodging(Lumie::Knoepfchen, ahead) {
            // It waits for him until he is through.
            Some(l) => self.peek(ahead).max(1. - ease(l.share, 0.96, 1.)).max(0.02),
            None => 0.22,
        }
    }
    /// The places grow together with the way up.
    pub fn places(&self) -> f32 {
        self.opened(REST)
    }

    /// Sets up a moment of the scene for the gallery and the tests.
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage_house(&mut self, ticks: u64) {
        self.feet = crate::climb::perch(REST).at + Vec3::Y * 0.01;
        self.previous = self.feet;
        self.heart.companion = self.feet + vec3(0., 0.58, -0.88);
        self.goal = Goal::Follow;
        self.arrive(REST);
        self.try_moving();
        for _ in 0..ticks {
            self.tick += 1;
            self.previous = self.feet;
            if let Some(t) = self.moving() {
                self.move_in(t);
            }
            self.follow();
            self.flutter();
        }
    }
}

#[cfg(test)]
mod tests;
