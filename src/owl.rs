//! The white owl on black paper is the first of Leonie's pictures that comes to
//! life. Before the Heartstone has woken Ina it hangs over the bed like all the
//! others. When the two come back to the bedroom later, it blinks. A heart wave
//! lets it out: it takes a round through the room and sits down close to them.
//!
//! The picture stays on the wall. There is one owl only, and it is back on its
//! sheet as soon as Leonie leaves for the garden, so it can be woken every time.
//! Nobody has to do any of this, and only the first flight takes the camera along.
use crate::{
    Journey,
    glide::noise,
    heart::ease,
    luna::{curve, toward, turn, while_},
    movement::{Goal, Interaction, TENT},
    voice::Line,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_8, TAU};

/// Middle of the black sheet, as art/zimmer/build.py hangs it
pub const PAPER: Vec3 = vec3(-5.59, 3.77, -4.391);
/// Where the owl stands on the painted twig
const TWIG: Vec3 = vec3(PAPER.x, PAPER.y - 0.325, PAPER.z);
/// The joint of the head above the feet, see art/eule/build.py
pub const NECK: f32 = 0.335;
/// Height of the painted eyes above the middle of the sheet
pub const EYES: f32 = 0.114;

/// Ticks after which a visit begins with a blink, and what Ina says about it
pub const BLINK: u64 = 150;
pub const WORDS: u64 = 205;
/// The picture shimmers, then the owl on it moves.
const STIRS: u64 = 30;
/// It hangs in the air before the sheet, and flies off.
pub const HOOT: u64 = 232;
pub const OFF: u64 = 275;
/// So long the camera stays after the first landing
const REST: u64 = 45;
/// Without Leonie it falls asleep after this time.
const DROWSY: u64 = 2600;

/// A place to sit, out of everybody's way
#[derive(Clone, Copy, Debug)]
pub struct Perch {
    pub at: Vec3,
    pub yaw: f32,
    /// Best seen from the bed
    bed: bool,
}
const fn perch(x: f32, y: f32, z: f32, yaw: f32, bed: bool) -> Perch {
    Perch {
        at: vec3(x, y, z),
        yaw,
        bed,
    }
}
pub const PERCHES: [Perch; 8] = [
    // The front rail of the loft bed, between the rainbow and the slide
    perch(-3.30, 2.205, -1.82, 0.15, false),
    // The rail along the wall
    perch(-2.55, 2.275, -4.17, -0.25, true),
    perch(-5.05, 2.275, -4.17, 0.30, true),
    // The table with the paper, and the shelf over the toy kitchen
    perch(6.66, 1.20, -1.86, -1.05, false),
    perch(6.80, 2.535, 1.95, -1.15, false),
    // On the rug around the butterfly, where the camera nearly always shows it.
    // Further to the left the wall of the hall would hide it.
    perch(1.00, 0.03, 0.40, 0.10, false),
    perch(1.50, 0.03, 2.90, -0.15, false),
    perch(-0.40, 0.03, 1.90, 0.05, false),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum State {
    /// Only the picture on the wall
    #[default]
    Paper,
    Waking(u64),
    Flying {
        from: Vec3,
        yaw: f32,
        to: usize,
        start: u64,
        ticks: u64,
        /// Once around the room
        round: bool,
    },
    Sitting {
        perch: usize,
        since: u64,
    },
}

#[derive(Default)]
pub struct Owl {
    state: State,
    /// When this visit to the bedroom began
    visit: Option<u64>,
    /// A wave has reached the sheet. It waits until Leonie stands on her feet.
    called: bool,
    /// The two have seen it come alive.
    known: bool,
    /// The first flight, with the camera
    show: Option<u64>,
    /// Last time it was glad to see somebody
    pub hoot: Option<u64>,
    stir: u64,
    /// 1 fast asleep
    sleep: f32,
    /// Ticks for which another perch would have been nicer
    away: u16,
    beside: bool,
}

/// How the owl looks right now
#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub place: Transform,
    pub head: Quat,
    /// 0 folded, 1 above the head
    pub wings: f32,
    pub shut: f32,
}
impl Bird {
    fn at(at: Vec3, yaw: f32) -> Self {
        Self {
            place: Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)),
            head: Quat::IDENTITY,
            wings: 0.,
            shut: 0.,
        }
    }
    /// Below 1 short and wide, above it long and thin
    fn stretch(&mut self, tall: f32) {
        let wide = tall.recip().sqrt();
        self.place.scale *= vec3(wide, tall, wide);
    }
    /// Forwards and to the side
    fn lean(&mut self, nod: f32, roll: f32) {
        self.place.rotation *= Quat::from_rotation_z(roll) * Quat::from_rotation_x(nod);
    }
}

