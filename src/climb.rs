//! The way up the Heart Tree: large blossoms once around the trunk, a resting
//! place halfway and a nest above the crown. The blossoms can be jumped through
//! from below, so nobody bumps a head. Everything runs on the fixed clock.
use crate::{
    Journey,
    heart::ease,
    movement::Goal,
    portal::{TREE, island_floor},
};
use bevy::prelude::*;
use std::f32::consts::PI;

/// The blossoms stand on an ellipse around the trunk, because the crown is wide
/// and flat.
const HALF: Vec2 = vec2(4.9, 3.3);
pub struct Step {
    /// Degrees around the tree, 0 in front and 90 on the right
    turn: f32,
    height: f32,
    pub size: f32,
    /// Share of the ellipse
    out: f32,
}
const fn step(turn: f32, height: f32, size: f32, out: f32) -> Step {
    Step {
        turn,
        height,
        size,
        out,
    }
}
pub const STEPS: [Step; 10] = [
    step(30., 0.50, 0.95, 1.),
    step(73., 1.00, 0.95, 1.),
    step(123., 1.50, 0.95, 1.),
    step(162., 2.00, 1.00, 1.),
    // Far enough apart to try the hat
    step(232., 2.30, 1.05, 1.),
    step(277., 2.90, 1.25, 1.06),
    step(321.5, 3.70, 0.95, 1.),
    step(355., 4.60, 0.95, 1.),
    // Only two jumps in a row reach this one.
    step(382.5, 6.45, 1.00, 1.),
    step(360., 6.70, 1.45, 0.15),
];
/// Where Fips lives, see homes.rs
pub const REST: usize = 5;
pub const TOP: usize = STEPS.len() - 1;
const GAPS: usize = STEPS.len() - 1;
/// All blossoms: first the steps, then the ones that may grow between two of them
pub const COUNT: usize = STEPS.len() + GAPS;
/// After so many falls Ina shows the next blossom, or another one grows.
const SHOW: u8 = 3;
const GROW: u8 = 5;
/// Feet this far below an edge still get onto the blossom.
const LIP: f32 = 0.25;
/// Height of a jump from a blossom
pub const SPRING: f32 = 1.3;

#[derive(Clone, Copy, Debug)]
pub struct Perch {
    pub at: Vec3,
    pub size: f32,
}

fn on_ring(turn: f32, height: f32, out: f32) -> Vec3 {
    let (sin, cos) = turn.to_radians().sin_cos();
    TREE + vec3(HALF.x * sin * out, height, HALF.y * cos * out)
}
/// Degrees around the tree and the share of the ellipse
fn around(p: Vec3) -> (f32, f32) {
    let q = (p - TREE).xz() / HALF;
    (q.x.atan2(q.y).to_degrees(), q.length())
}
/// Place and size of a blossom, whether it has grown or not
pub fn perch(i: usize) -> Perch {
    if let Some(s) = STEPS.get(i) {
        return Perch {
            at: on_ring(s.turn, s.height, s.out),
            size: s.size,
        };
    }
    let g = i - STEPS.len();
    let (a, b) = (&STEPS[g], &STEPS[g + 1]);
    // The last one leads from the edge into the nest.
    let at = if g + 1 == TOP {
        perch(g).at.lerp(perch(TOP).at, 0.5)
    } else {
        on_ring(
            (a.turn + b.turn) * 0.5,
            (a.height + b.height) * 0.5,
            (a.out + b.out) * 0.5,
        )
    };
    Perch { at, size: 0.8 }
}
/// The step a blossom belongs to, for the ones in between the step below
fn level(i: usize) -> usize {
    if i < STEPS.len() { i } else { i - STEPS.len() }
}

/// The wind carries her back to the resting place.
#[derive(Clone, Copy)]
struct Lift {
    start: u64,
    from: Vec3,
    long: f32,
}

#[derive(Default)]
pub struct Climb {
    /// The blossom under her feet, and the last one she stood on
    pub on: Option<usize>,
    last: Option<usize>,
    /// How many steps she has reached since she came to the island
    pub best: usize,
    falls: u8,
    grown: [Option<u64>; GAPS],
    /// When and where she landed, for the dip of the blossom
    pub touched: Option<(u64, usize)>,
    lift: Option<Lift>,
    /// She has missed a blossom and floats down softly.
    pub soft: bool,
    /// She has left the nest and hops down, the wind does not hold her up.
    leaving: bool,
}

