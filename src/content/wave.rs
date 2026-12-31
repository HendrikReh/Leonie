//! A cast snapshots its presentation so later tuning changes cannot move a wave in flight.
use super::{Heartstone, Mode, Reaction, Shape, Target};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pulse {
    pub start: u64,
    pub origin: Vec3,
    pub mode: Mode,
    pub duration: u64,
}

impl Heartstone {
    pub fn charged_at(&self, held: u64) -> bool {
        held == self.charge_ticks
    }
    pub fn mode(&self, charged: bool) -> Mode {
        if charged { self.charged } else { self.tap }
    }
    pub fn reaction(&self, id: Target) -> Reaction {
        *self
            .targets
            .iter()
            .find(|r| r.id == id)
            .expect("all reactions validated at load")
    }
    pub fn pulse(&self, charged: bool, start: u64, origin: Vec3) -> Pulse {
        Pulse {
            start,
            origin,
            mode: self.mode(charged),
            duration: self.duration,
        }
    }
}
impl Reaction {
    pub fn accepts(self, mode: Mode, distance: f32, visible: bool) -> bool {
        let reach = mode.radius + self.padding;
        (!self.sight || visible)
            && match self.shape {
                Shape::Disc => distance <= reach,
                Shape::OpenDisc => distance < reach,
            }
    }
}
impl Pulse {
    pub fn progress(self, tick: u64) -> f32 {
        tick.saturating_sub(self.start) as f32 / self.duration as f32
    }
    pub fn arrival(self, distance: f32) -> u64 {
        self.start + (self.duration as f32 * (distance / self.mode.radius).min(1.)) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Target::*;
    #[test]
    fn edges_sight_and_time() {
        let stone = &super::super::packaged().unwrap().stone;
        assert!(!stone.charged_at(64));
        assert!(stone.charged_at(65));
        assert!(!stone.charged_at(66));
        for (charged, radius) in [(false, 3.0_f32), (true, 5.5)] {
            let wave = stone.pulse(charged, 30, Vec3::ZERO);
            assert_eq!(wave.mode.radius, radius);
            for id in [FipsBubble, GardenWonder, HeartTree, GiantFlower, Mossback] {
                let rule = stone.reaction(id);
                let limit = if id == GiantFlower {
                    radius + 0.4
                } else {
                    radius
                };
                assert!(rule.accepts(wave.mode, limit.next_down(), true));
                assert_eq!(
                    rule.accepts(wave.mode, limit, true),
                    !matches!(id, GiantFlower | Mossback)
                );
                assert!(!rule.accepts(wave.mode, limit.next_up(), true));
                assert_eq!(
                    rule.accepts(wave.mode, 0., false),
                    !matches!(id, FipsBubble | GardenWonder)
                );
            }
            assert_eq!(wave.arrival(0.), 30);
            assert_eq!(wave.arrival(radius * 0.5), 107);
            assert_eq!(wave.arrival(radius + 0.39), 185);
            assert!(wave.progress(184) < 1.);
            assert_eq!(wave.progress(185), 1.);
        }
    }
}
