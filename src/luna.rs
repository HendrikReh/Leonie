//! The scene at the trunk of the Heart Tree. Fussel, a shy little shadow, takes a
//! blossom along. Professor Luna comes out at the same place, looking for her ball
//! of wool, sends the two up the tree and stays beside it from then on.
//!
//! Only the fixed clock counts, so a pause holds everybody still. This file knows
//! who is where and says what, room/luna.rs shows it.
use crate::{
    Journey,
    climb::TOP,
    heart::ease,
    movement::Goal,
    portal::{TREE, island_floor},
    props::Mood,
    room::passage::tip,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const LENGTH: u64 = 2480;
/// The tree has bloomed by then, and Ina has said so.
const WAIT: u64 = 230;
/// Fussel holds the blossom, and runs away with it.
pub const PLUCK: u64 = 480;
const DASH: f32 = 725.;
const GONE: f32 = 815.;
/// The ball of wool rolls out, Luna comes after it.
pub const ROLL: u64 = 1015;
const ENTER: f32 = 1085.;
const THERE: f32 = 1195.;
/// The way up opens.
pub const CALL: u64 = 2130;
const DT: f32 = 0.01;

/// The blossom Fussel takes: number and size on the tree
pub const MISSING: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Ina,
    Leonie,
    Luna,
}
impl Who {
    fn name(self) -> &'static str {
        match self {
            Self::Ina => "Ina",
            Self::Leonie => "Leonie",
            Self::Luna => "Luna",
        }
    }
}
/// Start and end of every sentence. It stays on the screen until the next one.
pub const WORDS: [(u64, u64, Who, &str); 6] = [
    (815, 1015, Who::Ina, "Da fehlt ja eine Blüte!"),
    (1185, 1385, Who::Luna, "Ach, diese Wolle!"),
    (1395, 1600, Who::Leonie, "Du kannst ja auch sprechen!"),
    (1610, 1850, Who::Luna, "Natürlich. Ich bin Professor Luna."),
    (1860, 2030, Who::Luna, "Das war ich nicht."),
    (
        2040,
        2440,
        Who::Luna,
        "Sechs Äste schlafen noch. Klettert hinauf!",
    ),
];
const WORDS_HOUSE: u64 = crate::homes::WORDS.0;
const LATER: &str = "Die Blüte? Ich glaube, jemand braucht sie.";
/// Short help for those who are still on their way up
const TIPS: [&str; 2] = [
    "Die goldene Blüte zeigt euch den Weg.",
    "Zweimal springen, dann schweben!",
];

const fn by(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(TREE.x + x, y, TREE.z + z)
}
/// Leonie's place in front of the tree, and Ina beside her
const MARK: Vec3 = by(0.25, 0.01, 2.5);
const INA: Vec3 = by(1.15, 0.61, 2.5);
/// Behind the trunk nobody sees who comes and goes.
const HIDE: Vec3 = by(-0.25, 0., -1.35);
const PEEK: Vec3 = by(-1.10, 0., -0.62);
const LANDING: Vec3 = by(-2.35, 0., 0.95);
const TALK: Vec3 = by(-1.95, 0., 2.05);
/// Where Luna sits from then on
pub const HOME: Vec3 = by(-1.80, 0., 1.05);
/// Radius of the ball of wool, its middle is the origin.
pub const BALL: f32 = 0.155;
const WOOL: Vec3 = by(-1.05, BALL, 2.95);
const WOOL_HOME: Vec3 = by(-1.12, BALL, 1.62);

#[derive(Default)]
pub struct Meeting {
    start: Option<u64>,
    /// When Luna sent them up. The blossoms open one after the other.
    pub called: Option<u64>,
    /// Leonie is near Luna, for how many times now
    beside: bool,
    visits: usize,
}

