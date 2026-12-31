//! Rescue identities survive a reload. The flights and dialogue only run on discovery.
use crate::{Journey, garden::at, voice::Line};
use bevy::prelude::*;

mod flight;
pub use flight::Flock;

pub const BUBBLE: Vec3 = at(-3.78, 1.53, -3.84);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lumie {
    Fips = 0,
    Blubbi = 1,
    Knoepfchen = 2,
}
use Lumie::*;
pub const TRIO: [Lumie; 3] = [Fips, Blubbi, Knoepfchen];

#[derive(Default)]
pub struct Rescues {
    pub saved: u8,
    starts: [Option<u64>; 3],
    latest: Option<Lumie>,
}
impl Rescues {
    pub fn has(&self, who: Lumie) -> bool {
        self.saved & (1 << who as usize) != 0
    }
    pub fn portal_ready(&self) -> bool {
        self.has(Fips)
    }
    pub fn age(&self, who: Lumie, tick: u64) -> Option<u64> {
        self.starts[who as usize].map(|start| tick - start)
    }
    pub fn rescue(&mut self, who: Lumie, tick: u64) {
        if !self.has(who) {
            self.starts[who as usize] = Some(tick);
            self.saved |= 1 << who as usize;
            self.latest = Some(who);
        }
    }
    pub fn celebration(&self, tick: u64) -> Option<u64> {
        if self.saved.count_ones() != TRIO.len() as u32 {
            return None;
        }
        let who = self.latest?;
        let delay = if who == Fips { 640 } else { 335 };
        self.age(who, tick)?
            .checked_sub(delay)
            .filter(|age| *age < 255)
    }
    fn reaction(&self, tick: u64) -> Option<Line> {
        let who = self.latest?;
        let t = self.age(who, tick)?;
        if self.celebration(tick).is_some() {
            return Some(Line::Trio);
        }
        match (who, t) {
            (Fips, 115..=384) => Some(Line::Fips),
            (Fips, 385..=639) => Some(Line::Apple),
            (Blubbi, 0..=334) => Some(Line::Blubbi),
            (Knoepfchen, 133..=334) => Some(Line::Button),
            _ => None,
        }
    }
}

impl Journey {
    pub fn garden_reaction(&self) -> Option<Line> {
        if let Some(line) = self.lumies.reaction(self.tick) {
            return Some(line);
        }
        let line = self.magic.reaction(self.tick)?;
        // The first visit has its own dialogue. Keep the old line on repeat visits.
        if line == Line::Found
            && self.magic.age(crate::enchantment::Wonder::Door, self.tick)
                == self.lumies.age(Knoepfchen, self.tick)
        {
            return None;
        }
        Some(line)
    }

    // A held wave first tries the nearby target on press. Keep the charge
    // from reaching past that target and freeing Fips unseen from the tree.
    pub fn aim_fips(&self, big: bool) -> bool {
        self.enchanted()
            && !self.lumies.has(Fips)
            && self.in_wave(crate::content::Target::FipsBubble, BUBBLE, big)
            && self.aim(big).is_none_or(|w| {
                self.player.feet.xz().distance_squared(BUBBLE.xz())
                    <= self.player.feet.xz().distance_squared(w.point().xz())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enchantment::{DOOR, Wonder::*},
        garden::{CAPS, POND, TREE},
    };
    #[test]
    fn only_fips_unlocks_the_tree_and_needs_no_hearts() {
        let mut j = Journey::checkpoint(true);
        j.wave(true);
        assert!(!j.lumies.portal_ready());
        j.player.feet = CAPS[1];
        j.magic = default();
        assert_eq!(j.garden_hint(), Some(Line::BubbleWave));
        j.wave(false);
        assert_eq!(j.magic.hearts, 0);
        assert!(j.lumies.portal_ready());
        j.tick += 120;
        j.wave(false);
        assert_eq!(j.lumies.age(Fips, j.tick), Some(120));
        assert_eq!(j.garden_reaction(), Some(Line::Fips));
        j.tick += 300;
        assert_eq!(j.garden_reaction(), Some(Line::Apple));
    }
    #[test]
    fn optional_friends_work_in_either_order_even_with_old_garden_hearts() {
        for order in [[Door, Bubbles], [Bubbles, Door]] {
            let mut j = Journey::checkpoint(true);
            j.magic.hearts = 127;
            for w in order {
                j.player.feet = if w == Door { DOOR + Vec3::Z } else { POND };
                j.discover(w);
                j.tick += 160;
                assert_eq!(
                    j.garden_reaction(),
                    Some(if w == Door {
                        Line::Button
                    } else {
                        Line::Blubbi
                    })
                );
                j.tick += 400;
            }
            assert_eq!(j.lumies.saved.count_ones(), 2);
            assert!(!j.lumies.portal_ready());
            j.player.feet = CAPS[1];
            j.wave(false);
            j.tick += 650;
            assert_eq!(j.garden_reaction(), Some(Line::Trio));
            j.tick += 400;
            j.discover(Door);
            j.tick += 160;
            assert_eq!(j.garden_reaction(), Some(Line::Found));
        }
    }
    #[test]
    fn all_orders_celebrate_once_without_restarting_on_repeat() {
        for first in TRIO {
            for second in TRIO {
                if first == second {
                    continue;
                }
                let last = TRIO
                    .into_iter()
                    .find(|who| *who != first && *who != second)
                    .unwrap();
                let mut rescued = Rescues::default();
                rescued.rescue(first, 0);
                rescued.rescue(second, 900);
                assert!(rescued.celebration(1600).is_none());
                rescued.rescue(last, 1800);
                assert_eq!(
                    rescued.reaction(1800 + if last == Fips { 640 } else { 335 }),
                    Some(Line::Trio)
                );
                rescued.rescue(last, 3000);
                assert!(rescued.celebration(3500).is_none());
            }
        }
    }
    #[test]
    fn no_rescue_before_awakening_or_through_the_tree() {
        let mut j = Journey::checkpoint(false);
        j.player.feet = CAPS[1];
        j.wave(true);
        j.discover(Door);
        j.discover(Bubbles);
        assert_eq!(j.lumies.saved, 0);
        j.wake();
        j.player.feet = TREE + Vec3::X * 1.2;
        assert!(!j.aim_fips(true));
        j.player.feet = BUBBLE + Vec3::Z * 4.;
        j.wave(false);
        assert!(!j.lumies.portal_ready());
        j.wave(true);
        assert!(j.lumies.portal_ready());
    }
}
