//! The playground behind the rose arch: a swing for two, a tower with five ways
//! up and down, and a sandbox. Nothing here counts points or can be done wrong.
//! art/spielplatz/build.py reads the measurements below.
use crate::{
    Journey,
    garden::{X, Z, at},
};
use bevy::prelude::*;
use std::f32::consts::PI;

mod ina;
pub mod sand;
pub mod show;
#[cfg(test)]
mod tests;

pub use ina::Fun;
pub use sand::Sandbox;

pub const ARCH: Vec3 = at(10.4, 0., -0.9);
/// The arch looks towards somebody who comes from the pond.
pub const ARCH_TURN: f32 = -0.69;
/// Middle of the beam. The seats swing along x, the beam runs along z.
pub const SWING: Vec3 = at(14.1, 2.75, 2.2);
pub const ROPE: f32 = 2.25;
/// Distance of both seats from the middle of the beam
pub const SEAT: f32 = 0.85;
pub const TOWER: Vec3 = at(17.2, 0., -3.0);
pub const DECK: f32 = 1.9;
pub const DECK_HALF: Vec2 = vec2(1.2, 1.0);
/// Heights of the slide every half metre from the edge of the deck
pub const CHUTE: [f32; 9] = [1.90, 1.80, 1.47, 1.28, 1.00, 0.62, 0.42, 0.28, 0.24];
pub const CHUTE_STEP: f32 = 0.5;
/// Where the ladder and the net begin and end, from the middle of the tower
pub const LADDER_X: f32 = -0.6;
pub const NET_X: f32 = 0.6;
pub const NET_FOOT: f32 = 2.0;
/// The two rails to hang from: height, distance of the first grip and length
pub const RAIL: f32 = 2.75;
pub const RAIL_Z: f32 = -0.45;
pub const RAIL_LONG: f32 = 2.6;
/// The pole, from the middle of the tower
pub const POLE: Vec2 = vec2(1.72, 0.55);
pub const SAND: Vec3 = at(18.9, 0., 4.0);
pub const SAND_HALF: Vec2 = vec2(2.1, 1.55);
pub const SAND_TOP: f32 = 0.10;
pub const RIM: f32 = 0.20;

/// How far the feet sit below the rails while she hangs from them
const REACH: f32 = 1.09;
const CHUTE_END: f32 = (CHUTE.len() - 1) as f32 * CHUTE_STEP;
/// Leonie steps up this far by herself.
const STEP: f32 = 0.35;
const PULL: f32 = 11.;
/// The swing never goes over the top.
const HIGHEST: f32 = 1.22;

/// Everything Leonie can use here
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Play {
    Swing(usize),
    Ladder {
        up: bool,
    },
    Net {
        up: bool,
    },
    Rails {
        home: bool,
    },
    Pole,
    Chute,
    /// Press a mould into the sand
    Bake,
    /// Decorate the cake in front of her
    Adorn,
    /// Scoop with the shovel
    Dig,
    /// Hide the treasures again
    Hide,
}
use Play::*;

impl Play {
    pub fn climbs(self) -> bool {
        matches!(self, Ladder { .. } | Net { .. })
    }
    pub fn digs(self) -> bool {
        matches!(self, Bake | Adorn | Dig | Hide)
    }
}