/// Somebody on the stage. The feet are the origin.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub at: Vec3,
    pub yaw: f32,
    /// Forwards and to the left
    pub nod: f32,
    pub roll: f32,
    /// Below 1 flat and wide, above it long and thin
    pub tall: f32,
    pub mood: Mood,
}
impl Pose {
    fn new(at: Vec3, yaw: f32) -> Self {
        Self {
            at,
            yaw,
            nod: 0.,
            roll: 0.,
            tall: 1.,
            mood: default(),
        }
    }
    pub fn transform(&self) -> Transform {
        let wide = self.tall.recip().sqrt();
        Transform::from_translation(self.at)
            .with_rotation(
                Quat::from_rotation_y(self.yaw)
                    * Quat::from_rotation_z(self.roll)
                    * Quat::from_rotation_x(self.nod),
            )
            .with_scale(vec3(wide, self.tall, wide))
    }
}

/// A smooth way through all the points, `u` from 0 to 1
pub(crate) fn curve(points: &[Vec3], u: f32) -> Vec3 {
    let last = points.len() - 1;
    let s = u.clamp(0., 1.) * last as f32;
    let i = (s as usize).min(last - 1);
    let f = s - i as f32;
    let p = |k: usize| points[k.min(last)];
    let (a, b, c, d) = (p(i.saturating_sub(1)), p(i), p(i + 1), p(i + 2));
    0.5 * (2. * b
        + (c - a) * f
        + (2. * a - 5. * b + 4. * c - d) * f * f
        + (3. * b - a - 3. * c + d) * f * f * f)
}
pub(crate) fn toward(from: Vec3, to: Vec3) -> f32 {
    (to.x - from.x).atan2(to.z - from.z)
}
fn heading(points: &[Vec3], u: f32) -> f32 {
    toward(curve(points, u - 0.02), curve(points, u + 0.02))
}
pub(crate) fn turn(from: f32, to: f32, u: f32) -> f32 {
    from + ((to - from + PI).rem_euclid(TAU) - PI) * u
}
/// 0 before a, 1 between b and c, 0 again after d
pub(crate) fn while_(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    ease(t, a, b) - ease(t, c, d)
}

/// Fussel until he is behind the trunk again
fn fussel(t: f32) -> Option<Pose> {
    let blossom = TREE + tip(-1., MISSING);
    let under = (blossom + vec3(0.30, 0., 0.10)).with_y(0.);
    let grab = blossom + vec3(0.10, -0.92, 0.12);
    let mut pose = Pose::new(HIDE, 0.12);
    if t < 290. {
        // A look, back again, and a longer look
        let u = while_(t, 90., 128., 168., 188.) + ease(t, 222., 262.);
        if u <= 0. {
            return None;
        }
        pose.at = HIDE.lerp(PEEK, u);
        pose.roll = 0.30 * u;
        pose.mood.ears = -0.6;
        pose.tall = 1. - 0.05 * while_(t, 128., 140., 150., 168.);
    } else if t < 385. {
        let way = [PEEK, by(-1.75, 0., 0.25), by(-2.7, 0., 0.75), under];
        let u = ease(t, 290., 385.);
        let step = ((t - 290.) * 0.36).sin();
        pose.at = curve(&way, u) + Vec3::Y * 0.045 * step.abs();
        pose.yaw = turn(0.12, heading(&way, u), ease(t, 290., 312.));
        pose.yaw = turn(pose.yaw, -0.35, ease(t, 362., 385.));
        pose.roll = 0.30 * (1. - ease(t, 290., 315.)) + 0.09 * step;
        pose.mood.ears = -0.3;
        pose.mood.arms = 0.2;
    } else if t < PLUCK as f32 {
        // Light as down he floats up to the blossom.
        let up = ease(t, 412., 470.);
        pose.at = under.lerp(grab, up);
        pose.yaw = -0.35 + 0.35 * up;
        pose.nod = -0.32 * while_(t, 385., 402., 440., 470.);
        pose.tall = 1. - 0.18 * while_(t, 392., 408., 410., 422.)
            + 0.10 * while_(t, 412., 430., 455., 480.);
        pose.mood.arms = ease(t, 400., 440.);
        pose.mood.ears = 0.5 * up;
    } else if t < 640. {
        // Down again below the blossom like below an umbrella
        let u = ((t - PLUCK as f32) / 160.).clamp(0., 1.);
        let sway = (t - PLUCK as f32) * 0.050;
        pose.at = grab.lerp(LANDING, ease(u, 0., 1.));
        pose.at.y = grab.y * (1. - u.powf(1.25));
        let free = while_(t, 480., 505., 610., 640.);
        pose.at.x += 0.24 * sway.sin() * free;
        pose.roll = -0.20 * sway.cos() * free;
        pose.yaw = 0.3 * u;
        pose.tall = 1. + 0.07 * while_(t, 480., 484., 490., 505.);
        pose.mood.arms = 1.;
        pose.mood.ears = 0.7;
    } else if t < DASH {
        // Somebody is watching him!
        let eyes = toward(LANDING, MARK);
        pose.at = LANDING + Vec3::Y * 0.17 * (PI * ease(t, 660., 682.)).sin();
        pose.yaw = turn(0.3, eyes, ease(t, 650., 668.));
        let fright = ease(t, 655., 662.);
        let shiver = (t * 1.1).sin() * while_(t, 684., 690., 712., 722.);
        pose.roll = 0.025 * shiver;
        pose.tall = 1. - 0.20 * while_(t, 638., 645., 647., 658.)
            + 0.08 * while_(t, 658., 664., 676., 688.)
            - 0.10 * ease(t, 690., 706.);
        pose.mood.arms = 1.;
        pose.mood.ears = 0.7 + 0.3 * fright - 1.6 * ease(t, 686., 704.);
    } else if t < GONE {
        let way = [LANDING, by(-1.75, 0., 0.05), by(-1.25, 0., -0.85), HIDE];
        let u = (t - DASH) / (GONE - DASH);
        let u = u * u * (1.6 - 0.6 * u);
        pose.at = curve(&way, u) + Vec3::Y * 0.10 * ((t - DASH) * 0.21).sin().abs();
        let eyes = toward(LANDING, MARK);
        pose.yaw = turn(eyes, heading(&way, u), ease(t, DASH, DASH + 14.));
        pose.nod = 0.22;
        pose.mood.arms = 1.;
        pose.mood.ears = -1.;
    } else {
        return None;
    }
    Some(pose)
}

