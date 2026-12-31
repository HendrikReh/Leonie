//! How the free Lumies fly along. Each has its own temper and its own clock, and
//! none of them is tied to Leonie: Blubbi swims after her in wide bows and dawdles,
//! Knöpfchen darts ahead, waits, looks and whizzes back, Fips sits on Ina's head
//! and takes a turn around it now and then.
use super::Lumie;
use crate::{
    Journey,
    enchantment::clear,
    glide::noise,
    heart::ease,
    movement::Goal,
    portal::{ARCH, CENTER},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const DT: f32 = 0.01;
/// Further away than this they have lost Leonie and simply appear beside her.
const LOST: f32 = 9.;
/// Length of Fips's turn around Ina's head
const ROUND: u64 = 250;

/// Something small on a soft rubber band
#[derive(Clone, Copy, Default, Debug)]
struct Flier {
    at: Vec3,
    was: Vec3,
    speed: Vec3,
}
impl Flier {
    fn appear(&mut self, at: Vec3) {
        *self = Self {
            at,
            was: at,
            speed: Vec3::ZERO,
        };
    }
    /// `pull` is the haste. With a `calm` below 1 it swings past the goal a little.
    fn reach(&mut self, goal: Vec3, pull: f32, calm: f32) {
        self.was = self.at;
        self.speed += ((goal - self.at) * pull - self.speed * 2. * calm) * pull * DT;
        self.at += self.speed * DT;
    }
}

#[derive(Default)]
pub struct Flock {
    here: bool,
    blubbi: Flier,
    button: Flier,
    fips: Flier,
    /// Blubbi has found something to look at: where, and until when
    dawdle: Option<(Vec3, u64)>,
    strolls: u64,
    /// Where Knöpfchen hovers, and when he has seen enough
    spot: Vec3,
    leaves: u64,
    /// How many spots he has had, so that no two rounds are alike
    darts: u32,
    /// 1 while Fips shows the way to the arch, 0 on Ina's head
    lead: f32,
    round: Option<u64>,
    rests: u64,
    /// Fades the turn out when a hug or a trick begins.
    loose: f32,
    /// During a game he would give Ina away, so he flies beside Leonie: 1 there
    visit: f32,
    guest: Flier,
}

impl Flock {
    /// How fast and where to a Lumie flies, for its posture and the light behind it
    pub fn speed(&self, who: Lumie) -> Vec3 {
        match who {
            Lumie::Fips => self.fips.speed,
            Lumie::Blubbi => self.blubbi.speed,
            Lumie::Knoepfchen => self.button.speed,
        }
    }
}

impl Journey {
    fn blubbi_home(&self) -> Vec3 {
        if self.meeting().is_some() {
            // Out of the picture's middle they watch as well.
            return self.player.feet + vec3(1.75, 1.35, 0.15);
        }
        if self.listening().is_some() {
            return self.player.feet + vec3(-1.75, 1.30, -0.30);
        }
        let side = self.look.on_screen(vec2(-1.28, -0.34));
        self.player.feet + vec3(side.x, 1.26, side.y)
    }
    fn button_home(&self) -> Vec3 {
        if self.meeting().is_some() {
            return self.player.feet + vec3(1.15, 1.75, -0.35);
        }
        if self.listening().is_some() {
            // Nobody hovers in front of the sleeping face.
            return self.player.feet + vec3(-0.85, 1.95, -0.40);
        }
        let side = self.look.on_screen(vec2(1.22, -0.20));
        self.player.feet + vec3(side.x, 1.40, side.y)
    }
    fn fips_home(&self) -> Vec3 {
        let t = self.tick as f32 * DT;
        if self.goal == Goal::Hug {
            // He watches from the side and never covers Ina.
            return self.player.feet + vec3(1.42, 1.42 + 0.06 * (t * 2.6).sin(), -0.35);
        }
        // While she counts, the camera is close: he waits behind her shoulder.
        let away = if self.led().is_some() {
            vec2(-0.85, -0.95)
        } else {
            vec2(-0.58, -0.10)
        };
        let side = self.look.on_screen(away);
        self.player.feet + vec3(side.x, 1.66 + 0.07 * (t * 2.6).sin(), side.y)
    }
    /// Fips shows the way until they have been to the Heart Tree together.
    fn fips_leads(&self) -> f32 {
        if self.knows_tree()
            || self.goal == Goal::Hug
            || self.magic.acting(self.tick)
            || self.in_round()
        {
            0.
        } else {
            self.arch_open()
        }
    }

    /// One tick of the fixed clock for all three
    pub(crate) fn flutter(&mut self) {
        if !(self.awake() && self.outside()) {
            self.flock.here = false;
            return;
        }
        let (blubbi, button) = (self.blubbi_home(), self.button_home());
        let head = self.heart.companion + Vec3::Y * 0.5;
        if !std::mem::replace(&mut self.flock.here, true) {
            self.flock.blubbi.appear(blubbi);
            self.flock.button.appear(button);
            self.flock.fips.appear(head);
            self.flock.dawdle = None;
            self.flock.strolls = self.tick + 400;
            self.flock.rests = self.tick + 500;
            self.flock.leaves = 0;
            self.flock.lead = self.fips_leads();
        }
        self.swim(blubbi);
        self.dart(button);
        self.perch(head);
    }

    fn swim(&mut self, home: Vec3) {
        let t = self.tick as f32 * DT;
        let bow = self
            .look
            .on_screen(vec2(0.40 * (t * 0.83 + 1.3).sin(), 0.26 * (t * 0.61).cos()));
        let wave = 0.19 * (t * 1.31).sin() + 0.06 * (t * 2.9).sin();
        let mut goal = home + vec3(bow.x, wave, bow.y);
        let (feet, tick) = (self.player.feet, self.tick);
        let steady =
            self.travel_time().is_none() && self.meeting().is_none() && self.listening().is_none();
        let flock = &mut self.flock;
        let fish = &mut flock.blubbi;
        if fish.at.distance(home) > LOST {
            fish.appear(home);
        }
        let gap = fish.at.distance(feet + Vec3::Y);
        match flock.dawdle {
            Some((spot, until)) if steady && tick < until && gap < 3.1 => {
                // The nose dips to whatever is so interesting there.
                goal = spot + vec3(0.10 * (t * 1.7).sin(), 0.07 * (t * 3.3).sin() - 0.12, 0.);
            }
            Some(_) => {
                flock.dawdle = None;
                flock.strolls = tick + 550 + (noise(tick as u32) * 700.) as u64;
            }
            None if steady && tick > flock.strolls => {
                let long = 130 + (noise(tick as u32 ^ 77) * 110.) as u64;
                flock.dawdle = Some((fish.at, tick + long));
            }
            None => {}
        }
        // In no hurry, but he never gets lost.
        let haste = if steady { 2.3 } else { 5. };
        fish.reach(goal, haste + 1.6 * (gap - 1.7).max(0.), 1.);
    }

    fn dart(&mut self, home: Vec3) {
        let (feet, tick) = (self.player.feet, self.tick);
        if self.flock.button.at.distance(home) > LOST {
            self.flock.button.appear(home);
            self.flock.leaves = 0;
        }
        if self.travel_time().is_some() || self.meeting().is_some() || self.listening().is_some() {
            let t = tick as f32 * DT;
            let goal = home + vec3(0.21 * (t * 2.3).sin(), 0.24 * (t * 3.7 + 1.).sin(), 0.);
            self.flock.leaves = 0;
            self.flock.button.reach(goal, 7., 0.8);
            return;
        }
        let way = (feet - self.player.previous).xz() / DT;
        let runs = way.length() > 0.7 && way.length() < 20.;
        let from = self.flock.spot - feet;
        let passed = runs && from.xz().dot(way.normalize_or_zero()) < 0.6;
        if tick >= self.flock.leaves || passed || from.distance(Vec3::Y * 1.3) > 4.3 {
            self.flock.darts = self.flock.darts.wrapping_add(1);
            let n = self.flock.darts;
            let spot = (0..7).find_map(|k| {
                let h = |m: u32| noise(n * 53 + k * 11 + m);
                // Mostly on the right, Blubbi swims on the left.
                let side = if h(0) < 0.72 { 1. } else { -1. };
                let flat = if runs && !n.is_multiple_of(5) {
                    // Far enough to be there before her
                    let ahead = way.normalize();
                    way * 0.42
                        + ahead * (0.9 + 0.7 * h(1))
                        + ahead.perp() * side * (0.6 + 0.4 * h(2))
                } else {
                    self.look
                        .on_screen(vec2(side * (0.95 + 0.75 * h(1)), 0.35 - 1.05 * h(2)))
                };
                let spot = feet + vec3(flat.x, 0.98 + 0.82 * h(3), flat.y);
                let roomy = !self.passage.island() || spot.xz().distance(CENTER.xz()) < 6.4;
                let roomy = roomy && (!self.passage.glade() || crate::glade::roomy(spot));
                (roomy
                    && (self.at_tree() || self.passage.glade() || clear(feet.xz(), spot.xz()))
                    && spot.distance(self.flock.button.at) > 0.6
                    && spot.distance(self.flock.blubbi.at) > 0.75)
                    .then_some(spot)
            });
            self.flock.spot = spot.unwrap_or(home);
            let rest = if runs { 60. } else { 105. };
            self.flock.leaves = tick + (rest * (1. + 1.4 * noise(n * 53 + 9))) as u64;
        }
        let spot = self.flock.spot;
        self.flock
            .button
            .reach(spot, if runs { 10.5 } else { 8.5 }, 0.68);
    }

    fn perch(&mut self, head: Vec3) {
        let tick = self.tick;
        let goal = self.fips_leads();
        let away = ARCH + vec3(-0.67, 1.6, 0.54) - self.player.feet;
        let guide =
            self.player.feet + Vec3::Y * 1.53 + vec3(away.x, 0., away.z).clamp_length_max(3.2);
        let hug = self.goal == Goal::Hug && self.friends.held.is_none();
        let (playing, beside) = (self.in_round() || hug, self.fips_home());
        let calm = !playing
            && self.goal != Goal::Hug
            && self.performance().is_none()
            && self.playground.fun.is_none()
            && self.travel_time().is_none();
        let flock = &mut self.flock;
        flock.visit = (flock.visit + if playing { 0.016 } else { -0.016 }).clamp(0., 1.);
        if flock.visit <= 0. || flock.guest.at.distance(beside) > LOST {
            flock.guest.appear(if playing { beside } else { head });
        } else {
            flock.guest.reach(beside, 3.6, 0.8);
        }
        flock.lead += (goal - flock.lead).clamp(-0.012, 0.012);
        if flock.lead <= 0. || flock.fips.at.distance(guide) > LOST {
            flock
                .fips
                .appear(if flock.lead > 0. { guide } else { head });
        } else {
            flock.fips.reach(guide, 3.4, 0.9);
        }
        let free = calm && flock.lead <= 0.;
        flock.loose = (flock.loose + if free { 0.02 } else { -0.05 }).clamp(0., 1.);
        match flock.round {
            Some(start) if tick >= start + ROUND || flock.loose <= 0. => {
                flock.round = None;
                flock.rests = tick + 600 + (noise(tick as u32 ^ 5) * 800.) as u64;
            }
            None if free && tick > flock.rests => flock.round = Some(tick),
            _ => {}
        }
    }

    /// Where Blubbi and Knöpfchen are, `ahead` of the last tick
    pub fn lumie_position(&self, who: Lumie, ahead: f32) -> Vec3 {
        let (flier, home) = match who {
            Lumie::Blubbi => (&self.flock.blubbi, self.blubbi_home()),
            _ => (&self.flock.button, self.button_home()),
        };
        let at = if self.flock.here {
            flier.was.lerp(flier.at, ahead)
        } else {
            home
        };
        self.way_home(who, at, ahead)
    }
    /// From the others to its own place in the Heart Tree
    pub(crate) fn way_home(&self, who: Lumie, at: Vec3, ahead: f32) -> Vec3 {
        self.lodging(who, ahead).map_or(at, |home| {
            let u = home.share;
            at.lerp(home.at, u) + Vec3::Y * home.bow * u * (1. - u)
        })
    }
    /// Fips on his way between Ina's head and the arch
    pub(crate) fn fips_flight(&self, perch: Vec3, ahead: f32) -> Vec3 {
        let flock = &self.flock;
        let guide = flock.fips.was.lerp(flock.fips.at, ahead);
        let guest = flock.guest.was.lerp(flock.guest.at, ahead);
        let mut at = perch
            .lerp(guide, ease(flock.lead, 0., 1.))
            .lerp(guest, ease(flock.visit, 0., 1.));
        if let Some(u) = self.fips_round(ahead) {
            // Off the head to the side, behind it and back again
            let a = TAU * ease(u, 0., 1.);
            let flat = self
                .look
                .on_screen(vec2(0.66 * a.sin(), -0.34 * (1. - a.cos())));
            let high = 0.42 * (u * TAU * 0.5).sin() + 0.06 * (3. * a).sin();
            at += vec3(flat.x, high, flat.y) * ease(flock.loose, 0., 1.);
        }
        at
    }
    /// How much of a turn around Ina's head Fips has flown
    pub(crate) fn fips_round(&self, ahead: f32) -> Option<f32> {
        let age = (self.tick - self.flock.round?) as f32 + ahead;
        Some((age / ROUND as f32).min(1.))
    }
    /// Which way a Lumie turns its face, 0 to the viewer
    pub(crate) fn lumie_gaze(&self, who: Lumie, ahead: f32) -> f32 {
        match who {
            Lumie::Blubbi => (self.flock.blubbi.speed.x * 0.55).clamp(-1.05, 1.05),
            Lumie::Knoepfchen => {
                let v = self.flock.button.speed;
                if v.length() > 1.4 {
                    return (v.x * 0.4).clamp(-1.1, 1.1);
                }
                // While he waits he looks at Leonie, then to where she could go.
                let to = self.player.feet - self.flock.button.at;
                let left = self.flock.leaves.saturating_sub(self.tick) as f32;
                let at = to.x.atan2(to.z.max(0.35)).clamp(-1.1, 1.1);
                at * ease(left, 25., 55.) - 0.6 * at * (1. - ease(left, 25., 55.))
            }
            Lumie::Fips => {
                if let Some(u) = self.fips_round(ahead) {
                    return 1.2 * (TAU * u).cos() * (TAU * 0.5 * u).sin();
                }
                // He turns his head, rests there and turns it again.
                let t = (self.tick as f32 + ahead) / 165.;
                let look = |n: u32| {
                    let h = noise(n * 31 + 3);
                    if h < 0.35 { 0. } else { (h - 0.67) * 3. }
                };
                let n = t as u32;
                look(n) + (look(n + 1) - look(n)) * ease(t.fract(), 0.80, 1.)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::{POND, at};

    fn free() -> Journey {
        let mut j = Journey::checkpoint(true);
        j.lumies.saved = 7;
        j.player.feet = at(3.2, 0.01, 4.2);
        j.player.previous = j.player.feet;
        j.follow();
        j
    }
    fn walk(j: &mut Journey, v: Vec2) {
        j.player.previous = j.player.feet;
        j.player.feet += vec3(v.x, 0., v.y) * DT;
        j.tick += 1;
        j.follow();
        j.flutter();
    }
    /// How alike two movements are, from -1 to 1
    fn alike(a: &[f32], b: &[f32]) -> f32 {
        let mean = |x: &[f32]| x.iter().sum::<f32>() / x.len() as f32;
        let (ma, mb) = (mean(a), mean(b));
        let sum = |f: &dyn Fn(f32, f32) -> f32| -> f32 {
            a.iter().zip(b).map(|(x, y)| f(x - ma, y - mb)).sum()
        };
        sum(&|x, y| x * y) / (sum(&|x, _| x * x) * sum(&|_, y| y * y)).sqrt()
    }

    #[test]
    fn beside_a_resting_leonie_nobody_keeps_time_with_anybody() {
        let mut j = free();
        let mut paths: [Vec<Vec3>; 3] = default();
        for _ in 0..6000 {
            walk(&mut j, Vec2::ZERO);
            for (who, path) in super::super::TRIO.into_iter().zip(&mut paths) {
                path.push(match who {
                    Lumie::Fips => j.fips_flight(Vec3::ZERO, 0.),
                    who => j.lumie_position(who, 0.) - j.player.feet,
                });
            }
        }
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            for axis in 0..3 {
                let [a, b] = [a, b].map(|n| paths[n].iter().map(|p| p[axis]).collect::<Vec<_>>());
                let r = alike(&a, &b);
                assert!(r.abs() < 0.45, "axis {axis}: {r}");
            }
        }
        // They really move, and stay in the picture.
        for path in &paths[1..] {
            let (lo, hi) = path.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
                (lo.min(*p), hi.max(*p))
            });
            assert!((hi - lo).length() > 0.7, "{lo} {hi}");
            assert!(path.iter().all(|p| p.xz().length() < 3. && p.y > 0.6));
        }
    }

    #[test]
    fn they_keep_up_with_a_running_leonie_without_sticking_to_her() {
        let mut j = free();
        let (mut ahead, mut far) = (0, [0_f32; 2]);
        let mut gaps = vec![];
        for n in 0..4000 {
            let v = Vec2::from_angle((n / 250) as f32 * 1.9) * 5.;
            walk(&mut j, v);
            let gap =
                [Lumie::Blubbi, Lumie::Knoepfchen].map(|w| j.lumie_position(w, 1.) - j.player.feet);
            for (far, gap) in far.iter_mut().zip(gap) {
                *far = far.max(gap.xz().length());
            }
            ahead += usize::from(gap[1].xz().dot(v.normalize()) > 0.6);
            gaps.push(gap[0].xz().length());
        }
        assert!(far.iter().all(|d| *d < 4.2), "{far:?}");
        // Knöpfchen flies ahead for most of the way, Blubbi falls back and catches up.
        assert!(ahead > 1600, "{ahead}");
        let spread =
            gaps.iter().fold(0_f32, |a, g| a.max(*g)) - gaps.iter().fold(9_f32, |a, g| a.min(*g));
        assert!(spread > 1.2, "{spread}");
    }

    #[test]
    fn a_jump_to_another_place_takes_them_along_at_once() {
        let mut j = free();
        walk(&mut j, Vec2::ZERO);
        j.player.feet = POND + vec3(18., 0., 1.);
        walk(&mut j, Vec2::ZERO);
        for who in [Lumie::Blubbi, Lumie::Knoepfchen] {
            let d = j.lumie_position(who, 0.).distance(j.player.feet);
            assert!(d < 2.4, "{who:?} {d}");
        }
        // Inside nobody flies, and outside they are back beside her.
        j.player.feet = Vec3::ZERO;
        walk(&mut j, Vec2::ZERO);
        assert!(!j.flock.here);
        j.player.feet = at(1., 0.01, 4.);
        walk(&mut j, Vec2::ZERO);
        assert!(j.lumie_position(Lumie::Blubbi, 0.).distance(j.player.feet) < 2.4);
    }

    #[test]
    fn fips_shows_the_way_only_until_they_have_been_there() {
        let mut j = free();
        for _ in 0..400 {
            walk(&mut j, Vec2::ZERO);
        }
        let head = j.heart.companion;
        assert!(j.fips_flight(head, 0.).distance(head) > 1.);
        j.passage.returned = true;
        let mut rounds = 0;
        for n in 0..5000 {
            let flew = j.flock.round.is_some();
            walk(&mut j, Vec2::ZERO);
            rounds += u32::from(!flew && j.flock.round.is_some());
            if n > 120 {
                let off = j.fips_flight(Vec3::ZERO, 0.).length();
                assert!(off < 1.1, "{off}");
                assert!(j.flock.round.is_some() || off < 1e-4, "{off}");
            }
        }
        assert!((2..=6).contains(&rounds), "{rounds}");
        // For a hug he makes room without a jerk and never covers Ina.
        while j.flock.round.is_none_or(|start| j.tick < start + 110) {
            walk(&mut j, Vec2::ZERO);
        }
        j.goal = Goal::Hug;
        let head = j.heart.companion + Vec3::Y * 0.5;
        let mut last = j.fips_flight(head, 0.);
        for _ in 0..90 {
            j.tick += 1;
            j.flutter();
            let now = j.fips_flight(head, 0.);
            assert!(now.distance(last) < 0.11, "{now} {last}");
            last = now;
        }
        assert!(last.distance(j.fips_home()) < 0.3);
        let pair = j.player.feet + vec3(0.43, 0.8, 0.);
        assert!(last.distance(pair) > 1., "{last}");
    }
}