impl Climb {
    pub fn on_the_way(&self) -> bool {
        self.last.is_some()
    }
    pub fn lifted(&self) -> bool {
        self.lift.is_some()
    }
    /// The step she stands on, 0 is the first one above the grass.
    pub fn step(&self) -> Option<usize> {
        self.on.map(level)
    }
    /// How many blossoms have grown in the gaps to help her
    pub fn helpers(&self) -> usize {
        self.grown.iter().flatten().count()
    }
    /// The blossom to reach next
    pub fn next(&self) -> Option<usize> {
        let next = self.last.map_or(0, |i| level(i) + 1);
        (next <= TOP).then_some(next)
    }
    /// Ina flies ahead until a new blossom has been reached.
    pub fn shown(&self) -> Option<usize> {
        self.next().filter(|_| self.falls >= SHOW)
    }
    fn fell(&mut self, from: usize, tick: u64) {
        self.falls = self.falls.saturating_add(1);
        let gap = level(from);
        if self.falls >= GROW && gap < GAPS {
            self.grown[gap].get_or_insert(tick);
        }
    }
}

/// One step of the feet over grass and blossoms
pub fn settle(perches: &[Perch], from: Vec3, next: Vec3, rise: f32) -> (Vec3, bool) {
    let mut next = island_floor(next);
    if rise > 0. {
        return (next, false);
    }
    for p in perches {
        let away = next.xz().distance(p.at.xz());
        let top = p.at.y + 0.01;
        if away <= p.size + 0.12 && from.y >= top - 0.005 && next.y <= top {
            return (next.with_y(top), true);
        }
        if away <= p.size && from.y >= top - LIP && next.y < top {
            next.y = (from.y + 0.05).min(top);
            return (next, next.y == top);
        }
    }
    if next.y <= 0.01 {
        next.y = 0.01;
        return (next, true);
    }
    (next, false)
}

impl Journey {
    /// The grey branches rise when the tree blooms for the first time.
    pub fn boughs(&self) -> f32 {
        if !self.passage.bloomed {
            return 0.;
        }
        self.passage
            .first_bloom
            .map_or(1., |start| ease((self.tick - start) as f32, 130., 240.))
    }
    /// How far a blossom has opened. Luna shows them the way up, see luna.rs.
    pub fn opened(&self, i: usize) -> f32 {
        let called = self.luna.called;
        if !self.passage.bloomed || !self.passage.luna && called.is_none() {
            return 0.;
        }
        let (start, wait) = if i < STEPS.len() {
            (called, 22. * i as f32)
        } else {
            match self.climb.grown[i - STEPS.len()] {
                None => return 0.,
                start => (start, 0.),
            }
        };
        start.map_or(1., |start| {
            ease((self.tick - start) as f32, wait, wait + 60.)
        })
    }
    pub fn perches(&self) -> Vec<Perch> {
        (0..COUNT)
            .filter(|&i| self.opened(i) > 0.6)
            .map(perch)
            .collect()
    }
    fn perch_below(&self, p: Vec3, slack: f32) -> Option<usize> {
        let height = |i: &usize| perch(*i).at.y;
        (0..COUNT)
            .filter(|&i| {
                let s = perch(i);
                s.at.y <= p.y + 0.02
                    && s.at.xz().distance(p.xz()) <= s.size + slack
                    && self.opened(i) > 0.6
            })
            .max_by(|a, b| height(a).total_cmp(&height(b)))
    }
    /// Height of the grass or the blossom below a point of the island
    pub fn island_height(&self, p: Vec3) -> f32 {
        self.perch_below(p, 0.12).map_or(0., |i| perch(i).at.y)
    }
    /// A blossom gives way for a moment after a landing.
    pub fn dip(&self, i: usize) -> f32 {
        let Some((start, _)) = self.climb.touched.filter(|t| t.1 == i) else {
            return 0.;
        };
        let age = (self.tick - start) as f32 * 0.01;
        -0.11 * (age * 15.).sin() * (1. - age * 1.7).max(0.).powi(2)
    }