/// The blossom in Fussel's hands. It turns from the tree to the sky, and for a
/// moment he hides his face behind it.
fn stolen(t: f32) -> Option<Transform> {
    if t < PLUCK as f32 {
        return None;
    }
    let holder = fussel(t)?.transform();
    let u = ease(t, PLUCK as f32, PLUCK as f32 + 45.);
    let shy = while_(t, 686., 704., DASH, DASH + 16.);
    let place = vec3(0., 0.92, 0.06).lerp(vec3(0., 0.56, 0.42), shy);
    let tilt = -(FRAC_PI_2 - 0.18) * (1. - 0.62 * shy);
    let above = Transform::from_translation(holder.translation + holder.rotation * place)
        .with_rotation(holder.rotation * Quat::from_rotation_x(tilt));
    let home = TREE + tip(-1., MISSING);
    Some(
        Transform::from_translation(home.lerp(above.translation, u))
            .with_rotation(Quat::IDENTITY.slerp(above.rotation, u))
            .with_scale(Vec3::splat(1.12 - 0.22 * u)),
    )
}

const TRAIL: [Vec3; 5] = [
    by(-0.25, BALL, -1.35),
    by(-1.40, BALL, -0.95),
    by(-2.05, BALL, 0.55),
    by(-1.75, BALL, 2.30),
    WOOL,
];
fn rolled(t: f32) -> f32 {
    let u = ((t - ROLL as f32) / 160.).clamp(0., 1.);
    1. - (1. - u).powi(2)
}
/// How much of the thread lies on the grass: from here to there
fn unwound(t: f32) -> (f32, f32) {
    (0.97 * ease(t, 1620., 2020.), rolled(t))
}
fn wool(t: f32) -> Option<Transform> {
    if t < ROLL as f32 {
        return None;
    }
    let way = [WOOL, by(-0.85, BALL, 2.35), WOOL_HOME];
    let on = ease(t, 2075., 2190.);
    let (at, yaw, far) = if on > 0. {
        (curve(&way, on), heading(&way, on), 5.2 + 1.4 * on)
    } else {
        let u = rolled(t);
        (curve(&TRAIL, u), heading(&TRAIL, u), 5.2 * u)
    };
    Some(
        Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(far / BALL)),
    )
}