/// What can be heard of it
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    Paper,
    Wing,
    Feet,
    Hoot,
}

/// Radians per tick of the wings
const BEAT: f32 = 0.27;
fn flap(t: f32) -> f32 {
    0.58 + 0.27 * (t * BEAT).sin()
}
/// Do the wings push down just now?
fn strokes(t: f32) -> bool {
    let turn = |t: f32| ((t * BEAT / TAU) - 0.3).floor();
    turn(t) != turn(t - 1.)
}

/// Off the paper: flat and still, then rounder and rounder, and out
fn waking(t: f32) -> Bird {
    let round = ease(t, 105., 190.);
    let out = 0.058 + 0.26 * ease(t, 150., 205.) + 0.42 * ease(t, 208., 255.);
    let jump = while_(t, 208., 222., 226., 246.);
    let up = 0.16 * jump + 0.14 * ease(t, 226., 262.);
    let mut bird = Bird::at(TWIG + vec3(0., up, out), 0.);
    bird.place.scale.z = 0.22 + 0.78 * round;
    // It takes a deep breath, ducks and leaps.
    bird.stretch(
        1. + 0.07 * while_(t, 120., 160., 172., 190.) - 0.13 * while_(t, 186., 200., 203., 212.)
            + 0.10 * while_(t, 206., 216., 224., 240.),
    );
    bird.lean(
        0.,
        0.085 * (t * 0.31).sin() * while_(t, 92., 112., 168., 186.),
    );
    let look = while_(t, 118., 130., 142., 152.) - while_(t, 146., 156., 168., 180.);
    bird.head = Quat::from_rotation_z(-0.16 * look) * Quat::from_rotation_y(0.5 * look * round);
    bird.shut = while_(t, 42., 50., 58., 66.) + while_(t, 76., 82., 86., 93.);
    bird.wings = 0.10 * while_(t, 128., 142., 150., 166.) + flap(t) * ease(t, 200., 216.).min(1.);
    bird
}

/// The way through the air. It stays above the bed and in front of the tent.
fn way(from: Vec3, to: Vec3, round: bool) -> Vec<Vec3> {
    // Past the tent on the side of the carpet
    let around = [
        vec3(1.75, 3.25, 1.05),
        vec3(3.95, 3.05, 1.35),
        vec3(5.65, 2.75, 0.75),
    ];
    let mut points = vec![from];
    if round {
        points.extend([
            vec3(-4.40, 3.95, -2.30),
            vec3(-2.10, 3.75, -0.10),
            vec3(0.20, 3.45, 0.55),
        ]);
        if to.x > 2. {
            points.extend(around);
        } else {
            points.push(vec3(0.50, 3.25, -0.95));
            points.push(if to.y < 1. {
                over(to, vec3(0.50, 3.25, -0.95))
            } else {
                to + vec3(0.85, 0.75, 0.75)
            });
        }
        points.push(to);
        return points;
    }
    if from.x.min(to.x) < 2. && from.x.max(to.x) > 2. {
        if from.x.min(to.x) < 0. {
            points.push(vec3(-1.20, 3.35, -0.20));
        }
        points.extend(around);
        if to.x < 2. {
            points[1..].reverse();
        }
        if from.y < 1. {
            points.insert(1, over(from, points[1]));
        }
        if to.y < 1. {
            points.push(over(to, points[points.len() - 1]));
        }
        points.push(to);
        return points;
    }
    // From one end of the rug to the other just above their heads
    let floor = if from.y.max(to.y) < 1. { 1.85 } else { 2.45 };
    let high = from.y.max(to.y).max(floor);
    let far = from.xz().distance(to.xz());
    let mut middle = from.lerp(to, 0.5);
    middle.y = high + 0.35 + 0.08 * far;
    middle.z = middle.z.max(-1.6 + 0.24 * far);
    if from.x > 2. {
        middle.x -= 0.9;
    }
    points.extend([
        from.lerp(middle, 0.5).with_y(middle.y - 0.1),
        middle,
        to.lerp(middle, 0.3).with_y(to.y.max(high - 0.5) + 0.35),
        to,
    ]);
    points
}