    /// The hat is a little clever: in the air it steers towards the blossom
    /// ahead and slows down where she can land.
    fn homing(&self, dir: Vec2, perches: &[Perch]) -> Vec2 {
        let push = dir.length();
        if self.grounded || self.magic.slamming || push < 0.3 {
            return dir;
        }
        let ahead = dir / push;
        let mut dir = dir;
        let falling = self.vertical_speed() < 0.;
        let nearest = perches
            .iter()
            .filter_map(|p| {
                let way = (p.at - self.feet).xz();
                let side = way - ahead * way.dot(ahead);
                let below = self.feet.y - p.at.y;
                let ok = way.dot(ahead) > 0.
                    && way.length() < 5.6
                    && side.length() < 1.5
                    && (-2.4..3.2).contains(&below);
                ok.then_some((way.length(), side))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, side)) = nearest {
            dir += (side * 0.35).clamp_length_max(0.3) * push;
        }
        // A full stick would carry her across the blossom she is heading for.
        let over = |p: &Perch, lowest: f32| {
            (p.at - self.feet).xz().length() < p.size * 0.95
                && (lowest..1.6).contains(&(self.feet.y - p.at.y))
        };
        let goal = self.climb.next().map(perch);
        if goal.is_some_and(|p| over(&p, if falling { -LIP } else { -1.2 })) {
            dir *= 0.3;
        } else if falling && perches.iter().any(|p| over(p, 0.)) {
            dir *= 0.5;
        }
        dir.clamp_length_max(1.)
    }

    /// Leonie on the island. There is nothing to bump into except the trunk.
    pub(crate) fn walk_island(
        &mut self,
        dir: Vec2,
        jump: Option<u64>,
        aids: crate::settings::Aids,
        dt: f32,
    ) {
        let perches = self.perches();
        let dir = self.homing(dir, &perches);
        self.heart.glide |= self.climb.soft;
        let flown = self.airborne();
        let luna = self.passage.luna;
        let (places, gate) = (self.places() > 0.5, self.passage.gate);
        let mut stood = None;
        self.advance(dir, jump, aids, dt, |feet, v| {
            let mut next = feet + v * dt;
            if luna {
                next = crate::luna::around(next);
            }
            if places {
                next = crate::homes::around(next);
            }
            if gate {
                next = crate::gate::around(next);
            }
            let (next, land) = settle(&perches, feet, next, v.y);
            stood = land.then_some(next);
            (next, land)
        });
        self.tread(stood, flown);
    }
    /// Her feet touch a blossom, also when she jumps off again at once.
    pub(crate) fn on_blossom(&self) -> bool {
        self.passage.island
            && self
                .perch_below(self.feet, 0.12)
                .is_some_and(|i| (self.feet.y - perch(i).at.y).abs() < 0.03)
    }

    fn tread(&mut self, stood: Option<Vec3>, flown: bool) {
        let on = stood.and_then(|p| self.perch_below(p, 0.12));
        let grounded = self.grounded;
        let tick = self.tick;
        let c = &mut self.climb;
        if let Some(i) = on {
            if flown || c.on.is_none() && c.last != Some(i) {
                c.touched = Some((tick, i));
            }
            let before = c.last.map_or(0, level);
            if before != level(i) {
                c.leaving = level(i) < before && (before == TOP || c.leaving);
            }
            // Slipping down to a lower blossom is a fall as well.
            if level(i) < before
                && flown
                && !c.leaving
                && let Some(last) = c.last
            {
                c.fell(last, tick);
            }
            (c.on, c.last, c.soft) = (on.filter(|_| grounded), on, false);
            if i < STEPS.len() && i >= c.best {
                c.best = i + 1;
                c.falls = 0;
            }
            return;
        }
        c.on = None;
        let Some(last) = c.last else {
            return;
        };
        if stood.is_some() {
            // From the nest she comes down whenever she likes.
            if level(last) < TOP && !c.leaving {
                c.fell(last, tick);
            }
            (c.last, c.soft, c.leaving) = (None, false, false);
            return;
        }
        if level(last) == TOP || self.feet.y > perch(last).at.y - 1.2 {
            return;
        }
        // Everything ahead of the resting place leads back there. To leave it
        // she jumps off on any other side.
        let (turn, out) = around(self.feet);
        let ahead = (turn - STEPS[REST].turn).rem_euclid(360.);
        let onward = out < 1.25 && (8. ..120.).contains(&ahead);
        if !c.leaving && (level(last) > REST || level(last) == REST && onward) {
            // A blossom of the upper half may still catch her.
            let caught = self
                .perch_below(self.feet, 0.)
                .is_some_and(|i| level(i) >= REST);
            if !caught {
                self.climb.fell(last, tick);
                let long = 70. + 24. * self.feet.distance(perch(REST).at);
                self.climb.lift = Some(Lift {
                    start: tick,
                    from: self.feet,
                    long,
                });
                self.halt();
            }
        } else {
            c.soft = true;
        }
    }