/// One use of a toy, from getting on until she stands again
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    pub kind: Play,
    pub from: Vec3,
    pub age: u32,
    /// Way along the ladder, the rails or the slide
    pub s: f32,
    pub v: f32,
    /// Goes on by itself, or slows down to get off the swing
    pub auto: bool,
}
impl Ride {
    fn new(kind: Play, from: Vec3) -> Self {
        Self {
            kind,
            from,
            age: 0,
            s: 0.,
            v: 0.,
            auto: true,
        }
    }
    /// 0 while she gets hold of it, then 1
    pub fn hold(&self) -> f32 {
        smooth(self.age as f32 / 26.)
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Pendulum {
    pub angle: f32,
    pub rate: f32,
}
impl Pendulum {
    fn step(&mut self, push: f32, brake: f32) {
        let dt = 0.01;
        let share = self.power();
        let push = if share < 1. { push } else { 0. };
        self.rate += (push - PULL / ROPE * self.angle.sin() - (0.05 + brake) * self.rate) * dt;
        self.angle += self.rate * dt;
        if self.angle.abs() > HIGHEST {
            self.angle = self.angle.clamp(-HIGHEST, HIGHEST);
            self.rate *= 0.5;
        }
    }
    /// Share of the full swing
    pub fn power(&self) -> f32 {
        let full = PULL / ROPE * (1. - HIGHEST.cos());
        (0.5 * self.rate * self.rate + PULL / ROPE * (1. - self.angle.cos())) / full
    }
    /// Highest angle of this swing
    pub fn reach(&self) -> f32 {
        (1. - self.power().min(1.) * (1. - HIGHEST.cos())).acos()
    }
}

#[derive(Default)]
pub struct Playground {
    pub swings: [Pendulum; 2],
    pub sand: Sandbox,
    /// Speed that a jump from the swing takes along
    pub fling: Vec2,
    /// What Ina does by herself, and since when
    pub fun: Option<(Fun, u64)>,
    idle: u16,
    /// Way of Ina down the slide
    run: f32,
    pub leapt: Option<u64>,
    /// Ticks of standing on the slide
    still: u8,
}

fn smooth(t: f32) -> f32 {
    crate::heart::ease(t, 0., 1.)
}

/// From the garden's middle, like every measurement of the garden scripts
pub fn local(p: Vec3) -> Vec2 {
    p.xz() - vec2(X, Z)
}
fn beside(p: Vec2, c: Vec3, half: Vec2) -> bool {
    (p - c.xz()).abs().cmple(half).all()
}

/// The meadow of the playground and the way through the arch
pub fn contains(p: Vec2) -> bool {
    let q = p - vec2(X, Z);
    let within =
        |x: [f32; 2], z: [f32; 2]| (x[0]..=x[1]).contains(&q.x) && (z[0]..=z[1]).contains(&q.y);
    within([11.2, 21.9], [-4.9, 6.3]) || within([8.8, 11.4], [-2.05, 0.25])
}
pub fn area(p: Vec3) -> bool {
    local(p).x > 9.8 && contains(p.xz())
}

/// Catmull-Rom through the measured heights, the same curve as in Blender
pub fn chute(u: f32) -> f32 {
    let f = (u / CHUTE_STEP).clamp(0., (CHUTE.len() - 1) as f32);
    let i = (f as usize).min(CHUTE.len() - 2);
    let t = f - i as f32;
    let get = |k: usize| CHUTE[k.min(CHUTE.len() - 1)];
    let (a, b, c, d) = (get(i.saturating_sub(1)), get(i), get(i + 1), get(i + 2));
    let (m, n) = ((c - a) * 0.5, (d - b) * 0.5);
    let (t2, t3) = (t * t, t * t * t);
    b * (2. * t3 - 3. * t2 + 1.) + m * (t3 - 2. * t2 + t) + c * (3. * t2 - 2. * t3) + n * (t3 - t2)
}
fn chute_slope(u: f32) -> f32 {
    (chute(u + 0.04) - chute(u - 0.04)) / 0.08
}
/// Point on the slide, `u` metres from the deck
pub fn chute_point(u: f32) -> Vec3 {
    TOWER + vec3(-DECK_HALF.x - u, chute(u), 0.)
}

/// Height of whatever is under the feet, as far as she can step on it
pub fn floor(p: Vec3) -> f32 {
    let d = p.xz() - TOWER.xz();
    let mut floor = 0_f32;
    let mut offer = |height: f32| {
        if height <= p.y + STEP {
            floor = floor.max(height);
        }
    };
    if beside(p.xz(), TOWER, DECK_HALF + 0.14) {
        offer(DECK);
    }
    let u = -d.x - DECK_HALF.x;
    if (0. ..=CHUTE_END + 0.12).contains(&u) && d.y.abs() <= 0.60 {
        offer(chute(u));
    }
    let edge = (p.xz() - SAND.xz()).abs() - SAND_HALF;
    let out = edge.max_element();
    if out < -0.22 {
        offer(SAND_TOP);
    } else if out < 0.22 {
        // The rim is round, nobody stumbles over it.
        offer(RIM * smooth((0.22 - out.abs()) / 0.16).max(if out < 0. { 0.5 } else { 0. }));
    }
    floor
}
pub fn on_deck(p: Vec3) -> bool {
    p.y > DECK - 0.1 && beside(p.xz(), TOWER, DECK_HALF + 0.14)
}
pub fn in_sand(p: Vec3) -> bool {
    p.y < 0.6 && beside(p.xz(), SAND, SAND_HALF + 0.1)
}
/// Where a friend can sit down
pub fn seat(p: Vec2) -> bool {
    let y = floor(p.extend(0.).xzy());
    contains(p)
        && p.distance(ARCH.xz()) > 1.5
        && y <= SAND_TOP
        && !beside(p, TOWER, DECK_HALF + 0.5)
        && !beside(p, TOWER + vec3(-3.2, 0., 0.), vec2(2.2, 0.85))
        && !beside(p, SWING, vec2(2.4, 2.1))
}

pub fn pivot(seat: usize) -> Vec3 {
    SWING + Vec3::Z * if seat == 0 { SEAT } else { -SEAT }
}
impl Playground {
    /// Top of a seat at this moment
    pub fn board(&self, seat: usize) -> Vec3 {
        let a = self.swings[seat].angle;
        pivot(seat) + vec3(a.sin(), -a.cos(), 0.) * ROPE
    }
}

/// Start and end of the climb at the front of the tower, up to the deck
fn climb(kind: Play) -> [Vec3; 3] {
    let edge = TOWER.z + DECK_HALF.y;
    match kind {
        Net { .. } => {
            let x = TOWER.x + NET_X;
            [
                vec3(x, 0.02, TOWER.z + NET_FOOT + 0.10),
                vec3(x, DECK - 0.05, edge + 0.20),
                vec3(x, DECK + 0.01, edge - 0.42),
            ]
        }
        _ => {
            let x = TOWER.x + LADDER_X;
            [
                vec3(x, 0.02, edge + 0.42),
                vec3(x, DECK + 0.02, edge + 0.36),
                vec3(x, DECK + 0.01, edge - 0.42),
            ]
        }
    }
}
const CLIMB: f32 = 165.;

/// Leonie on the rails, `s` metres from the first grip
fn hang(s: f32) -> Vec3 {
    TOWER
        + vec3(
            DECK_HALF.x + 0.28 + s,
            RAIL - REACH - 0.05 * (s * PI * 1.9).sin().abs(),
            RAIL_Z,
        )
}
fn pole() -> Vec3 {
    TOWER + vec3(POLE.x, 0., POLE.y)
}

/// How a toy moves her body and limbs
pub struct Pose {
    /// Turns the whole body around the feet
    pub turn: Quat,
    pub share: f32,
}

impl Journey {
    pub fn at_playground(&self) -> bool {
        self.outside() && !self.passage.island && area(self.feet)
    }

    /// What the button does here
    pub fn play_choice(&self) -> Option<Play> {
        if !self.at_playground() || !self.grounded {
            return None;
        }
        let p = self.feet;
        let d = p.xz() - TOWER.xz();
        if on_deck(p) {
            let (left, right) = (d.x + DECK_HALF.x, DECK_HALF.x - d.x);
            let front = DECK_HALF.y - d.y;
            let spots = [
                (left, Chute),
                (
                    front,
                    if d.x < 0. {
                        Ladder { up: false }
                    } else {
                        Net { up: false }
                    },
                ),
                (
                    right,
                    if d.y < 0.05 {
                        Rails { home: false }
                    } else {
                        Pole
                    },
                ),
            ];
            return spots
                .into_iter()
                .filter(|s| s.0 < 0.85)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|s| s.1);
        }
        if p.y > 0.3 {
            return None;
        }
        let near = |q: Vec3, r: f32| p.xz().distance(q.xz()) < r;
        if near(climb(Ladder { up: true })[0], 0.62) && d.x < 0.05 {
            return Some(Ladder { up: true });
        }
        if near(climb(Net { up: true })[0], 0.75) && d.x >= 0.05 {
            return Some(Net { up: true });
        }
        if near(hang(RAIL_LONG), 0.85) {
            return Some(Rails { home: true });
        }
        if let Some(act) = self.sand_choice() {
            return Some(act);
        }
        [0, 1]
            .into_iter()
            .map(|i| (i, p.xz().distance(pivot(i).xz())))
            .filter(|s| s.1 < 1.25)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|s| Swing(s.0))
    }