/// Luna from behind the trunk to her place beside it. She speaks with her ears,
/// her eyes and her tail, her mouth stays shut.
fn professor(t: f32) -> Option<Pose> {
    if t < ENTER {
        return None;
    }
    let to_wool = toward(TALK, WOOL);
    // A little more towards the viewer than to Leonie
    let to_her = toward(TALK, MARK) - 0.32;
    let mut pose = if t < THERE {
        let way = [HIDE, by(-1.45, 0., -1.0), by(-2.1, 0., 0.45), TALK];
        let u = ease(t, ENTER, THERE);
        let hop = (u * PI * 5.).sin().abs();
        let mut pose = Pose::new(curve(&way, u) + Vec3::Y * 0.15 * hop, 0.);
        pose.yaw = turn(heading(&way, u), to_wool, ease(t, THERE - 25., THERE));
        pose.nod = 0.10 - 0.16 * hop;
        pose.mood.ears = -0.35;
        pose
    } else if t < 2060. {
        Pose::new(TALK, turn(to_wool, to_her, ease(t, 1392., 1425.)))
    } else {
        let way = [TALK, by(-2.35, 0., 1.6), HOME];
        let u = ease(t, 2075., 2180.);
        let walk = while_(t, 2075., 2090., 2165., 2180.);
        let step = ((t - 2075.) * 0.19).sin().abs();
        let mut pose = Pose::new(curve(&way, u) + Vec3::Y * 0.07 * step * walk, to_her);
        pose.yaw = turn(to_her, heading(&way, u), ease(t, 2070., 2095.));
        pose.yaw = turn(pose.yaw, 0.35, ease(t, 2160., 2200.));
        pose
    };
    // Down to the wool, and she shakes a loop off her ear.
    let sulks = while_(t, THERE - 10., THERE + 15., 1375., 1395.);
    let shakes = while_(t, 1238., 1248., 1290., 1302.);
    pose.nod += 0.17 * sulks;
    pose.yaw += 0.24 * shakes * ((t - 1238.) * 0.34).sin();
    pose.mood.ears -= 0.55 * sulks;
    // Oh, somebody heard her.
    let pricks = while_(t, 1390., 1398., 1600., 1625.);
    pose.mood.ears += pricks;
    pose.tall += 0.035 * pricks;
    // A professor introduces herself with a nod.
    let proud = while_(t, 1610., 1640., 1835., 1860.);
    pose.nod += -0.10 * proud + 0.26 * while_(t, 1745., 1768., 1778., 1800.);
    pose.tall += 0.045 * proud;
    pose.mood.ears += 0.45 * proud;
    pose.mood.shut += while_(t, 1640., 1655., 1690., 1706.) + while_(t, 1750., 1765., 1780., 1796.);
    // It was not her. She looks away, and her tail tells how she feels.
    let away = while_(t, 1862., 1885., 2005., 2040.);
    pose.yaw += -0.75 * away;
    pose.mood.ears -= 0.75 * away;
    pose.mood.tail += away;
    pose.mood.shut += while_(t, 1900., 1912., 1935., 1948.);
    // Up there!
    let up = while_(t, 2036., 2062., 2400., 2470.);
    pose.nod -= 0.24 * up;
    pose.mood.ears += 0.8 * up;
    Some(pose)
}