    /// The warm wind carries her, there is nothing to press.
    pub fn carried(&self) -> bool {
        self.climb.lifted() || self.rising()
    }
    /// A tick in the warm wind back to the resting place
    pub(crate) fn drift_back(&mut self) {
        let Some(lift) = self.climb.lift else {
            return;
        };
        let u = ((self.tick - lift.start) as f32 / lift.long).min(1.);
        let home = perch(REST).at + Vec3::Y * 0.01;
        // Around the crown, never through it
        let ((a, near), (b, far)) = (around(lift.from), around(home));
        let turn = b + ((a - b + 180.).rem_euclid(360.) - 180.) * (1. - ease(u, 0., 1.));
        let out = near + (far - near) * ease(u, 0., 1.);
        let height = lift.from.y + (home.y - lift.from.y) * ease(u, 0., 0.8);
        self.feet = on_ring(turn, height + 0.75 * (PI * u).sin(), out);
        self.heart.glide = true;
        self.grounded = false;
        if u >= 1. {
            self.climb.lift = None;
            self.arrive(REST);
        }
    }
    /// A wind has set her down on a blossom.
    pub(crate) fn arrive(&mut self, i: usize) {
        self.heart.glide = false;
        self.grounded = true;
        let c = &mut self.climb;
        (c.on, c.last) = (Some(i), Some(i));
        // Being carried back does not make her forget how often she fell.
        if i >= c.best {
            c.best = i + 1;
            c.falls = 0;
        }
        c.touched = Some((self.tick, i));
        (c.soft, c.leaving) = (false, false);
    }

    /// Ina's place in front of the blossom she shows
    pub(crate) fn beckon(&self) -> Option<Vec3> {
        let next = self.climb.shown().filter(|_| self.goal != Goal::Hug)?;
        let t = self.tick as f32 * 0.01;
        Some(perch(next).at + vec3(0., 0.72 + 0.16 * (t * 3.4).sin().abs(), 0.))
    }

    /// Where the camera stands around the tree, and how close. On the blossoms
    /// it looks at the trunk from outside, so the way up always leads to the
    /// right. On the grass in front it stays where it was.
    pub(crate) fn island_view(&self) -> (f32, f32) {
        if !self.passage.island {
            return (0., 0.);
        }
        let (turn, out) = around(self.feet);
        let (sin, cos) = turn.to_radians().sin_cos();
        let outward = (sin / HALF.x).atan2(cos / HALF.y);
        match self.climb.last {
            Some(i) if level(i) == TOP => (outward * ease(out, 0.7, 1.1), 1.),
            Some(_) => (outward * ease(out, 0.25, 0.75), 1.),
            None => {
                let behind = ease(turn.abs(), 75., 125.);
                (outward * behind, behind)
            }
        }
    }
    /// Focus and distance of the camera beside a blossom, before it is turned
    pub fn climb_camera(&self, pos: Vec3) -> (Vec3, Vec3) {
        let ahead = self
            .climb
            .next()
            .filter(|_| self.climb.on_the_way())
            .map_or(Vec3::ZERO, |i| {
                ((perch(i).at - pos) * 0.32).clamp_length_max(1.25)
            });
        let trunk = (TREE - pos).with_y(0.) * 0.16;
        (pos + Vec3::Y * 0.95 + ahead + trunk, vec3(0., 2.75, 9.1))
    }
}

#[cfg(test)]
mod tests;