    /// Walking on in the direction of a way down or up is enough.
    pub fn play_approach(&self, dir: Vec2) -> Option<Play> {
        if dir.length() < 0.35 || !self.at_playground() || !self.grounded {
            return None;
        }
        let d = self.feet.xz() - TOWER.xz();
        let along = dir.x.abs() > dir.y.abs();
        if !on_deck(self.feet) {
            return match self.play_choice() {
                Some(act) if act.climbs() && dir.y < 0. && !along => Some(act),
                _ => None,
            };
        }
        let act = self.play_choice()?;
        let near = 0.34;
        let leaves = match act {
            Chute => along && dir.x < 0. && d.x + DECK_HALF.x < near && d.y.abs() < 0.72,
            Ladder { .. } | Net { .. } => !along && dir.y > 0. && DECK_HALF.y - d.y < near,
            Rails { .. } | Pole => along && dir.x > 0. && DECK_HALF.x - d.x < near,
            _ => false,
        };
        leaves.then_some(act)
    }

    pub fn play_start(&mut self, kind: Play, auto: bool) -> Ride {
        let mut ride = Ride::new(kind, self.feet);
        ride.auto = auto;
        self.playground.still = 0;
        match kind {
            Ladder { up } | Net { up } => {
                ride.s = if up { 0. } else { 1. };
                self.yaw = PI;
            }
            Rails { home } => {
                ride.s = if home { RAIL_LONG } else { 0. };
                self.yaw = if home { -PI } else { PI } * 0.5;
            }
            Chute => {
                self.yaw = -PI * 0.5;
                ride.v = 0.7;
                let u = TOWER.x - DECK_HALF.x - self.feet.x;
                if !on_deck(self.feet) {
                    ride.s = u.max(0.02);
                }
            }
            Swing(i) => {
                ride.auto = false;
                self.yaw = PI * 0.5;
                // A little push, so the seat never hangs quite still.
                let p = &mut self.playground.swings[i];
                if p.rate.abs() < 0.3 {
                    p.rate += 0.5;
                }
            }
            Pole => self.yaw = PI * 0.5,
            Bake | Adorn | Dig | Hide => self.sand_start(kind),
        }
        self.speed = 0.;
        ride
    }