/// Above a place on the rug, on the side of `other`. It comes down steeply there,
/// so that it never meets anybody's hat.
fn over(place: Vec3, other: Vec3) -> Vec3 {
    let way = (other - place).with_y(0.).clamp_length_max(0.8);
    (place + way).with_y(2.05)
}
/// The tent with its roof and the star on top
fn in_tent(p: Vec3) -> bool {
    let away = p.xz().distance(TENT.xz());
    away < 1.7 && p.y < 3.95 - 0.95 * away
}
/// Ticks a flight takes
fn takes(points: &[Vec3]) -> u64 {
    let length: f32 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
    (length * 34.5).clamp(95., 420.) as u64
}

fn aloft(from: Vec3, yaw: f32, to: Perch, round: bool, t: f32, ticks: f32) -> Bird {
    let points = way(from, to.at, round);
    let u = (t / ticks).clamp(0., 1.);
    // A soft start and a soft landing
    let s = u.lerp(u * u * (3. - 2. * u), 0.7);
    let (behind, before) = (curve(&points, s - 0.02), curve(&points, s + 0.02));
    let heading = toward(behind, before);
    let start = turn(yaw, heading, ease(u, 0.02, 0.22));
    let mut bird = Bird::at(curve(&points, s), turn(start, to.yaw, ease(u, 0.80, 0.97)));
    let cruise = while_(u, 0.08, 0.25, 0.72, 0.92);
    // Into the curve, and tail first onto the perch
    let bend = turn(0., toward(before, curve(&points, s + 0.06)) - heading, 1.);
    bird.lean(
        0.34 * cruise - 0.22 * while_(u, 0.78, 0.90, 0.94, 1.),
        (-1.1 * bend).clamp(-0.4, 0.4) * cruise,
    );
    bird.head = Quat::from_rotation_x(-0.26 * cruise);
    let glide = while_(u, 0.38, 0.46, 0.62, 0.70);
    bird.wings = flap(t).lerp(0.66 + 0.02 * (t * 0.1).sin(), glide)
        * ease(u, 0., 0.05)
        * (1. - ease(u, 0.95, 1.));
    bird.place.translation.y += 0.035 * (t * BEAT).cos() * cruise * (1. - glide);
    bird
}

