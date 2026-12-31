//! Optional, repeatable garden discoveries. Only the seven hearts persist.
//! Positions, cooldowns and little performances all use the fixed game clock.
use crate::{Journey, garden::*, heart::ease, movement::Goal, voice::Line};
use bevy::prelude::*;

pub const FLOWER: Vec3 = at(0.94, 0., -1.6);
pub const DOOR: Vec3 = at(-7.3, 0., -3.48);
pub const BUNNIES: Vec3 = at(6.6, 0., -2.61);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wonder {
    Flowers = 0,
    Spring = 1,
    Bubbles = 2,
    Door = 3,
    Hats = 4,
    Roots = 5,
    Picnic = 6,
}
use crate::lumies::Lumie;
use Wonder::*;
pub const ALL: [Wonder; 7] = [Flowers, Spring, Bubbles, Door, Hats, Roots, Picnic];
impl Wonder {
    pub fn point(self) -> Vec3 {
        match self {
            Flowers => FLOWER,
            Spring => CAPS[0],
            Bubbles => POND,
            Door => DOOR,
            Hats => BUNNIES,
            Roots => CARROT,
            Picnic => PICNIC,
        }
    }
    fn bit(self) -> u8 {
        1 << self as usize
    }
}

#[derive(Default)]
pub struct Magic {
    pub hearts: u8,
    starts: [Option<u64>; 7],
    latest: Option<Wonder>,
    pub spring: Option<usize>,
    pub sprung_from: usize,
    pub slamming: bool,
    pub impact: Option<(u64, Vec3)>,
    pub press: Option<u64>,
    pub cuddle: bool,
    origin: Vec3,
    finished: Option<u64>,
}

impl Magic {
    pub fn recent(&self, tick: u64) -> Option<(Wonder, u64)> {
        let w = self.latest?;
        let age = self.age(w, tick)?;
        (age < 160).then_some((w, age))
    }
    pub fn knows(&self, w: Wonder) -> bool {
        self.hearts & w.bit() != 0
    }
    pub fn age(&self, w: Wonder, tick: u64) -> Option<u64> {
        self.starts[w as usize].map(|start| tick - start)
    }
    pub fn acting(&self, tick: u64) -> bool {
        self.age(Door, tick).is_some_and(|t| t < 290)
            || self.age(Flowers, tick).is_some_and(|t| t < 260)
    }
    pub fn finale(&self, tick: u64) -> Option<u64> {
        self.finished
            .map(|start| tick - start)
            .filter(|age| *age < 770)
    }
    pub fn reaction(&self, tick: u64) -> Option<Line> {
        if self
            .finished
            .is_some_and(|start| (630..766).contains(&(tick - start)))
        {
            return Some(Line::Seven);
        }
        let w = self.latest?;
        let t = self.age(w, tick)?;
        match w {
            Flowers => match t {
                5..=59 => Some(Line::PetalCall),
                60..=134 => Some(Line::PetalReply),
                135..=213 => Some(Line::PetalHigh),
                214..=429 => Some(Line::Whoosh),
                430..=619 => Some(Line::Song),
                _ => None,
            },
            Door if (150..410).contains(&t) => Some(Line::Found),
            Picnic if (105..299).contains(&t) => Some(Line::Cheers),
            Spring if t < 170 => Some(Line::Cloud),
            Bubbles if t < 215 => Some(Line::Pop),
            Roots if t < 215 => Some(Line::Carrot),
            Hats if t < 265 => Some(Line::Fancy),
            _ => None,
        }
    }
}