    /// One tick on a toy. The result is None once she stands on her own feet.
    pub fn play_on(
        &mut self,
        mut ride: Ride,
        input: Vec2,
        interact: bool,
        jump: bool,
    ) -> Option<Ride> {
        ride.age += 1;
        self.speed = 0.;
        let hold = ride.hold();
        match ride.kind {
            Swing(i) => {
                let push = swing_push(input, self.playground.swings[i].rate);
                ride.auto |= interact && ride.age > 30;
                let p = &mut self.playground.swings[i];
                p.step(
                    if ride.auto { 0. } else { push * hold },
                    if ride.auto { 1.5 } else { 0. },
                );
                let p = *p;
                self.feet = ride.from.lerp(self.playground.board(i), hold);
                if jump && ride.age > 12 {
                    let v = vec3(p.angle.cos(), p.angle.sin(), 0.) * ROPE * p.rate;
                    self.playground.leapt = Some(self.tick);
                    self.leap(v * vec3(0.95, 0.55, 1.) + Vec3::Y * (3.0 + 1.2 * p.power().min(1.)));
                    return None;
                }
                if ride.auto && p.power() < 0.012 {
                    let next = pivot(i).with_y(0.) + Vec3::X * 0.62;
                    self.feet = next + Vec3::Y * 0.01;
                    self.previous = self.previous.lerp(self.feet, 0.4);
                    return None;
                }
            }
            Ladder { up } | Net { up } => {
                if jump {
                    self.leap(vec3(0., 2.6, 2.4));
                    return None;
                }
                let mut up = up;
                if input.y.abs() >= 0.25 {
                    if (input.y < 0.) != up {
                        ride.auto = false;
                    }
                    up = input.y < 0.;
                } else if !ride.auto && !interact {
                    ride.age = ride.age.max(30);
                    return Some(ride);
                }
                ride.auto |= interact;
                ride.kind = if matches!(ride.kind, Net { .. }) {
                    Net { up }
                } else {
                    Ladder { up }
                };
                ride.s = (ride.s + if up { 1. } else { -1. } / CLIMB).clamp(0., 1.);
                let [foot, lip, top] = climb(ride.kind);
                let t = ride.s;
                let way = if t < 0.84 {
                    foot.lerp(lip, t / 0.84)
                } else {
                    lip.lerp(top, (t - 0.84) / 0.16)
                };
                self.feet = ride.from.lerp(way, hold);
                self.step = self.feet.y / 0.36 * PI;
                if t <= 0. && !up || t >= 1. && up {
                    self.feet = way;
                    return None;
                }
            }
            Rails { home } => {
                if jump && ride.age > 10 {
                    self.leap(vec3(ride.v * 1.2, 1.0, 0.));
                    return None;
                }
                let mut goal = input.x;
                if input.x.abs() >= 0.25 {
                    ride.auto = false;
                    ride.kind = Rails { home: input.x < 0. };
                } else {
                    ride.auto |= interact;
                    goal = if !ride.auto {
                        0.
                    } else if home {
                        -0.85
                    } else {
                        0.85
                    };
                }
                // Hand over hand: every grip starts with a little swing.
                let grip = 0.35 + 0.95 * (ride.s * PI * 1.9).sin().abs();
                let start = if ride.age > 60 || !home { 1. } else { 0. };
                ride.v += (goal * 1.35 * grip * start - ride.v) * 0.06;
                ride.s += ride.v * 0.01 * hold;
                self.step = ride.s * PI * 1.9;
                let turn = if ride.v < 0. { -PI } else { PI } * 0.5 - self.yaw;
                self.yaw +=
                    turn.sin().atan2(turn.cos()) * if ride.v.abs() > 0.1 { 0.1 } else { 0. };
                let up = if home {
                    smooth(ride.age as f32 / 60.)
                } else {
                    hold
                };
                self.feet = ride.from.lerp(hang(ride.s), up);
                if ride.s < -0.06 {
                    self.leap(vec3(-2.1, 3.1, 0.));
                    return None;
                }
                if ride.s > RAIL_LONG + 0.1 {
                    self.leap(vec3(0.8, 0.4, 0.));
                    return None;
                }
            }
            Pole => {
                if jump && ride.age > 10 {
                    self.leap(vec3(2.4, 2.2, 0.));
                    return None;
                }
                if ride.age > 24 {
                    ride.v = (ride.v + 0.055).min(2.7);
                    ride.s += ride.v * 0.01;
                }
                let turn = PI * 0.5 + ride.s * 2.1;
                self.yaw = turn;
                let way = pole() + vec3(-turn.sin() * 0.30, DECK - ride.s, -turn.cos() * 0.30);
                self.feet = ride.from.lerp(way, hold);
                if way.y <= 0.02 {
                    self.feet.y = 0.01;
                    return None;
                }
            }
            Chute => {
                if jump && ride.age > 10 {
                    self.leap(vec3(-ride.v * 0.8, 3.4, 0.));
                    return None;
                }
                let slope = chute_slope(ride.s);
                ride.v += (-slope * 6.4 - 0.42 * ride.v) * 0.01;
                ride.v = ride.v.clamp(0.8, 5.);
                ride.s += ride.v * 0.01 * hold;
                let way = chute_point(ride.s);
                self.feet = ride.from.lerp(way, hold);
                if ride.s >= CHUTE_END {
                    self.leap(vec3(-1.6 - ride.v * 0.2, 1.2, 0.));
                    return None;
                }
            }
            Bake | Adorn | Dig | Hide => {
                if self.sand_work(ride.kind, ride.age) {
                    return None;
                }
            }
        }
        Some(ride)
    }