impl Journey {
    /// In the bedroom itself, not in the flat behind its door
    fn in_bedroom(&self) -> bool {
        !self.outside() && !self.in_home()
    }
    /// Ticks since the two came back to the bedroom
    fn visiting(&self) -> Option<u64> {
        self.owl.visit.map(|start| self.tick - start)
    }
    /// Ticks of the first flight, while the camera follows it
    pub fn owl_scene(&self) -> Option<u64> {
        self.owl.show.map(|start| self.tick - start)
    }
    /// Is the owl still on its sheet, and does nobody know yet that it can fly?
    fn new_owl(&self) -> bool {
        self.owl.state == State::Paper && !self.owl.known && !self.owl.called
    }
    /// How far the picture on the wall has closed its eyes
    pub fn paper_blink(&self, ahead: f32) -> f32 {
        let Some(age) = self.visiting().filter(|_| self.owl.state == State::Paper) else {
            return 0.;
        };
        let twice = |t: f32| while_(t, 0., 7., 13., 20.) + while_(t, 30., 37., 47., 56.);
        let age = age as f32 + ahead;
        if age < 600. {
            return twice(age - BLINK as f32);
        }
        // Now and then again, so that it can be discovered later as well
        let turn = (age / 700.).floor();
        twice(age - turn * 700. - 100. - 400. * noise(turn as u32 ^ 0x0e1))
    }
    /// The picture shimmers when it blinks for the first time and when it wakes.
    pub fn paper_glow(&self, ahead: f32) -> f32 {
        if let State::Waking(start) = self.owl.state {
            let t = (self.tick - start) as f32 + ahead;
            return while_(t, 0., 34., 190., 265.);
        }
        if !self.new_owl() {
            return 0.;
        }
        self.visiting().map_or(0., |age| {
            0.6 * ease(age as f32 + ahead, BLINK as f32 - 40., BLINK as f32 + 10.)
                * (0.8 + 0.2 * (self.tick as f32 * 0.03).sin())
        })
    }
    /// 1 while the camera shows the whole room, so that the blink can be seen.
    /// Leonie walks on as she likes.
    pub fn glance(&self) -> f32 {
        if !self.new_owl() || self.in_round() {
            return 0.;
        }
        self.visiting()
            .map_or(0., |age| while_(age as f32, 45., 125., 330., 420.))
    }
    pub(crate) fn glance_view(&self) -> (Vec3, Vec3) {
        (vec3(-2.55, 2.25, -3.6), vec3(0.35, 1.55, 7.1))
    }
    /// What Ina says about it
    pub(crate) fn owl_words(&self) -> Option<Line> {
        if self.goal == Goal::Hug || self.in_round() || !self.in_bedroom() {
            return None;
        }
        let within = |age: u64, start: u64, line: Line| {
            (start..start + line.lasts()).contains(&age).then_some(line)
        };
        if self.new_owl() {
            return within(self.visiting()?, WORDS, Line::OwlBlinked);
        }
        within(self.owl_scene()?, OFF + 5, Line::OwlLives)
    }
    /// The first time somebody tells them what to do.
    pub fn owl_waits(&self) -> bool {
        self.new_owl()
            && self.in_bedroom()
            && self.goal == Goal::Follow
            && !self.in_round()
            && !self.crawling()
            && !self.loaded()
            && matches!(
                self.interaction(),
                None | Some(Interaction::Hug | Interaction::Invite(_))
            )
            && self
                .visiting()
                .is_some_and(|age| age > WORDS + Line::OwlBlinked.lasts())
    }

