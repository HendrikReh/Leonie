//! The green bud above the nest and the gate to the Whispering Woods. A heart
//! wave lets the bud glow for a moment, then it falls asleep again. Only when
//! Leonie and Ina hug below it, it opens into a huge blossom, and that is the gate.
//! From then on a warm wind carries them up from the grass whenever they like.
//!
//! Everything runs on the fixed clock. This file knows how far the blossom has
//! opened, room/crown.rs shows it.
use crate::{
    Journey,
    climb::{TOP, perch},
    heart::ease,
    luna::{curve, toward},
    movement::Goal,
    portal::TREE,
    voice::Line,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// So long they hug before the bud feels it.
const FELT: u64 = 90;
pub const LENGTH: u64 = 960;
/// They let go of each other and look up, the petals begin to move.
const LET_GO: u64 = 130;
pub const OPEN: u64 = 150;
/// The narrator says it when the wood can be seen.
pub const TITLE: (u64, u64, Line) = (580, 960, Line::WoodGate);
/// Ina's sentence after the glow has faded: start and end after a wave
pub const SLEEPY: (u64, u64, Line) = (205, 900, Line::SleepyBud);

const fn by(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(TREE.x + x, y, TREE.z + z)
}
/// The end of the first branch, where the bud hangs
const TWIG: Vec3 = by(0.62, 8.16, -1.08);
/// Middle of the open gate, just behind the rim of the nest
pub const GATE: Vec3 = by(0.30, 7.36, -1.16);
const BUD_SIZE: f32 = 0.70;
/// Petals of the outer and the inner ring, and the green ones behind them
pub const PETALS: [usize; 3] = [9, 8, 6];

/// Where the warm wind rises, and how long it takes them up
pub const WIND: Vec3 = by(3.55, 0., 4.45);
const REACH: f32 = 1.0;
const RISE: f32 = 340.;

const MARK: Vec3 = by(-0.62, 6.71, 0.62);
const INA: Vec3 = by(1.02, 7.32, 0.48);
/// Start, length of the way there, focus and distance
const SHOTS: [(f32, f32, Vec3, Vec3); 4] = [
    (0., 1., by(0.35, 7.70, -0.2), vec3(-0.6, -0.15, 5.6)),
    (170., 170., by(0.20, 7.55, -0.6), vec3(-0.3, 0.45, 8.2)),
    (430., 150., by(0.28, 7.42, -1.1), vec3(0., 0.25, 4.7)),
    (770., 130., by(0.1, 5.10, 0.3), vec3(0., 1.9, 16.2)),
];

#[derive(Default)]
pub struct Bud {
    start: Option<u64>,
    /// When the petals began to open
    opened: Option<u64>,
    /// The first heart wave below the bud, and the last one
    glow: Option<(u64, u64)>,
    wind: Option<(u64, Vec3)>,
}

/// The open blossom stands in the way until she steps into it.
pub fn around(p: Vec3) -> Vec3 {
    let front = GATE.z + 0.44;
    let blocked = (6.2..9.).contains(&p.y)
        && (p.x - GATE.x).abs() < 1.15
        && (GATE.z - 0.9..front).contains(&p.z);
    if blocked { p.with_z(front) } else { p }
}

/// Petal `i` of a ring, `t` ticks after the blossom has begun to open
pub fn pose(ring: usize, i: usize, t: f32, glimmer: f32, now: f32) -> Transform {
    // Radius closed and open, height, lean when open, start and length
    let (near, far, lift, lean, start, long) = [
        (0.03, 0.84, 0.00, 0.20, 40., 190.),
        (0.02, 0.80, 0.07, 0.62, 95., 190.),
        (0.07, 0.86, -0.08, -0.22, 0., 170.),
    ][ring];
    let part = (i * 5 % PETALS[ring]) as f32;
    let t = t - start - 7. * part;
    let after = (t - long).max(0.);
    // It swings a little when it is open.
    let spring = if t > long * 0.6 && after < 400. {
        0.10 * (after * 0.045).sin() * (-after * 0.012).exp()
    } else {
        0.
    };
    let u = ease(t, 0., long);
    let breath = 0.022 * (now * 0.9 + part).sin() * u;
    let loose = 0.17 * glimmer * (1. - u);
    let shut = [1.47, 1.50, 1.44][ring] - loose;
    let tilt = shut + (lean - shut) * u + spring + breath;
    let turn =
        Quat::from_rotation_z(TAU * (i as f32 + 0.5 * (ring % 2) as f32) / PETALS[ring] as f32);
    let radius = near + (far - near) * ease(u, 0., 0.9);
    // Folded petals are narrow, and the green ones cover them to the tip.
    let wide = [0.50, 0.42, 0.92][ring];
    let tall = [0.88, 0.80, 1.36][ring];
    let wide = wide + (1. - wide) * u;
    Transform::from_translation(turn * vec3(0., radius, lift * u))
        .with_rotation(turn * Quat::from_rotation_x(tilt))
        .with_scale(vec3(wide, tall + (1. - tall) * u, 1.))
}

impl Journey {
    /// Ticks since the bud has felt the hug
    pub fn opening(&self) -> Option<u64> {
        self.bud.start.map(|start| self.tick - start)
    }
    fn under_the_bud(&self) -> bool {
        self.passage.island && self.passage.luna && self.climb.on == Some(TOP)
    }
    /// A heart wave in the nest only makes the bud glow.
    pub(crate) fn wake_bud(&mut self) -> bool {
        if self.passage.gate || !self.under_the_bud() {
            return false;
        }
        let first = self
            .bud
            .glow
            .filter(|g| self.tick - g.1 < SLEEPY.1)
            .map_or(self.tick, |g| g.0);
        self.bud.glow = Some((first, self.tick));
        true
    }
    /// How brightly the bud glows, after a wave in the nest or below the tree
    pub fn glimmer(&self, ahead: f32) -> f32 {
        let now = self.tick as f32 + ahead;
        let fade = |start: Option<u64>| {
            start.map_or(0., |start| {
                let t = now - start as f32;
                ease(t, 10., 55.) - ease(t, 110., 210.)
            })
        };
        fade(self.bud.glow.map(|g| g.1)).max(0.6 * fade(self.passage.bloom_tick))
    }
    /// They hug in the nest: that is what the bud has been waiting for.
    pub(crate) fn try_gate(&mut self) {
        if self.passage.gate
            || self.opening().is_some()
            || !self.under_the_bud()
            || !self.awake()
            || self.goal != Goal::Hug
            || self.friends.held.is_some()
            || self.tick - self.hug_start < FELT
        {
            return;
        }
        self.bud.start = Some(self.tick);
        self.magic.press = None;
        self.magic.cuddle = false;
        self.halt();
    }
    /// One tick of the scene in the nest
    pub(crate) fn open_gate(&mut self, t: u64) {
        if t < LET_GO {
            return; // Still in each other's arms
        }
        if t == LET_GO {
            self.goal = Goal::Follow;
        }
        if t == OPEN {
            self.passage.gate = true;
            self.bud.opened = Some(self.tick);
        }
        if t >= LENGTH {
            self.bud.start = None;
            self.bud.glow = None;
            self.speed = 0.;
            return;
        }
        self.step_to(MARK, GATE);
    }
    pub(crate) fn ina_at_the_gate(&self) -> Option<(Vec3, f32)> {
        let t = self.opening().filter(|t| *t >= LET_GO)?;
        // She cannot believe it and looks at Leonie.
        let look = if (430..760).contains(&t) {
            self.feet + Vec3::Z * 0.55
        } else {
            GATE
        };
        Some((INA, toward(self.heart.companion, look)))
    }
    pub(crate) fn gate_camera(&self, t: f32) -> (Vec3, Vec3) {
        // Out of the hug, which has its own close picture
        let hug = (self.feet + Vec3::Y * 0.74, vec3(0., 0.85, 3.62));
        let first = ease(t, 0., 110.);
        let start = (hug.0.lerp(SHOTS[0].2, first), hug.1.lerp(SHOTS[0].3, first));
        SHOTS[1..].iter().fold(start, |(focus, offset), shot| {
            let u = ease(t, shot.0, shot.0 + shot.1);
            (focus.lerp(shot.2, u), offset.lerp(shot.3, u))
        })
    }

    /// Ticks since the petals began to move, endless on every later day
    fn blooming(&self, ahead: f32) -> Option<f32> {
        if !self.passage.gate {
            return None;
        }
        Some(
            self.bud
                .opened
                .map_or(f32::MAX, |start| (self.tick - start) as f32 + ahead),
        )
    }
    /// The first branch turns green from its end down to the crown.
    pub fn greening(&self, ahead: f32) -> f32 {
        self.blooming(ahead).map_or(0., |t| ease(t, 90., 520.))
    }
    /// How far the look into the wood is open
    pub fn wood(&self, ahead: f32) -> f32 {
        self.blooming(ahead).map_or(0., |t| ease(t, 130., 330.))
    }
    /// Place, direction and size of the bud. It hangs down and turns to the nest.
    pub fn bud_frame(&self, ahead: f32) -> Transform {
        let now = (self.tick as f32 + ahead) * 0.01;
        let u = self.blooming(ahead).map_or(0., |t| ease(t, 30., 300.));
        let calm = 1. - u;
        let sway = 0.05 * (now * 1.1).sin() * (0.3 + 0.7 * calm);
        let beat = 1. + 0.035 * (now * 2.1).sin() * calm + 0.10 * self.glimmer(ahead) * calm;
        Transform::from_translation(TWIG.lerp(GATE, u) + Vec3::Y * 0.10 * (u * PI).sin())
            .with_rotation(
                Quat::from_rotation_z(sway * 0.6)
                    * Quat::from_rotation_x(FRAC_PI_2 * calm + sway * calm),
            )
            .with_scale(Vec3::splat((BUD_SIZE + (1. - BUD_SIZE) * u) * beat))
    }
    /// Petal `i` of a ring inside that frame. Closed, all of them lean together.
    pub fn petal(&self, ring: usize, i: usize, ahead: f32) -> Transform {
        let now = (self.tick as f32 + ahead) * 0.01;
        // Before the hug they stay as they were at the start.
        let t = self.blooming(ahead).unwrap_or(f32::MIN);
        pose(ring, i, t, self.glimmer(ahead), now)
    }

    /// Ina's words after the wave, as long as they stay in the nest
    pub(crate) fn sleepy(&self) -> Option<Line> {
        let (first, last) = self.bud.glow?;
        let shown = self.tick >= first + SLEEPY.0 && self.tick < last + SLEEPY.1;
        let asleep = !self.passage.gate && self.opening().is_none();
        (shown && self.under_the_bud() && asleep && self.goal != Goal::Hug).then_some(SLEEPY.2)
    }
    /// She is saying it right now.
    pub(crate) fn explains(&self) -> bool {
        let start = self.bud.glow.map_or(0, |g| g.0 + SLEEPY.0);
        self.sleepy()
            .is_some_and(|line| self.tick < start + line.lasts())
    }
    /// What the narrator says about the gate. See glade.rs for the way through.
    pub fn gate_title(&self) -> Option<Line> {
        if let Some(t) = self.opening() {
            return (TITLE.0..TITLE.1).contains(&t).then_some(TITLE.2);
        }
        let close = self.passage.gate
            && self.passage.island
            && self.climb.on == Some(TOP)
            && self.goal != Goal::Hug
            && !self.acting();
        (close && self.feet.xz().distance(GATE.xz()) < 0.95).then_some(Line::IntoWood)
    }
    /// The goal at the tree since Luna is there, and what there is in the wood
    pub(crate) fn wood_line(&self) -> Option<Line> {
        self.gate_title()
            .or_else(|| self.glade_title())
            .or_else(|| {
                let here = self.passage.island && self.passage.luna;
                (here && !self.acting()).then(|| {
                    if self.passage.gate {
                        if self.climb.on == Some(TOP) {
                            Line::WoodGate
                        } else {
                            Line::WarmWind
                        }
                    } else if self.climb.best > TOP {
                        Line::GlimmerBud
                    } else {
                        Line::ClimbUp
                    }
                })
            })
    }
    /// Leonie stands in the warm wind on the grass.
    pub fn in_the_wind(&self) -> bool {
        self.passage.island
            && self.passage.gate
            && self.feet.y < 0.2
            && self.nearby(WIND, REACH)
            && !self.in_round()
    }
    pub(crate) fn take_the_wind(&mut self) {
        if !self.in_the_wind() {
            return;
        }
        self.halt();
        self.magic.press = None;
        self.bud.wind = Some((self.tick, self.feet));
    }
    pub fn rising(&self) -> bool {
        self.bud.wind.is_some()
    }
    /// A tick on the way up, in front of the crown and over it into the nest
    pub(crate) fn rise(&mut self) {
        let Some((start, from)) = self.bud.wind else {
            return;
        };
        let u = ((self.tick - start) as f32 / RISE).min(1.);
        let nest = perch(TOP).at + vec3(0., 0.01, 0.25);
        let way = [
            from,
            by(3.95, 1.80, 4.20),
            by(3.95, 3.80, 3.90),
            by(3.70, 5.80, 3.45),
            by(3.10, 7.70, 2.75),
            by(1.60, 8.45, 1.75),
            nest + Vec3::Y * 0.75,
            nest,
        ];
        let v = ease(u, 0., 1.) * 0.55 + u * 0.45;
        let was = self.feet;
        self.feet = curve(&way, v);
        self.yaw = crate::luna::turn(self.yaw, toward(was, self.feet), 0.05);
        self.heart.glide = true;
        self.grounded = false;
        if u >= 1. {
            self.feet = nest;
            self.bud.wind = None;
            self.arrive(TOP);
        }
    }

    /// Sets up a moment of the scene for the gallery and the tests.
    #[cfg(feature = "playtest")]
    pub fn stage_gate(&mut self, ticks: u64) {
        self.feet = perch(TOP).at + vec3(-0.1, 0.01, 0.3);
        self.previous = self.feet;
        self.heart.companion = self.feet + vec3(0.88, 0.58, 0.08);
        self.arrive(TOP);
        self.goal = Goal::Hug;
        self.hug_start = self.tick - FELT;
        self.try_gate();
        for _ in 0..ticks {
            self.tick += 1;
            self.previous = self.feet;
            if let Some(t) = self.opening() {
                self.open_gate(t);
            }
            self.follow();
            self.flutter();
        }
    }
}

#[cfg(test)]
mod tests;