    /// Whoever stands still on the slide sits down and slides.
    pub fn play_sit(&mut self, dir: Vec2) -> bool {
        let u = TOWER.x - DECK_HALF.x - self.feet.x;
        let on = self.grounded
            && (0.3..CHUTE_END - 0.7).contains(&u)
            && (self.feet.z - TOWER.z).abs() < 0.61
            && (self.feet.y - chute(u)).abs() < 0.09;
        if !on || dir.length() > 0.2 {
            self.playground.still = 0;
            return false;
        }
        self.playground.still += 1;
        self.playground.still >= 12
    }

    /// Seats without a rider swing out, and Ina decides what she would like to do.
    pub fn play_along(&mut self) {
        let taken = match self.play_ride().map(|r| r.kind) {
            Some(Swing(i)) => Some(i),
            _ => None,
        };
        for i in 0..2 {
            if taken == Some(i) {
                continue;
            }
            let push = self.ina_push(i);
            self.playground.swings[i].step(push, if push == 0. { 0.35 } else { 0. });
        }
        self.sand_settle();
        self.ina_plays();
    }

    pub fn play_pose(&self) -> Option<Pose> {
        let ride = self.play_ride()?;
        let turn = match ride.kind {
            Swing(i) => Quat::from_rotation_z(self.playground.swings[i].angle),
            Chute => Quat::from_rotation_z(-chute_slope(ride.s).atan()),
            Net { .. } => Quat::from_rotation_x(-0.46),
            Rails { .. } => {
                // The body follows the hands a moment later.
                let sway = -0.16 * ride.v + 0.10 * (ride.s * PI * 1.9 * 2.).sin();
                Quat::from_rotation_z(sway + 0.05 * (self.tick as f32 * 0.032).sin())
            }
            _ => Quat::IDENTITY,
        };
        Some(Pose {
            turn: Quat::IDENTITY.slerp(turn, ride.hold()),
            share: ride.hold(),
        })
    }