    /// A heart wave reaches the whole room.
    pub(crate) fn call_owl(&mut self) {
        if self.owl.visit.is_none() || !self.in_bedroom() {
            return;
        }
        self.owl.stir = self.tick;
        match self.owl.state {
            State::Paper => self.owl.called = true,
            State::Sitting { perch, .. } => {
                self.owl.hoot = Some(self.tick);
                if let Some(next) = self.nicest(Some(perch)) {
                    self.fly_to(next, false);
                }
            }
            State::Waking(_) | State::Flying { .. } => {}
        }
    }
    /// How much the owl would dislike a perch. None is too close to Leonie.
    fn dislike(&self, perch: &Perch) -> Option<f32> {
        let way = self.player.feet - perch.at;
        let low = perch.at.y < 1.;
        let (at, bricks) = (perch.at.xz(), self.around());
        let taken = low
            && (self.bricks.blocks(at, 0.42)
                || bricks.cat.distance(at) < 0.85
                || self.heart.companion.xz().distance(at) < 0.55
                || bricks
                    .toys
                    .placed
                    .iter()
                    .flatten()
                    .any(|toy| toy.xz().distance(at) < 0.75));
        let roomy = !taken && (way.xz().length() > 0.95 || way.y < -1.75 || way.y > 0.75);
        let bed =
            self.player.feet.y > 1.2 && self.player.feet.x < -1.5 && self.player.feet.z < -1.6;
        // On the bed Leonie would hide what sits right behind her.
        let hidden = perch.bed && bed && way.x.abs() < 1.;
        roomy.then(|| {
            way.length()
                + if perch.bed == bed { 0. } else { 1.5 }
                + if hidden { 2.5 } else { 0. }
                + if low { 2. } else { 0. }
                + if self.shows(perch.at) { 0. } else { 6. }
        })
    }
    /// Does the camera show an owl at this place, wherever Leonie has turned it?
    fn shows(&self, at: Vec3) -> bool {
        let (focus, offset) = self.bedroom_view(self.player.feet);
        let (focus, offset) = self.orbit(self.player.feet, focus, offset);
        let eye = Transform::from_translation(focus + offset).looking_at(focus, Vec3::Y);
        let owl = at + Vec3::Y * 0.31;
        let seen = eye.rotation.inverse() * (owl - eye.translation);
        let high = -seen.z * FRAC_PI_8.tan();
        let seen = seen.xy() / high;
        // Not at the edge, and not behind the pictures of the games
        let inside =
            seen.x.abs() < 1.4 && seen.y.abs() < 0.86 && (seen.x.abs() > 0.5 || seen.y < 0.2);
        inside && !(1..40).any(|i| in_tent(eye.translation.lerp(owl, i as f32 / 40.)))
    }
    /// The best place near Leonie
    fn nicest(&self, except: Option<usize>) -> Option<usize> {
        (0..PERCHES.len())
            .filter(|i| Some(*i) != except)
            .filter_map(|i| Some((i, self.dislike(&PERCHES[i])?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    fn fly_to(&mut self, to: usize, round: bool) {
        let Some(now) = self.bird(0.) else { return };
        let from = now.place.translation;
        let yaw = now.place.rotation.to_euler(EulerRot::YXZ).0;
        self.owl.away = 0;
        self.owl.state = State::Flying {
            from,
            yaw,
            to,
            start: self.tick,
            ticks: takes(&way(from, PERCHES[to].at, round)),
            round,
        };
    }
    /// One tick in the life of the owl
    pub(crate) fn live_owl(&mut self) {
        let tick = self.tick;
        if !self.awake() || self.outside() {
            let known = self.owl.known;
            self.owl = Owl { known, ..default() };
            return;
        }
        if self.owl.visit.is_none() {
            if !self.in_bedroom() {
                return;
            }
            self.owl.visit = Some(tick);
        }
        match self.owl.state {
            State::Paper => {
                let ready = self.player.grounded
                    && self.riding().is_none()
                    && !self.crawling()
                    && !self.in_round()
                    && self.goal == Goal::Follow;
                if self.owl.called && ready {
                    self.owl.called = false;
                    self.owl.state = State::Waking(tick);
                    if !self.owl.known && self.in_bedroom() {
                        self.owl.show = Some(tick);
                        self.magic.press = None;
                        self.heart.glide = false;
                        self.halt();
                    }
                    self.owl.known = true;
                }
            }
            State::Waking(start) => {
                if tick == start + HOOT {
                    self.owl.hoot = Some(tick);
                }
                if tick >= start + OFF {
                    let to = self.nicest(None).unwrap_or_default();
                    self.fly_to(to, true);
                }
            }
            State::Flying {
                to, start, ticks, ..
            } => {
                if tick >= start + ticks {
                    self.owl.state = State::Sitting {
                        perch: to,
                        since: tick,
                    };
                    self.owl.stir = tick;
                    self.owl.beside = false;
                }
            }
            State::Sitting { perch, since } => {
                if self.owl.show.is_some() {
                    if tick == since + 12 {
                        self.owl.hoot = Some(tick);
                    }
                    if tick >= since + REST {
                        self.owl.show = None;
                    }
                }
                if self.in_bedroom() {
                    self.sit(perch);
                }
            }
        }
        let asleep = matches!(self.owl.state, State::Sitting { .. })
            && tick > self.owl.stir + DROWSY
            && self.owl.show.is_none();
        let step = if asleep { 0.008 } else { -0.03 };
        self.owl.sleep = (self.owl.sleep + step).clamp(0., 1.);
    }
    /// On its perch the owl keeps an eye on Leonie.
    fn sit(&mut self, perch: usize) {
        let here = self.dislike(&PERCHES[perch]);
        let near = self.nearby(PERCHES[perch].at, 2.1);
        if near && !self.owl.beside && self.tick > self.owl.stir + 700 {
            self.owl.hoot = Some(self.tick);
        }
        self.owl.beside = near;
        if near && self.player.speed > 0.1 {
            self.owl.stir = self.tick;
        }
        let Some(best) = self.nicest(None).filter(|i| *i != perch) else {
            self.owl.away = 0;
            return;
        };
        let better = self.dislike(&PERCHES[best]).unwrap_or(f32::MAX);
        match here {
            // It makes room at once.
            None => self.fly_to(best, false),
            Some(here) if here > better + 1.8 && self.owl.sleep < 0.1 => {
                self.owl.away += 1;
                if self.owl.away > 260 {
                    self.fly_to(best, false);
                }
            }
            Some(_) => self.owl.away = 0,
        }
    }
    /// Leonie stands still and follows the first flight with her eyes.
    pub(crate) fn watch_owl(&mut self) {
        self.halt();
        if let Some(bird) = self.bird(0.) {
            let look = toward(self.player.feet, bird.place.translation);
            self.player.yaw = turn(self.player.yaw, look, 0.07);
        }
    }

    /// What the owl lets hear in this tick, and where
    pub fn owl_noise(&self) -> Option<(Heard, Vec3)> {
        if !self.in_bedroom() {
            return None;
        }
        let heard = match self.owl.state {
            State::Waking(start) if self.tick == start + STIRS => Heard::Paper,
            _ if self.owl.hoot == Some(self.tick) => Heard::Hoot,
            State::Waking(start) if self.tick > start + 205 => {
                strokes((self.tick - start) as f32).then_some(Heard::Wing)?
            }
            State::Flying { start, ticks, .. } => {
                let t = (self.tick - start) as f32;
                let u = t / ticks as f32;
                let gliding = (0.42..0.66).contains(&u) || !(0.03..0.95).contains(&u);
                (!gliding && strokes(t)).then_some(Heard::Wing)?
            }
            State::Sitting { since, .. } if self.tick == since + 2 => Heard::Feet,
            _ => return None,
        };
        let at = self.bird(0.).map_or(PAPER, |b| b.place.translation);
        Some((heard, at))
    }

    /// Where the owl is, unless it is only a picture
    pub fn bird(&self, ahead: f32) -> Option<Bird> {
        let now = self.tick as f32 + ahead;
        let mut bird = match self.owl.state {
            State::Paper => return None,
            State::Waking(start) => {
                let t = now - start as f32;
                if t < STIRS as f32 {
                    return None;
                }
                waking(t)
            }
            State::Flying {
                from,
                yaw,
                to,
                start,
                ticks,
                round,
            } => aloft(
                from,
                yaw,
                PERCHES[to],
                round,
                now - start as f32,
                ticks as f32,
            ),
            State::Sitting { perch, since } => self.sitting(perch, now, now - since as f32),
        };
        if let Some(hoot) = self.owl.hoot {
            // Hu-huu! The chest swells twice.
            let t = now - hoot as f32;
            let puff = while_(t, 0., 8., 14., 24.) + 1.4 * while_(t, 26., 38., 62., 84.);
            bird.stretch(1. + 0.045 * puff);
            bird.head *= Quat::from_rotation_x(-0.12 * puff);
        }
        Some(bird)
    }
    fn sitting(&self, perch: usize, now: f32, age: f32) -> Bird {
        let spot = PERCHES[perch];
        let mut bird = Bird::at(spot.at, spot.yaw);
        let sleep = ease(self.owl.sleep, 0., 1.);
        let awake = 1. - sleep;
        bird.stretch(
            1. - 0.13 * while_(age, 0., 7., 9., 26.) + 0.05 * while_(age, 16., 28., 30., 46.)
                - 0.05 * sleep,
        );

        // It turns its head to Leonie, further than anybody else could.
        let look = turn(0., toward(spot.at, self.player.feet) - spot.yaw, 1.).clamp(-1.9, 1.9);
        let down = (spot.at.y + 0.45 - self.player.feet.y - 1.)
            .atan2(self.player.feet.xz().distance(spot.at.xz()))
            .clamp(-0.35, 0.45);
        let follow = awake * ease(age, 20., 70.);

        // Every few seconds it thinks of something else.
        let turn_ = (now / 340.).floor();
        let t = now - turn_ * 340.;
        let idea = (noise(turn_ as u32 ^ 0x5ee) * 5.) as u32;
        let calm = awake * ease(age, 60., 90.);
        let (mut tilt, mut glance) = (0., 0.);
        match idea {
            0 | 1 => {
                let side = if idea == 0 { 1. } else { -1. };
                tilt = side * 0.46 * while_(t, 60., 82., 190., 215.) * calm;
            }
            2 => {
                // Something moved over there.
                glance = while_(t, 60., 74., 130., 146.) * calm;
                tilt = -0.18 * glance;
            }
            3 => {
                let u = while_(t, 60., 72., 128., 146.) * calm;
                bird.wings = u * (0.36 + 0.09 * (t * 0.42).sin());
                bird.lean(0., 0.10 * u * (t * 0.13).sin());
            }
            _ => {
                let u = while_(t, 60., 68., 98., 112.) * calm;
                bird.wings = u * flap(t);
                bird.place.translation.y += 0.07 * u;
            }
        }
        let side = if self.player.feet.x > spot.at.x {
            -1.
        } else {
            1.
        };
        bird.head = Quat::from_rotation_y(look * follow * (1. - glance) + 1.1 * side * glance)
            * Quat::from_rotation_x(down * follow * (1. - glance) + 0.24 * sleep)
            * Quat::from_rotation_z(tilt + 0.10 * sleep);
        bird.shut = sleep;
        bird.wings += 0.012 * (1. + (now * 0.02 % TAU).sin()) * awake;
        bird
    }

    /// The first flight: close to the paper, then with the owl through the room
    pub(crate) fn owl_camera(&self, t: f32, pos: Vec3) -> (Vec3, Vec3) {
        let close = (
            PAPER + vec3(0.16 + 0.10 * ease(t, 60., 200.), 0.02, 0.),
            vec3(0.62, 0.08, 2.75 - 0.35 * ease(t, 40., 190.)),
        );
        let owl = self.bird(0.).map_or(PAPER, |b| b.place.translation);
        let end = ease(t, OFF as f32 + 150., OFF as f32 + 330.);
        let middle = owl.lerp(pos + Vec3::Y * 0.8, 0.34 + 0.16 * end);
        let u = ease(t, OFF as f32 - 60., OFF as f32 + 60.);
        (
            close.0.lerp(middle, u),
            close.1.lerp(vec3(0.3, 2.5 + 1.3 * end, 6.9), u),
        )
    }

    /// Sets up a moment for the gallery and the tests: Leonie at `feet`, so many
    /// ticks after her way back, and so many after the wave.
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage_owl(&mut self, feet: Vec3, before: u64, after: u64) {
        *self = Self::checkpoint(true);
        self.player.feet = feet;
        self.player.previous = feet;
        self.heart.companion = feet + vec3(0.88, 0.58, 0.08);
        self.goal = Goal::Follow;
        for t in 0..before + after {
            if t == before {
                self.wave(false);
            }
            self.pass_owl_tick();
        }
    }
    #[cfg(any(test, feature = "playtest"))]
    fn pass_owl_tick(&mut self) {
        self.tick += 1;
        self.player.previous = self.player.feet;
        if self.owl_scene().is_some() {
            self.watch_owl();
        }
        self.follow();
        self.live_owl();
    }
}

#[cfg(test)]
mod tests;