/// The view, one shot after the other: start, length of the way there, focus and
/// distance
const SHOTS: [(f32, f32, Vec3, Vec3); 9] = [
    (0., 1., by(-1.25, 0.80, 0.0), vec3(0.45, 0.40, 4.9)),
    // Out to the tip of the branch and back down
    (300., 90., by(-2.15, 1.75, 0.4), vec3(1.00, 0.55, 6.2)),
    (600., 70., by(-1.15, 0.78, 0.9), vec3(0.45, 0.55, 5.0)),
    (800., 70., by(-2.45, 2.35, 0.7), vec3(1.10, -0.25, 5.0)),
    (1005., 75., by(-1.25, 0.72, 1.4), vec3(0.35, 0.65, 5.1)),
    // Luna and Leonie face to face
    (1190., 80., by(-0.85, 0.80, 2.2), vec3(0.05, 0.50, 4.2)),
    (1605., 60., by(-1.02, 0.70, 2.1), vec3(0.42, 0.34, 3.5)),
    // The whole tree with its sleeping branches
    (2052., 110., by(0., 4.35, 0.6), vec3(0., 1.9, 14.6)),
    (2425., 55., by(-0.2, 2.6, 0.9), vec3(0., 3.9, 13.4)),
];

/// Nobody walks through a cat.
pub fn around(p: Vec3) -> Vec3 {
    let away = (p - HOME).xz();
    let near = away.length();
    if p.y > 0.95 || near > 0.62 {
        return p;
    }
    let out = away.try_normalize().unwrap_or(Vec2::Y);
    let step = (0.62 - near).min(0.06);
    p + vec3(out.x, 0., out.y) * step
}