// These are the same three solid obstacles that can hide a target in the garden.
// Intersect the horizontal ray with the obstacle footprint, even at grazing angles.
pub(super) fn clear(a: Vec2, b: Vec2) -> bool {
    for &(p, extent) in &GARDEN_SOLIDS[1..] {
        let size = extent.xz();
        let d = b - a;
        let lo = p.xz() - size * 0.5 - a;
        let hi = p.xz() + size * 0.5 - a;
        let (mut near, mut far) = (0_f32, 1_f32);
        for axis in 0..2 {
            if d[axis].abs() < 1e-5 {
                if lo[axis] > 0. || hi[axis] < 0. {
                    far = -1.;
                }
            } else {
                let x = lo[axis] / d[axis];
                let y = hi[axis] / d[axis];
                near = near.max(x.min(y));
                far = far.min(x.max(y));
            }
        }
        if near <= far {
            return false;
        }
    }
    true
}

impl Journey {
    pub fn enchanted(&self) -> bool {
        self.awake()
            && self.outside()
            && !self.at_tree()
            && !self.in_tunnel()
            && !self.passage.glade()
    }
    pub fn nearby(&self, p: Vec3, r: f32) -> bool {
        self.player.feet.xz().distance(p.xz()) <= r
    }
    pub(crate) fn in_wave(&self, id: crate::content::Target, at: Vec3, charged: bool) -> bool {
        let stone = &self.content.stone;
        let origin = self.player.feet.xz();
        stone.reaction(id).accepts(
            stone.mode(charged),
            origin.distance(at.xz()),
            clear(origin, at.xz()),
        )
    }
    pub fn aim(&self, charged: bool) -> Option<Wonder> {
        if !self.enchanted() {
            return None;
        }
        let facing = vec2(self.player.yaw.sin(), self.player.yaw.cos());
        let rank = |w: Wonder| {
            let d = w.point().xz() - self.player.feet.xz();
            d.length() - 0.85 * d.normalize_or_zero().dot(facing)
                + if self.magic.knows(w) { 0.42 } else { 0. }
        };
        [Flowers, Hats]
            .into_iter()
            .filter(|w| self.in_wave(crate::content::Target::GardenWonder, w.point(), charged))
            .min_by(|a, b| rank(*a).total_cmp(&rank(*b)))
    }
    pub fn discover(&mut self, w: Wonder) {
        if !self.enchanted()
            || self
                .magic
                .age(w, self.tick)
                .is_some_and(|age| age < self.content.stone.cooldown)
        {
            return;
        }
        if matches!(w, Door | Flowers) {
            if self.magic.acting(self.tick) || self.goal == Goal::Hug || self.in_round() {
                return;
            }
            self.magic.origin = self.heart.companion;
        }
        match w {
            Door => self.lumies.rescue(Lumie::Knoepfchen, self.tick),
            Bubbles => self.lumies.rescue(Lumie::Blubbi, self.tick),
            _ => {}
        }
        let m = &mut self.magic;
        m.latest = Some(w);
        m.starts[w as usize] = Some(self.tick);
        if !m.knows(w) {
            m.hearts |= w.bit();
            if m.hearts.count_ones() == ALL.len() as u32 {
                m.finished = Some(self.tick);
            }
        }
    }
    pub fn wave(&mut self, big: bool) {
        let wave = self.cast(big);
        self.call_owl();
        self.tree_wave(wave);
        self.wake_flowers(wave);
        if self.aim_fips(big) {
            self.lumies.rescue(Lumie::Fips, self.tick);
        } else if let Some(w) = self.aim(big) {
            self.discover(w);
        }
    }
    pub fn garden_hint(&self) -> Option<Line> {
        if self.passage.start().is_some() || self.in_round() {
            return None;
        }
        if self.carried() {
            return None;
        }
        if self.owl_waits() {
            return Some(Line::WakeOwl);
        }
        if self.passage.island()
            && self.in_wave(crate::content::Target::HeartTree,crate::portal::TREE,false)
            // Whoever has not met Luna wakes the tree once more.
            && !self.passage.luna
            && self.passage.bloom_tick.is_none()
            && self.goal != Goal::Hug
            && self.friends.held.is_none()
        {
            return Some(Line::WakeTree);
        }
        if !self.enchanted()
            || self.goal == Goal::Hug
            || self.friends.held.is_some()
            || self.nearby(GATE, 1.22)
            || self.friends.choice(self.player.feet).is_some()
        {
            return None;
        }
        if self.magic.acting(self.tick) || self.magic.slamming {
            return None;
        }
        if self.lumies.celebration(self.tick).is_some() {
            return None;
        }
        if self.nearby(DOOR, 1.82) && self.player.grounded {
            return Some(Line::Peek);
        }
        if self.arch_open() > 0.98
            && self.nearby(crate::portal::ARCH, 2.52)
            && !self.passage.returned
        {
            return Some(Line::EnterArch);
        }
        if self.aim_fips(false) {
            return Some(Line::BubbleWave);
        }
        if self.nearby(POND, 2.4) && !self.lumies.has(Lumie::Blubbi) {
            return Some(Line::PondGlide);
        }
        if self.garden_reaction().is_some() {
            return None;
        }
        if self.nearby(CARROT, 1.85) && !self.magic.knows(Roots) {
            return Some(if self.player.grounded {
                Line::Dive
            } else {
                Line::Slam
            });
        }
        if self.nearby(POND, 2.4) && !self.magic.knows(Bubbles) {
            return Some(Line::Float);
        }
        if self.nearby(PICNIC, 1.88) && self.player.grounded && !self.magic.knows(Picnic) {
            return Some(Line::Tea);
        }
        if (cap(self.player.feet).is_some() || self.magic.spring.is_some())
            && !self.magic.knows(Spring)
        {
            return Some(Line::Leap);
        }
        if let Some(w) = self.aim(false)
            && !self.magic.knows(w)
        {
            return Some(if w == Hats { Line::Hats } else { Line::Bloom });
        }
        if self.arch_open() > 0.98
            && !self.passage.returned
            && self.nearby(crate::lumies::BUBBLE, 3.1)
        {
            return None;
        }
        if self.aim_fips(true) || self.aim(true).is_some_and(|w| !self.magic.knows(w)) {
            return Some(Line::Charge);
        }
        if !self.player.grounded {
            return Some(Line::Fly);
        }
        (!self.magic.knows(Picnic) && self.interaction() == Some(crate::movement::Interaction::Hug))
            .then_some(Line::Together)
    }
    pub fn performance(&self) -> Option<(Vec3, f32, f32)> {
        if !self.enchanted() {
            return None;
        }
        let start = self.magic.origin;
        // The player can keep exploring while Ina is busy. Rejoin Leonie
        // where she is now, even when she walked away during the trick.
        let return_to = self.player.feet
            + vec3(
                if self.player.feet.x > X + 8. {
                    -0.84
                } else {
                    0.84
                },
                0.58,
                0.08,
            );
        if let Some(t) = self.magic.age(Door, self.tick).filter(|t| *t < 290) {
            let t = t as f32;
            let enter = ease(t, 0., 87.);
            let shrink = ease(t, 45., 108.) - ease(t, 154., 212.);
            let p = start
                .lerp(DOOR + vec3(0., 0.24, -0.23), enter)
                .lerp(return_to, ease(t, 186., 290.))
                + Vec3::Y * (0.14 * (t * 0.09).sin().abs());
            return Some((
                p,
                1. - 0.91 * shrink,
                std::f32::consts::PI * (1. - ease(t, 110., 168.)),
            ));
        }
        if let Some(t) = self.magic.age(Flowers, self.tick).filter(|t| *t < 260) {
            let t = t as f32;
            let approach = ease(t, 0., 57.);
            let u = ((t - 76.) / 125.).clamp(0., 1.);
            let p = start
                .lerp(FLOWER + Vec3::Y * 0.81, approach)
                .lerp(return_to, ease(t, 191., 260.))
                + vec3(
                    0.4 * (u * std::f32::consts::TAU).sin(),
                    8.2 * u * (1. - u),
                    0.,
                );
            return Some((p, 1., ease(t, 87., 186.) * std::f32::consts::TAU));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::Interaction;

    #[test]
    fn hearts_wait_for_ina_and_never_change_the_three_buds() {
        let mut j = Journey::checkpoint(false);
        let buds = j.garden.lit;
        for w in ALL {
            j.discover(w);
        }
        assert_eq!(j.magic.hearts, 0);
        assert!(j.garden_hint().is_none());
        assert_eq!(j.interaction(), Some(Interaction::Inspect));
        j.wake();
        for (i, w) in ALL.into_iter().rev().enumerate() {
            j.tick += 360;
            j.discover(w);
            j.tick += 1;
            j.discover(w);
            assert_eq!(j.magic.hearts.count_ones() as usize, i + 1);
            assert_eq!(j.magic.age(w, j.tick), Some(1));
        }
        assert_eq!(j.garden.lit, buds);
        assert_eq!(j.magic.reaction(j.tick + 660), Some(Line::Seven));
        j.tick += 800;
        j.discover(Spring);
        assert!(j.magic.finale(j.tick).is_none());
        assert!(j.magic.knows(Spring));
        assert_eq!(j.magic.reaction(j.tick), Some(Line::Cloud));
    }

    #[test]
    fn automatic_aim_prefers_facing_and_never_reaches_through_a_wall() {
        let mut j = Journey::checkpoint(true);
        j.player.feet = FLOWER.lerp(BUNNIES, 0.5);
        j.player.yaw = std::f32::consts::FRAC_PI_2;
        assert_eq!(j.aim(true), Some(Hats));
        j.player.yaw = -j.player.yaw;
        assert_eq!(j.aim(true), Some(Flowers));
        j.player.feet = at(0., 0., -1.);
        assert_eq!(j.aim(false), Some(Flowers));
        j.player.feet = BUNNIES + Vec3::Z * 4.;
        assert_eq!(j.aim(false), None);
        assert_eq!(j.aim(true), Some(Hats));
        j.player.feet = at(0., 0., -5.3);
        assert_eq!(j.aim(true), None);
        assert!(!clear(at(-6., 0., 3.).xz(), CARROT.xz()));
        assert!(clear(at(-8.5, 0., 3.).xz(), at(-8.5, 0., -2.).xz()));
    }
    #[test]
    fn ina_leaps_and_returns_from_the_hatch_before_another_trick() {
        let mut j = Journey::checkpoint(true);
        assert_eq!(j.garden_hint(), Some(Line::Bloom));
        j.wave(false);
        j.tick += 138;
        assert!(j.performance().unwrap().0.y > 2.7);
        j.player.feet = DOOR + Vec3::Z;
        j.discover(Door);
        assert!(!j.magic.knows(Door));
        j.tick += 160;
        assert_eq!(j.interaction(), Some(Interaction::Investigate));
        j.discover(Door);
        j.tick += 120;
        let (p, size, _) = j.performance().unwrap();
        assert!(size < 0.12 && p.distance(DOOR) < 0.6);
        for _ in 0..175 {
            j.tick += 1;
            j.follow();
        }
        assert!(j.performance().is_none());
        assert!(j.heart.companion.distance(j.player.feet) < 1.9);
        j.player.feet = GATE;
        assert_eq!(j.interaction(), Some(Interaction::Return));
        assert!(j.garden_hint().is_none());
    }
    #[test]
    fn a_picnic_hug_requires_free_arms_and_the_correct_location() {
        let mut j = Journey::checkpoint(true);
        j.player.feet = PICNIC;
        j.follow();
        assert_eq!(j.garden_hint(), Some(Line::Tea));
        j.friends.pickup(crate::play::Toy::Cat);
        assert_eq!(j.garden_hint(), None);
        j.player.feet = crate::movement::TENT;
        j.discover(Picnic);
        assert!(!j.magic.knows(Picnic));
        assert!(j.aim(true).is_none());
    }
}
