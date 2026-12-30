//! The clearing in the Whispering Woods. Leonie walks through the blossom gate in
//! the nest and comes out of a second blossom between the trees, and that one
//! always leads back. Giant flowers answer her heart waves, each with its own note.
//! The mossy hill in the middle breathes: it is the Mossback Bear, and he sleeps.
//! Nothing here ever wakes him.
//!
//! Everything runs on the fixed clock. This file knows where everything is and how
//! far it has moved, room/glade.rs shows it. The models come from art/lichtung.
use crate::{
    Journey,
    climb::TOP,
    gate::GATE,
    glide::noise,
    heart::ease,
    luna::{Who, toward, turn, while_},
    movement::Goal,
    voice::Line,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub const CENTER: Vec3 = vec3(200., 0., 0.);
/// So far from the middle anybody can walk.
const WALK: f32 = 6.3;
const DT: f32 = 0.01;

const fn by(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(CENTER.x + x, y, CENTER.z + z)
}

// --- the way through a blossom ----------------------------------------------------

/// Foot of the blossom that leads back, the turn of its face, and its middle
pub const DOOR: Vec3 = by(-4.7, 0., -3.6);
pub const DOOR_YAW: f32 = 0.917;
pub const MOUTH: f32 = 0.98;
/// In the soft light the place changes. Then she steps out of the other blossom.
const CUT: u64 = 80;
pub const PASS: u64 = 175;

/// One side of the way
struct End {
    /// On the ground inside the blossom
    mouth: Vec3,
    yaw: f32,
    /// How far in front of it she stands afterwards
    out: f32,
    floor: f32,
}
impl End {
    fn ahead(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * Vec3::Z
    }
    fn stand(&self) -> Vec3 {
        (self.mouth + self.ahead() * self.out).with_y(self.floor)
    }
}
const NEST: End = End {
    mouth: vec3(GATE.x, 6.80, GATE.z - 0.15),
    yaw: 0.,
    out: 1.45,
    floor: 6.71,
};
const WOOD: End = End {
    mouth: vec3(DOOR.x, 0.10, DOOR.z),
    yaw: DOOR_YAW,
    out: 1.6,
    floor: 0.01,
};

#[derive(Clone, Copy)]
struct Way {
    start: u64,
    /// Into the wood, or back to the nest
    into: bool,
    leonie: Vec3,
    ina: Vec3,
}

// --- the hill ---------------------------------------------------------------------

pub const HILL: Vec3 = by(-0.2, 0., -0.9);
/// Middle of his head and where he would look
pub const HEAD: Vec3 = by(1.55, 0.46, 0.40);
pub const HEAD_YAW: f32 = 0.36;
/// Middle and half size of back, rump, shoulders, head, nose and paws. The first
/// three are the ones in art/lichtung/build.py.
const BODIES: [(Vec3, Vec3); 8] = [
    (by(-0.40, 0., -1.00), vec3(2.35, 1.95, 1.75)),
    (by(-1.65, 0., -0.75), vec3(1.35, 1.45, 1.35)),
    (by(0.95, 0., -0.80), vec3(1.35, 1.62, 1.35)),
    (by(1.55, 0., 0.40), vec3(0.90, 1.16, 0.90)),
    (by(1.84, 0., 1.17), vec3(0.42, 0.62, 0.42)),
    (by(0.86, 0., 1.05), vec3(0.36, 0.36, 0.55)),
    (by(2.32, 0., 0.98), vec3(0.42, 0.36, 0.52)),
    (by(-1.92, 0., 0.70), vec3(0.36, 0.78, 0.26)),
];
/// Leonie's own width
const WAIST: f32 = 0.26;
/// One calm breath: in, a short rest, out, a longer one
const BREATH: f32 = 560.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lungs {
    In,
    Out,
    Sigh,
}

/// So long he feels a wave, and so long a flower does
const SIGH: u64 = 340;
const FELT: u64 = 330;

/// Leaves over his face, seen from the middle of his head: place, turn, tilt, roll
const LEAVES: [(Vec3, [f32; 3]); 12] = [
    (vec3(-0.36, 0.62, -0.22), [-0.35, 0.42, 0.25]),
    (vec3(0.34, 0.64, -0.26), [0.30, 0.40, -0.25]),
    (vec3(-0.02, 0.72, -0.10), [0.02, 0.55, 0.]),
    (vec3(-0.56, 0.44, 0.10), [-0.55, 0.75, 0.45]),
    (vec3(0.56, 0.42, 0.08), [0.55, 0.72, -0.45]),
    (vec3(-0.24, 0.40, 0.55), [-0.22, 0.62, 0.15]),
    (vec3(0.26, 0.39, 0.56), [0.25, 0.64, -0.15]),
    (vec3(0., 0.33, 0.70), [0., 0.30, 0.]),
    (vec3(-0.62, 0.18, 0.42), [-0.75, 0.55, 0.5]),
    (vec3(0.66, 0.16, 0.40), [0.8, 0.5, -0.5]),
    (vec3(-0.17, 0.17, 1.16), [-0.30, 1.12, 0.14]),
    (vec3(0.19, 0.15, 1.18), [0.34, 1.16, -0.12]),
];
pub const LEAF_COUNT: usize = LEAVES.len();
const WHIRL: f32 = 210.;

/// Ticks of the scene at the hill
pub const LENGTH: u64 = 1060;
/// He sighs, and the leaves fly off his face.
pub const BARE: u64 = 350;
pub const WORDS: [(u64, u64, Who, Line); 2] = [
    (140, 400, Who::Ina, Line::HillBreathes),
    (640, 900, Who::Leonie, Line::Hush),
];
const MARK: Vec3 = by(-0.45, 0.01, 2.10);
const INA: Vec3 = by(-1.40, 0.62, 2.40);
/// Start, length of the way there, focus and distance
const SHOTS: [(f32, f32, Vec3, Vec3); 4] = [
    (0., 1., by(0.15, 1.05, 0.1), vec3(-0.4, 1.7, 8.4)),
    (300., 170., by(1.30, 0.72, 0.8), vec3(0.6, 0.55, 4.1)),
    (590., 120., by(0.24, 0.84, 1.2), vec3(-0.2, 0.60, 4.9)),
    (900., 150., by(0., 1.25, -0.4), vec3(0., 3.6, 9.4)),
];

// --- the giant flowers --------------------------------------------------------------

pub const FLOWERS: usize = 8;
/// Outer and inner petals
pub const PETALS: [usize; 2] = [7, 6];
/// End of the stalk, where the blossom begins
const NECK: Vec3 = vec3(0., 2.54, 0.46);
/// Turn around the clearing, 0 in front. From left to right they are a scale.
const TURNS: [f32; FLOWERS] = [-1.28, -1.74, -2.74, -3.16, -3.60, -4.06, -4.50, -4.96];

pub struct Flower {
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
    pub kind: usize,
}
pub fn flower(i: usize) -> Flower {
    let a = TURNS[i];
    let far = 5.95 + 0.22 * (i as f32 * 2.1).sin();
    Flower {
        at: CENTER + vec3(a.sin(), 0., a.cos()) * far,
        // They look a little to the front.
        yaw: toward(vec3(a.sin(), 0., a.cos()) * far, vec3(0., 0., 1.6)),
        size: [0.98, 1.06, 0.92, 1.12, 1.0, 1.08, 0.94, 1.02][i],
        kind: [0, 1, 2, 0, 1, 2, 0, 1][i],
    }
}

#[derive(Default)]
pub struct Clearing {
    way: Option<Way>,
    /// The stick still points to where she came from.
    held: bool,
    /// When she came out of the blossom
    came: u64,
    /// The scene at the hill, and when he has lost his blanket
    scene: Option<u64>,
    bared: Option<u64>,
    /// When waves have reached each flower: the first and all those it still feels.
    /// The newest may be on their way.
    lit: [Vec<u64>; FLOWERS],
    /// First and last sigh after a wave or a landing on the moss
    sighs: Option<(u64, u64)>,
    sliding: bool,
}

/// How far a body reaches out here: the way to its skin and its direction
fn outwards(p: Vec3, (middle, half): (Vec3, Vec3), wide: f32) -> Option<(f32, Vec3)> {
    let half = half + vec3(wide, 0., wide);
    let q = p - middle;
    let near = (q / half).length();
    if near >= 1. {
        return None;
    }
    let slope = q / (half * half);
    let steep = slope.length();
    if steep < 1e-4 {
        return Some((0.05, Vec3::Z));
    }
    Some((near * (1. - near) / steep, slope / steep))
}

/// Where somebody can be, and whether the moss carries them right now
fn roam(mut p: Vec3) -> (Vec3, bool) {
    let mut on_moss = false;
    for _ in 0..3 {
        for body in BODIES {
            if let Some((deep, out)) = outwards(p, body, WAIST) {
                // Soft, so that nobody is thrown out
                p += out * deep.min(0.09);
                on_moss |= out.y > 0.45;
            }
        }
    }
    if on_moss {
        // The moss is slippery on top.
        let down = (p - HILL).xz().try_normalize().unwrap_or(Vec2::Y);
        p += vec3(down.x, 0., down.y) * 0.022;
    }
    // The blossom and the bank it grows from
    let q = Quat::from_rotation_y(-DOOR_YAW) * (p - DOOR) - Vec3::NEG_Z * 0.55;
    let half = vec2(1.75, 1.05);
    let near = (q.xz() / half).length();
    if near < 1. && p.y < 2.4 {
        let out = if near > 0.01 {
            q.xz() / near - q.xz()
        } else {
            Vec2::Y
        };
        p += Quat::from_rotation_y(DOOR_YAW) * vec3(out.x, 0., out.y).clamp_length_max(0.09);
    }
    for i in 0..FLOWERS {
        let away = (p - flower(i).at).xz();
        if away.length() < 0.40 && p.y < 2. {
            let out = away.normalize_or(Vec2::Y) * (0.40 - away.length()).min(0.09);
            p += vec3(out.x, 0., out.y);
        }
    }
    let d = (p - CENTER).xz().clamp_length_max(WALK);
    (vec3(CENTER.x + d.x, p.y, CENTER.z + d.y), on_moss)
}
pub fn around(p: Vec3) -> Vec3 {
    roam(p).0
}
/// Whether there is room for somebody who flies
pub fn roomy(p: Vec3) -> bool {
    p.xz().distance(CENTER.xz()) < 6.
        && !BODIES
            .iter()
            .any(|b| outwards(p.with_y(p.y * 0.8), *b, 0.3).is_some())
}
/// From somebody on the grass to the moss
fn gap(p: Vec3) -> f32 {
    BODIES
        .iter()
        .map(|(middle, half)| {
            let q = (p - middle).xz();
            let near = (q / half.xz()).length().max(0.01);
            q.length() * (1. - 1. / near)
        })
        .fold(f32::MAX, f32::min)
}

fn calm(now: f32) -> f32 {
    let t = now.rem_euclid(BREATH);
    ease(t, 0., 215.) - ease(t, 245., 475.)
}
/// In the scene everybody can see it.
fn deep(t: f32) -> f32 {
    1.6 * (ease(t, 90., 280.) - ease(t, 330., 480.)) + ease(t, 600., 800.) - ease(t, 830., 1040.)
}

impl Journey {
    /// On the island or in the wood, far away from the garden
    pub fn away(&self) -> bool {
        self.passage.island || self.passage.glade
    }

    // --- there and back -------------------------------------------------------------

    /// Ticks since she has stepped into a blossom
    pub fn passing(&self) -> Option<u64> {
        self.clearing.way.map(|way| self.tick - way.start)
    }
    fn blossom_here(&self) -> Option<End> {
        if self.passage.glade {
            Some(WOOD)
        } else {
            let open = self.passage.island && self.climb.on == Some(TOP) && self.wood(0.) >= 1.;
            open.then_some(NEST)
        }
    }
    /// Walking into an open blossom starts the way through. Returns where she
    /// still walks to: a stick that has not been let go does not lead back at once.
    pub(crate) fn try_blossom(&mut self, dir: Vec2) -> Vec2 {
        let Some(end) = self.blossom_here().filter(|_| self.passing().is_none()) else {
            return dir;
        };
        let ahead = end.ahead();
        let away = vec3(dir.x, 0., dir.y).dot(ahead);
        if self.clearing.held {
            if dir.length() > 0.2 && away < -0.3 * dir.length() {
                return Vec2::ZERO;
            }
            self.clearing.held = false;
        }
        let q = self.feet - end.mouth;
        let close = q.dot(ahead) < 0.74 && q.cross(ahead).y.abs() < 0.8;
        if !close
            || away > -0.35
            || !self.grounded
            || self.goal != Goal::Follow
            || self.on_stage()
            || (self.feet.y - end.floor).abs() > 0.2
        {
            return dir;
        }
        self.clearing.way = Some(Way {
            start: self.tick,
            into: !self.passage.glade,
            leonie: self.feet,
            ina: self.heart.companion,
        });
        self.magic.press = None;
        self.heart.glide = false;
        self.halt();
        Vec2::ZERO
    }
    /// One tick of the way through
    pub(crate) fn pass(&mut self) {
        let Some(way) = self.clearing.way else {
            return;
        };
        let t = self.tick - way.start;
        let (here, there) = if way.into { (NEST, WOOD) } else { (WOOD, NEST) };
        if t == CUT {
            self.cross(way.into);
            self.feet = there.mouth;
            self.previous = self.feet;
            self.yaw = there.yaw;
        }
        let was = self.feet;
        let now = t as f32;
        self.feet = if t < CUT {
            let front = (here.mouth + here.ahead() * 0.72).with_y(here.floor);
            way.leonie
                .lerp(front, ease(now, 0., 34.))
                .lerp(here.mouth, ease(now, 24., CUT as f32))
        } else {
            there
                .mouth
                .lerp(there.stand(), ease(now, CUT as f32, CUT as f32 + 78.))
        };
        if t < CUT {
            let into = toward(here.ahead(), Vec3::ZERO);
            self.yaw = turn(self.yaw, into, 0.16);
        }
        self.speed = (self.feet - was).xz().length() / DT;
        self.step += self.speed * DT * 3.2;
        self.grounded = true;
        if t >= PASS {
            self.clearing.way = None;
            self.clearing.held = true;
            self.speed = 0.;
        }
    }
    fn cross(&mut self, into: bool) {
        self.passage.glade = into;
        self.passage.island = !into;
        self.heart.pulse = None;
        self.passage.bloom_tick = None;
        if into {
            self.climb.on = None;
            // With every visit the flowers have fallen asleep again.
            self.clearing = Clearing {
                way: self.clearing.way,
                came: self.tick,
                ..default()
            };
        } else {
            self.arrive(TOP);
        }
        self.face_ahead();
    }
    /// Ina comes along through the blossom.
    pub(crate) fn ina_passes(&self) -> Option<Vec3> {
        let way = self.clearing.way?;
        let t = (self.tick - way.start) as f32;
        let (here, there) = if way.into { (NEST, WOOD) } else { (WOOD, NEST) };
        let cut = CUT as f32;
        Some(if t < cut {
            // Beside Leonie, so that both of them can be seen from behind
            let turned = Quat::from_rotation_y(here.yaw);
            let left = (way.ina - way.leonie).dot(turned * Vec3::X) < 0.;
            let side = if left { -0.66 } else { 0.66 };
            let front = here.mouth + turned * vec3(side, 0.72, 0.82);
            way.ina
                .lerp(front, ease(t, 0., 48.))
                .lerp(here.mouth + Vec3::Y * 0.8, ease(t, 36., cut + 10.))
        } else {
            (there.mouth + Vec3::Y * 0.72).lerp(
                there.stand() + vec3(0.88, 0.58, 0.08),
                ease(t, cut + 14., cut + 92.),
            )
        })
    }
    /// A soft light in front of everything while the place changes
    pub fn veil(&self, ahead: f32) -> f32 {
        self.passing().map_or(0., |t| {
            let t = t as f32 + ahead;
            ease(t, 46., 74.) - ease(t, 92., 150.)
        })
    }
    /// Behind her into the blossom. On the other side the usual view waits.
    pub(crate) fn passing_view(&self) -> Option<(Vec3, Vec3)> {
        let way = self.clearing.way?;
        let t = (self.tick - way.start) as f32;
        if t >= CUT as f32 {
            return None;
        }
        let u = ease(t, 0., 84.);
        // The way back is seen from beside the hill.
        let (middle, yaw, far, up) = if way.into {
            (NEST.mouth.with_y(GATE.y), NEST.yaw, 5.4, 1.5)
        } else {
            let yaw = 0.26 + (DOOR_YAW - 0.26) * u;
            (WOOD.mouth.with_y(MOUTH), yaw, 4.9, 1.9)
        };
        let back = Quat::from_rotation_y(yaw) * Vec3::Z;
        Some((
            middle,
            back * (far + (1.5 - far) * u) + Vec3::Y * (up + (0.15 - up) * u),
        ))
    }

    // --- on the clearing --------------------------------------------------------------

    pub(crate) fn walk_glade(
        &mut self,
        dir: Vec2,
        jump: Option<u64>,
        aids: crate::settings::Aids,
        dt: f32,
    ) {
        let was = self.clearing.sliding;
        let dir = if was { dir * 0.15 } else { dir };
        let mut on_moss = false;
        self.advance(dir, jump, aids, dt, |feet, v| {
            let (mut next, moss) = roam(feet + v * dt);
            on_moss = moss;
            let land = v.y <= 0. && next.y <= 0.01;
            if land {
                next.y = 0.01;
            }
            (next, land)
        });
        self.clearing.sliding = on_moss && !self.grounded;
        if self.clearing.sliding {
            // Down over the soft moss, never like a stone
            self.brake(2.4);
            if !was {
                self.sigh(self.tick);
            }
        }
    }
    /// He answers calmly, however many waves there are.
    fn sigh(&mut self, tick: u64) {
        if self
            .clearing
            .sighs
            .is_some_and(|(_, last)| self.tick < last + SIGH)
        {
            return;
        }
        let first = self.clearing.sighs.map_or(tick, |s| s.0);
        self.clearing.sighs = Some((first, tick));
    }
    /// A heart wave runs over the clearing and wakes the flowers it reaches.
    pub(crate) fn wake_flowers(&mut self, big: bool) {
        if !self.passage.glade || self.passing().is_some() {
            return;
        }
        let reach = if big { 5.5 } else { 3. };
        let arrives = |far: f32| self.tick + (155. * (far / reach).min(1.)) as u64;
        for i in 0..FLOWERS {
            let far = flower(i).at.xz().distance(self.feet.xz());
            if far < reach + 0.4 {
                let hit = arrives(far);
                let (now, lit) = (self.tick, &mut self.clearing.lit[i]);
                let first = lit.first().copied();
                lit.retain(|&t| Some(t) == first || now < t + FELT);
                lit.push(hit);
            }
        }
        let far = gap(self.feet).max(0.);
        if far < reach {
            self.sigh(arrives(far));
        }
    }
    /// Ticks since the waves have reached this flower, the first one before all others
    fn touched(&self, i: usize, ahead: f32) -> impl Iterator<Item = f32> {
        let now = self.tick as f32 + ahead;
        self.clearing.lit[i].iter().map(move |&t| now - t as f32)
    }
    /// Ticks since it has woken up
    fn woken(&self, i: usize, ahead: f32) -> f32 {
        let first = self.touched(i, ahead).reduce(f32::max);
        first.unwrap_or(-1.)
    }
    /// The flower rings in this very tick.
    pub fn rings(&self, i: usize) -> bool {
        self.clearing.lit[i].contains(&self.tick)
    }
    /// How many are awake
    #[cfg(any(test, feature = "playtest"))]
    pub fn bloomed(&self) -> usize {
        (0..FLOWERS).filter(|&i| self.woken(i, 0.) >= 0.).count()
    }
    /// Ticks since the last of them has woken up
    pub fn chorus(&self, ahead: f32) -> Option<f32> {
        let t = (0..FLOWERS)
            .map(|i| self.woken(i, ahead))
            .fold(f32::MAX, f32::min);
        (self.passage.glade && t >= 0.).then_some(t)
    }
    pub fn flower_open(&self, i: usize, ahead: f32) -> f32 {
        ease(self.woken(i, ahead), 0., 130.)
    }
    pub fn flower_glow(&self, i: usize, ahead: f32) -> f32 {
        let song = self.chorus(ahead).map_or(0., |t| {
            let t = t - 90. - 26. * i as f32;
            ease(t, 0., 30.) - ease(t, 60., 260.)
        });
        let hit = self
            .touched(i, ahead)
            .map(|t| ease(t, 0., 26.) - ease(t, 90., FELT as f32))
            .fold(song, f32::max);
        0.24 * self.flower_open(i, ahead) + 0.76 * hit
    }
    /// The blossom at the end of its stalk. Awake it turns to Leonie.
    pub fn flower_head(&self, i: usize, ahead: f32) -> Transform {
        let f = flower(i);
        let now = (self.tick as f32 + ahead) * DT + i as f32 * 1.7;
        let open = self.flower_open(i, ahead);
        let nod: f32 = self
            .touched(i, ahead)
            .filter(|t| *t > 0.)
            .map(|t| (t * 0.055).sin() * (-t * 0.014).exp())
            .sum();
        let nod = nod.clamp(-1.2, 1.2);
        let root = Quat::from_rotation_y(f.yaw);
        let side = (toward(f.at, self.feet) - f.yaw).sin();
        let tilt = 0.62 - 0.44 * open - 0.22 * nod + 0.035 * (now * 0.9).sin();
        Transform::from_translation(f.at + root * NECK * f.size)
            .with_rotation(
                root * Quat::from_rotation_y(0.50 * side * open)
                    * Quat::from_rotation_x(tilt)
                    * Quat::from_rotation_z(0.05 * (now * 0.7).sin()),
            )
            .with_scale(Vec3::splat(f.size * (1. + 0.07 * nod)))
    }
    /// Petal `k` of a ring inside that frame
    pub fn flower_petal(&self, i: usize, ring: usize, k: usize, ahead: f32) -> Transform {
        let count = PETALS[ring];
        let late = 5. * (k * 3 % count) as f32 + 34. * ring as f32;
        let t = self.woken(i, ahead) - late;
        let after = (t - 60.).max(0.);
        let open = ease(t, 0., 100.) + 0.13 * (after * 0.05).sin() * (-after * 0.014).exp();
        let now = (self.tick as f32 + ahead) * DT;
        let breath = 0.025 * (now * 1.1 + (i * 3 + k) as f32).sin();
        let turn = Quat::from_rotation_z(TAU * (k as f32 + 0.5 * ring as f32) / count as f32);
        // The inner ones stand up a little more.
        let lean = [0.10, 0.42][ring];
        let tilt = lean + (1.36 - lean) * (1. - open) + breath;
        let size = [1., 0.80][ring];
        let wide = size * (0.62 + 0.38 * open.min(1.));
        Transform::from_translation(turn * vec3(0., 0.17, [-0.05, -0.01][ring]))
            .with_rotation(turn * Quat::from_rotation_x(tilt))
            .with_scale(vec3(wide, size, size))
    }

    // --- the sleeping bear ----------------------------------------------------------------

    /// How full his lungs are: 1 after a calm breath, a little more after a sigh
    pub fn breath(&self, ahead: f32) -> f32 {
        let now = self.tick as f32 + ahead;
        let mut full = calm(now);
        if let Some(t) = self.listening() {
            let t = t as f32 + ahead;
            let share = ease(t, 0., 80.) - ease(t, LENGTH as f32 - 90., LENGTH as f32 - 5.);
            full += (deep(t) - full) * share;
        }
        if let Some((_, last)) = self.clearing.sighs {
            let t = now - last as f32;
            full += 0.45 * (ease(t, 0., 90.) - ease(t, 130., 330.));
        }
        full
    }
    /// What can be heard of his breath from this very tick on
    pub fn lungs(&self) -> Option<Lungs> {
        if !self.passage.glade {
            return None;
        }
        if let Some(t) = self.listening() {
            // In step with `deep`
            return match t {
                90 | 600 => Some(Lungs::In),
                330 => Some(Lungs::Sigh),
                830 => Some(Lungs::Out),
                _ => None,
            };
        }
        if let Some((_, last)) = self.clearing.sighs
            && (last..last + SIGH).contains(&self.tick)
        {
            return (self.tick == last + 105).then_some(Lungs::Sigh);
        }
        match self.tick % BREATH as u64 {
            0 => Some(Lungs::In),
            245 => Some(Lungs::Out),
            _ => None,
        }
    }
    /// How strongly the air comes out of his nose
    pub fn blows(&self, ahead: f32) -> f32 {
        ((self.breath(ahead - 2.) - self.breath(ahead + 2.)) * 36.).clamp(0., 1.)
    }
    pub fn bear_head(&self, ahead: f32) -> Transform {
        let full = self.breath(ahead);
        Transform::from_translation(HEAD + Vec3::Y * 0.040 * full)
            .with_rotation(Quat::from_rotation_y(HEAD_YAW) * Quat::from_rotation_x(-0.035 * full))
    }
    /// His face can be seen: 0 below the leaves, 1 without them
    pub fn bare(&self, ahead: f32) -> f32 {
        if !self.passage.bear {
            return 0.;
        }
        self.clearing.bared.map_or(1., |start| {
            ease((self.tick - start) as f32 + ahead, 60., 200.)
        })
    }
    /// A leaf of his blanket until it has flown away
    pub fn leaf(&self, i: usize, ahead: f32) -> Option<Transform> {
        let (at, [yaw, tilt, roll]) = LEAVES[i];
        let now = (self.tick as f32 + ahead) * DT;
        let puff = self.blows(ahead) * (0.35 + at.z.max(0.) * 0.8);
        let flutter = puff * (0.10 + 0.05 * (now * 11. + i as f32).sin());
        let lying = self.bear_head(ahead)
            * Transform::from_translation(at).with_rotation(
                Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(tilt - flutter)
                    * Quat::from_rotation_z(roll),
            );
        if !self.passage.bear {
            return Some(lying);
        }
        let age = (self.tick - self.clearing.bared?) as f32 + ahead - 4. * i as f32;
        let u = (age / WHIRL).max(0.);
        if u >= 1. {
            return None;
        }
        let h = |k: u32| noise(3100 + i as u32 * 17 + k);
        // Up with his breath, then down to the grass on both sides of him
        let aside = if at.x < 0. { -1. } else { 1. };
        let out = Quat::from_rotation_y(HEAD_YAW + aside * (0.75 + 0.8 * h(0))) * Vec3::Z;
        let far = (1. - (1. - u).powi(2)) * (1.3 + 1.1 * h(1));
        let start = lying.translation;
        let high = start.y * (1. - u) + 4. * u * (1. - u) * (0.75 + 0.6 * h(2));
        let sway = 0.22 * (u * 9. + h(3) * TAU).sin() * u;
        let side = out.cross(Vec3::Y);
        let axis = vec3(h(4) - 0.5, 0.35, h(5) - 0.5).normalize();
        Some(Transform {
            translation: (start + out * far + side * sway).with_y(high.max(0.05)),
            rotation: Quat::from_axis_angle(axis, u * (3. + 4. * h(6))) * lying.rotation,
            scale: Vec3::splat(1. - ease(u, 0.72, 1.)).max(Vec3::splat(0.001)),
        })
    }
    /// Light runs over the moss after a wave.
    pub fn stirring(&self, ahead: f32) -> f32 {
        self.clearing.sighs.map_or(0., |(_, last)| {
            let t = self.tick as f32 + ahead - last as f32;
            ease(t, 0., 50.) - ease(t, 130., 300.)
        })
    }
    /// Small blossoms on his back open when a wave has reached him.
    pub fn posy(&self, i: usize, ahead: f32) -> f32 {
        self.clearing.sighs.map_or(0., |(first, _)| {
            let t = self.tick as f32 + ahead - first as f32 - 9. * i as f32;
            ease(t, 20., 80.)
        })
    }

    // --- the scene ------------------------------------------------------------------------

    /// Ticks since Ina has noticed something about the hill
    pub fn listening(&self) -> Option<u64> {
        self.clearing.scene.map(|start| self.tick - start)
    }
    /// The first time that Leonie comes close to the hill
    pub(crate) fn try_hill(&mut self) {
        if !self.passage.glade
            || self.passage.bear
            || self.listening().is_some()
            || !self.grounded
            || self.goal != Goal::Follow
            || self.friends.held.is_some()
            || self.tick < self.clearing.came + 260
            || gap(self.feet) > 0.85
        {
            return;
        }
        self.clearing.scene = Some(self.tick);
        self.magic.press = None;
        self.heart.glide = false;
        self.halt();
    }
    /// One tick of it
    pub(crate) fn listen(&mut self, t: u64) {
        if t == BARE {
            self.passage.bear = true;
            self.clearing.bared = Some(self.tick);
        }
        if t >= LENGTH {
            self.clearing.scene = None;
            self.speed = 0.;
            return;
        }
        // From behind the hill she walks around it, on the shorter side.
        let half = vec2(3.7, 3.2);
        let angle = |p: Vec3| {
            let q = (p - HILL).xz() / half;
            q.x.atan2(q.y)
        };
        let (from, to) = (angle(self.feet), angle(MARK));
        let way = (to - from + TAU / 2.).rem_euclid(TAU) - TAU / 2.;
        let goal = if way.abs() > 0.75 {
            let a = from + 0.45 * way.signum();
            HILL + vec3(a.sin() * half.x, 0.01, a.cos() * half.y)
        } else {
            MARK
        };
        let whispers = (WORDS[1].0 - 40..WORDS[1].1).contains(&t);
        let look = if whispers { self.heart.companion } else { HEAD };
        self.step_to(goal, look);
        self.feet = around(self.feet).with_y(0.01);
    }
    pub(crate) fn ina_at_the_hill(&self) -> Option<(Vec3, f32)> {
        let t = self.listening()?;
        let tells = (WORDS[0].0..WORDS[0].1 - 90).contains(&t) || t + 40 >= WORDS[1].0;
        let look = if tells { self.feet } else { HEAD };
        Some((INA, toward(self.heart.companion, look)))
    }
    pub(crate) fn hill_words(&self) -> Option<(Who, Line)> {
        let t = self.listening()?;
        let word = WORDS.iter().find(|w| (w.0..w.1).contains(&t))?;
        Some((word.2, word.3))
    }
    /// Leonie lays a finger on her lips.
    pub fn hushes(&self, ahead: f32) -> f32 {
        let (from, to) = (WORDS[1].0 as f32, WORDS[1].1 as f32);
        self.listening().map_or(0., |t| {
            while_(t as f32 + ahead, from - 45., from, to - 70., to - 15.)
        })
    }
    pub(crate) fn hill_camera(&self, t: f32) -> (Vec3, Vec3) {
        SHOTS[1..]
            .iter()
            .fold((SHOTS[0].2, SHOTS[0].3), |(focus, offset), shot| {
                let u = ease(t, shot.0, shot.0 + shot.1);
                (focus.lerp(shot.2, u), offset.lerp(shot.3, u))
            })
    }

    // --- view and words -------------------------------------------------------------------

    /// The usual view of the clearing. It rises when Leonie goes behind the hill.
    pub(crate) fn glade_view(&self, pos: Vec3) -> (Vec3, Vec3) {
        let p = pos - CENTER;
        let behind = ease(-p.z, 0.8, 3.4);
        (
            CENTER + vec3(p.x * 0.72, 1.20 + 0.32 * p.y, p.z * 0.66 - 0.75),
            vec3(0., 4.25 + 1.5 * behind, 9.3 - 0.5 * behind),
        )
    }
    /// The picture of a hug comes from another side when the bear would be in it.
    pub(crate) fn hug_turn(&self) -> f32 {
        if !self.passage.glade || self.goal != Goal::Hug {
            return 0.;
        }
        let clear = |yaw: f32| {
            let arm = Quat::from_rotation_y(yaw) * vec3(0., 0.85, 3.62);
            let eye = self.feet + Vec3::Y * 0.74 + arm;
            (3..=10).all(|k| {
                let p = eye - arm * (1. - k as f32 * 0.1);
                BODIES.iter().all(|b| outwards(p, *b, 0.45).is_none())
            }) && (eye - CENTER).xz().length() < 8.6
        };
        (0..=8)
            .flat_map(|k| [k as f32, -k as f32])
            .map(|k| k * TAU / 16.)
            .find(|yaw| clear(*yaw))
            .unwrap_or(0.)
    }
    /// What the narrator says while nobody else speaks
    pub fn glade_title(&self) -> Option<Line> {
        if !self.passage.glade || self.acting() || self.goal == Goal::Hug {
            return None;
        }
        let since = self.tick - self.clearing.came;
        Some(if since < 520 {
            Line::Clearing
        } else if self.nearby(DOOR, 2.1) {
            Line::WayBack
        } else if !self.passage.bear {
            Line::WhatHill
        } else if self.chorus(0.).is_some() {
            Line::AllAwake
        } else {
            Line::WakeFlowers
        })
    }

    /// Puts them on the clearing for the gallery and the tests.
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage_glade(&mut self, feet: Vec3) {
        self.passage.island = true;
        self.cross(true);
        self.clearing.came = self.tick.saturating_sub(600);
        self.feet = feet;
        self.previous = feet;
        self.grounded = true;
        self.goal = Goal::Follow;
        self.heart.companion = feet + vec3(0.88, 0.58, 0.08);
    }
    /// All flowers have been awake for a while.
    #[cfg(feature = "playtest")]
    pub fn stage_flowers(&mut self) {
        let now = self.tick;
        self.clearing.lit = std::array::from_fn(|i| vec![now - 400, now - 20 * i as u64]);
        self.clearing.sighs = Some((now - 400, now - 60));
    }
    #[cfg(feature = "playtest")]
    pub fn stage_way(&mut self, into: bool, ticks: u64) {
        let end = if into { NEST } else { WOOD };
        if into {
            self.passage.island = true;
            self.arrive(TOP);
        } else {
            self.stage_glade(end.stand());
        }
        self.feet = end.stand();
        self.previous = self.feet;
        self.heart.companion = self.feet + vec3(0.88, 0.58, 0.08);
        self.clearing.way = Some(Way {
            start: self.tick,
            into,
            leonie: self.feet,
            ina: self.heart.companion,
        });
        for _ in 0..ticks {
            self.tick += 1;
            self.previous = self.feet;
            self.pass();
            self.follow();
            self.flutter();
        }
    }
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage_hill(&mut self, ticks: u64) {
        self.stage_glade(MARK + vec3(-0.9, 0., 0.3));
        self.clearing.scene = Some(self.tick);
        for _ in 0..ticks {
            self.tick += 1;
            self.previous = self.feet;
            if let Some(t) = self.listening() {
                self.listen(t);
            }
            self.follow();
            self.flutter();
        }
    }
}

/// Height and slope of the moss at a place on the hill, seen from its foot
pub fn moss(x: f32, z: f32) -> Option<(Vec3, Vec3)> {
    let p = HILL + vec3(x, 0., z);
    BODIES[..3]
        .iter()
        .filter_map(|(middle, half)| {
            let q = (p - middle) / half;
            let up = 1. - q.x * q.x - q.z * q.z;
            (up > 0.).then(|| {
                let at = p.with_y(half.y * up.sqrt());
                (at - HILL, ((at - middle) / (half * half)).normalize())
            })
        })
        .max_by(|a, b| a.0.y.total_cmp(&b.0.y))
}

#[cfg(test)]
mod tests;