impl Journey {
    /// Ticks since the scene at the trunk began
    pub fn meeting(&self) -> Option<u64> {
        self.luna.start.map(|start| self.tick - start)
    }
    /// One of the scenes at the Heart Tree and behind it
    pub fn acting(&self) -> bool {
        self.meeting().is_some()
            || self.moving().is_some()
            || self.opening().is_some()
            || self.passing().is_some()
            || self.listening().is_some()
    }
    /// A story plays, the controls rest.
    pub fn on_stage(&self) -> bool {
        self.scene().is_some() || self.acting()
    }
    /// After the next heart wave, as soon as Leonie stands on the grass
    pub(crate) fn try_meeting(&mut self) {
        let bloomed = self
            .passage
            .bloom_tick
            .is_some_and(|tick| self.tick >= tick + WAIT);
        if self.passage.luna
            || self.meeting().is_some()
            || !self.passage.island
            || !bloomed
            || !self.grounded
            || self.feet.y > 0.05
            || self.goal != Goal::Follow
            || self.friends.held.is_some()
        {
            return;
        }
        self.luna.start = Some(self.tick);
        self.magic.press = None;
        self.heart.glide = false;
        self.halt();
    }
    /// Sets up a moment of the scene for the gallery and the tests.
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage_meeting(&mut self, ticks: u64) {
        self.passage.bloom_tick = Some(self.tick - WAIT);
        self.goal = Goal::Follow;
        self.grounded = true;
        self.try_meeting();
        for _ in 0..ticks {
            self.tick += 1;
            self.previous = self.feet;
            if let Some(t) = self.meeting() {
                self.meet(t);
            }
            self.follow();
            self.flutter();
        }
    }
    /// One tick of the scene. Leonie walks to her place and looks around.
    pub(crate) fn meet(&mut self, t: u64) {
        if t == CALL {
            self.luna.called = Some(self.tick);
        }
        if t >= LENGTH {
            self.luna.start = None;
            self.passage.luna = true;
            self.speed = 0.;
            return;
        }
        let q = (self.feet - TREE).xz();
        let round = q.x.atan2(q.y);
        // From behind the tree she goes around it.
        let goal = if round.abs() > 1.1 {
            let a = round - 0.5 * round.signum();
            TREE + vec3(a.sin(), 0., a.cos()) * 2.4
        } else {
            MARK
        };
        let way = (goal - self.feet).xz();
        let near = way.length();
        let v = if goal == MARK && near < 0.04 {
            Vec2::ZERO
        } else {
            (way * 5.).clamp_length(0.5, 4.4)
        };
        self.feet = island_floor(self.feet + vec3(v.x, 0., v.y) * DT).with_y(0.01);
        self.speed = v.length();
        let yaw = if self.speed > 0. {
            v.x.atan2(v.y)
        } else {
            toward(self.feet, self.looks_at(t as f32))
        };
        self.yaw = turn(self.yaw, yaw, if self.speed > 0. { 0.2 } else { 0.09 });
        self.step += self.speed * DT * 3.2;
    }
    /// Whoever Leonie and Ina watch
    fn looks_at(&self, t: f32) -> Vec3 {
        if t < GONE {
            fussel(t).map_or(PEEK, |p| p.at)
        } else if t < ROLL as f32 {
            self.heart.companion
        } else if t < 2075. {
            professor(t).map_or(by(-1.6, 0., -0.4), |p| p.at)
        } else {
            TREE
        }
    }
    /// Ina's place in a scene and where she looks
    pub fn ina_meets(&self) -> Option<(Vec3, f32)> {
        if let Some(place) = self
            .ina_shows_the_house()
            .or_else(|| self.ina_at_the_gate())
            .or_else(|| self.ina_at_the_hill())
        {
            return Some(place);
        }
        let t = self.meeting()? as f32;
        let gap = TREE + tip(-1., MISSING);
        // She flies up to the empty twig and turns to Leonie.
        let up = (GONE - 8. ..ROLL as f32 - 10.).contains(&t);
        let at = if up {
            gap + vec3(0.95, -0.42, 0.45)
        } else {
            INA
        };
        let look = if up && t < 905. {
            gap
        } else if up {
            MARK + Vec3::Z * 1.6
        } else if (GONE..ROLL as f32).contains(&t) {
            by(-1.6, 0., 0.5)
        } else {
            self.looks_at(t)
        };
        Some((at, toward(self.heart.companion, look)))
    }
    pub(crate) fn meeting_words(&self) -> Option<(Who, &'static str)> {
        let t = self.meeting()?;
        let last = WORDS.iter().rfind(|w| w.0 <= t)?;
        (t < WORDS[WORDS.len() - 1].1).then_some((last.2, last.3))
    }
    /// This one is speaking right now.
    pub fn says(&self, who: Who) -> bool {
        // As long as it takes to say it, although it can be read for longer
        let house = self
            .moving()
            .is_some_and(|t| (WORDS_HOUSE..WORDS_HOUSE + 260).contains(&t));
        if who == Who::Ina && (house || self.sleepy().is_some()) {
            return true;
        }
        if let Some(t) = self.listening() {
            let words = crate::glade::WORDS;
            return words
                .iter()
                .any(|w| w.2 == who && (w.0..w.0 + 170).contains(&t));
        }
        self.meeting()
            .is_some_and(|t| WORDS.iter().any(|w| w.2 == who && (w.0..w.1).contains(&t)))
    }
    /// What is written on the screen, with the name in front of it
    pub fn spoken(&self) -> Option<String> {
        let (who, words) = if self.meeting().is_some() {
            self.meeting_words()?
        } else if self.listening().is_some() {
            self.hill_words()?
        } else if let Some(t) = self.moving() {
            let (from, to, words) = crate::homes::WORDS;
            (from..to).contains(&t).then_some((Who::Ina, words))?
        } else if let Some(words) = self.sleepy() {
            (Who::Ina, words)
        } else {
            (Who::Luna, self.luna_says()?)
        };
        Some(format!("{}: „{words}“", who.name()))
    }
    pub fn meeting_camera(&self, t: f32) -> (Vec3, Vec3) {
        SHOTS[1..]
            .iter()
            .fold((SHOTS[0].2, SHOTS[0].3), |(focus, offset), shot| {
                let u = ease(t, shot.0, shot.0 + shot.1);
                (focus.lerp(shot.2, u), offset.lerp(shot.3, u))
            })
    }