    /// Joints that follow the toy instead of the recorded movement
    pub fn play_joint(&self, joint: &str, side: &str) -> Option<Quat> {
        let ride = self.play_ride()?;
        let s = if side == "R" { 1. } else { -1. };
        let t = self.tick as f32 * 0.01;
        let step = self.step.sin() * -s;
        let (x, y, z) = match ride.kind {
            Swing(i) => {
                // Legs stretch on the way forward and fold on the way back.
                let p = self.playground.swings[i];
                let kick = (p.rate * 0.42).clamp(-1., 1.);
                match joint {
                    // Both hands on the ropes, just above her shoulders
                    "Arm" => (-0.12, 0., s * 2.30),
                    "Fore" => (-0.10, 0., s * 0.62),
                    "Spine" => (-0.10 - 0.20 * kick, 0., 0.),
                    "Head" => (0.05 + 0.16 * kick, 0., 0.),
                    "Thigh" => (-1.50, 0., s * 0.05),
                    "Shin" => (0.95 - 0.80 * kick, 0., 0.),
                    "Braid" => (0.35 * kick, 0., s * 0.15),
                    _ => return None,
                }
            }
            Ladder { .. } | Net { .. } => match joint {
                "Arm" => (-1.95 + step * 0.60, 0., s * 0.12),
                "Fore" => (-0.35, 0., 0.),
                "Thigh" => (-0.62 - step * 0.52, 0., s * 0.12),
                "Shin" => (0.72 + step * 0.55, 0., 0.),
                "Head" => (-0.22, 0., 0.),
                _ => return None,
            },
            Rails { .. } => match joint {
                "Arm" => (-0.30 * step, 0., s * 2.60),
                "Fore" => (0., 0., s * 0.16),
                "Spine" => (0.04, 0.16 * step, 0.),
                "Thigh" => (-0.22 - 0.30 * step + 0.1 * (t * 3.).sin(), 0., s * 0.06),
                "Shin" => (0.42 + 0.22 * step, 0., 0.),
                "Head" => (-0.12, 0., 0.),
                _ => return None,
            },
            Pole => match joint {
                "Arm" => (-1.72 - 0.22 * s, 0., s * -0.32),
                "Fore" => (-0.34, 0., s * -0.30),
                "Thigh" => (-1.22 + 0.16 * s, 0., s * -0.06),
                "Shin" => (1.42, 0., 0.),
                "Spine" => (0.10, 0., 0.),
                "Head" => (-0.10, 0.45, 0.),
                _ => return None,
            },
            Chute if self.friends.held.is_some() => match joint {
                // She holds her friend tight.
                "Arm" => (-1.05, 0., s * -0.12),
                "Fore" => (-0.75, 0., s * -0.62),
                "Jaw" => (0.10, 0., 0.),
                _ => return None,
            },
            Chute => match joint {
                // Arms up all the way down
                "Arm" => (-0.3, 0., s * (2.2 + 0.18 * (t * 9. + s).sin())),
                "Fore" => (0., 0., s * 0.2),
                "Jaw" => (0.10, 0., 0.),
                _ => return None,
            },
            Bake | Adorn | Dig | Hide => {
                let work = match ride.kind {
                    Dig => (t * 11.).sin() * 0.5,
                    Adorn | Hide => 0.15,
                    _ => ((ride.age as f32 / 14.).sin()).abs() * 0.4,
                };
                match joint {
                    "Spine" => (0.62, 0., 0.),
                    "Head" => (-0.20, 0., 0.),
                    "Arm" => (
                        -1.05 + work * if ride.kind == Dig { s } else { 1. },
                        0.,
                        s * -0.10,
                    ),
                    "Fore" => (-0.42, 0., s * -0.15),
                    "Thigh" => (-1.72, 0., s * 0.28),
                    "Shin" => (2.05, 0., 0.),
                    _ => return None,
                }
            }
        };
        Some(Quat::from_euler(EulerRot::ZYX, z, y, x))
    }
    /// Height of the hips in the crouch at the sand
    pub fn play_squat(&self) -> Option<f32> {
        let ride = self.play_ride()?;
        ride.kind.digs().then_some(0.21)
    }
}

/// To and fro along the way gives the most. Small hands may also just hold the
/// stick up or down.
fn swing_push(input: Vec2, rate: f32) -> f32 {
    let way = if rate.abs() < 0.12 && input.x != 0. {
        input.x.signum()
    } else if rate < 0. {
        -1.
    } else {
        1.
    };
    if input.x.abs() > 0.3 {
        way * (1.05 * input.x * way).max(0.)
    } else if input.y.abs() > 0.3 {
        way * 0.55
    } else {
        0.
    }
}