    /// Leonie comes to see Luna. Each time she has something else to say.
    pub(crate) fn visit_luna(&mut self) {
        let here = self.passage.luna && self.passage.island && self.feet.y < 0.3;
        let near = self.feet.xz().distance(HOME.xz());
        let was = self.luna.beside;
        self.luna.beside = here && near < if was { 2.7 } else { 2.1 };
        if self.luna.beside && !was {
            self.luna.visits += 1;
        }
    }
    pub fn luna_says(&self) -> Option<&'static str> {
        let quiet = !self.luna.beside || self.goal == Goal::Hug || self.travel_line().is_some();
        if quiet {
            return None;
        }
        let up = self.climb.best > TOP;
        Some(match self.luna.visits % (TIPS.len() + 1) {
            n if n > 1 && !up => TIPS[n - 2],
            0 if !up => TIPS[TIPS.len() - 1],
            _ => LATER,
        })
    }
    /// One blossom is missing on the tree from then on.
    pub fn blossom_gone(&self) -> bool {
        self.passage.luna || self.meeting().is_some_and(|t| t >= PLUCK)
    }
    fn stage_time(&self, ahead: f32) -> Option<f32> {
        self.meeting().map(|t| t as f32 + ahead)
    }
    pub fn fussel(&self, ahead: f32) -> Option<Pose> {
        fussel(self.stage_time(ahead)?)
    }
    pub fn stolen_blossom(&self, ahead: f32) -> Option<Transform> {
        stolen(self.stage_time(ahead)?)
    }
    /// Luna at the Heart Tree
    pub fn professor(&self, ahead: f32) -> Option<Pose> {
        if let Some(t) = self.stage_time(ahead) {
            return professor(t);
        }
        if !(self.passage.luna && self.at_tree()) {
            return None;
        }
        // She turns to Leonie when she comes near.
        let near = 1. - ease(self.feet.xz().distance(HOME.xz()), 2.0, 3.4);
        let mut pose = Pose::new(HOME, turn(0.35, toward(HOME, self.feet), near * 0.85));
        // And she looks up to those who climb.
        pose.nod = -0.20 * ease(self.feet.y, 0.8, 2.6);
        pose.mood.ears = 0.4 * near;
        Some(pose)
    }
    pub fn wool(&self, ahead: f32) -> Option<Transform> {
        if let Some(t) = self.stage_time(ahead) {
            return wool(t);
        }
        (self.passage.luna && self.at_tree()).then(|| Transform::from_translation(WOOL_HOME))
    }
    /// Piece `i` of `n` of the thread that the ball leaves behind
    pub fn thread(&self, i: usize, n: usize, ahead: f32) -> Option<Transform> {
        let t = self.stage_time(ahead)?;
        let u = (i as f32 + 0.5) / n as f32;
        let (from, to) = unwound(t);
        if !(from..to).contains(&u) {
            return None;
        }
        let point = |u: f32| {
            let p = curve(&TRAIL, u);
            let side = Quat::from_rotation_y(heading(&TRAIL, u)) * Vec3::X;
            (p + side * 0.07 * (u * 31.).sin()).with_y(0.045)
        };
        let half = 0.5 / n as f32;
        let (a, b) = (point(u - half), point(u + half));
        Some(
            Transform::from_translation((a + b) * 0.5)
                .looking_to((b - a).try_normalize().unwrap_or(Vec3::X), Vec3::Y)
                .with_scale(vec3(0.026, 0.026, a.distance(b) * 1.35)),
        )
    }
    /// The loop of wool on Luna's ear until she has shaken it off
    pub fn loop_of_wool(&self, ahead: f32) -> Option<Transform> {
        let t = self.stage_time(ahead).filter(|t| *t < 1345.)?;
        let luna = professor(t)?.transform();
        let on = Transform::from_translation(vec3(0.20, 1.06, 0.14))
            .with_rotation(Quat::from_rotation_z(-0.42) * Quat::from_rotation_x(0.25));
        let worn = luna * on;
        let fall = ((t - 1282.) / 26.).clamp(0., 1.);
        let floor = by(-1.42, 0.02, 2.30);
        let mut at = worn.translation.lerp(floor, fall);
        at.y = worn.translation.y + (floor.y - worn.translation.y) * fall * fall;
        let fade = 1. - ease(t, 1325., 1345.);
        Some(
            Transform::from_translation(at)
                .with_rotation(worn.rotation.slerp(Quat::IDENTITY, fall))
                .with_scale(Vec3::splat(0.17) * fade.max(0.001)),
        )
    }
}

#[cfg(test)]
mod tests;
