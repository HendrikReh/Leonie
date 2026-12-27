use crate::settings::Aids;

// Simulation runs at 100 Hz. Both deadlines are inclusive.
const GRACE: u64 = 15;
const BUFFER: u64 = 18;

#[derive(Default, Debug)]
pub struct Jumps {
    grace_until: Option<u64>,
    buffer_until: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub enum Takeoff {
    Ground,
    Air,
}

impl Jumps {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    // Only call for a passive loss of footing. Deliberate takeoff never arms grace.
    pub fn left_edge(&mut self, now: u64, aids: Aids) {
        self.grace_until = aids.late.then_some(now + GRACE);
    }
    pub fn press(
        &mut self,
        now: u64,
        grounded: bool,
        air_available: bool,
        aids: Aids,
    ) -> Option<Takeoff> {
        let grace = aids.late && self.grace_until.is_some_and(|end| now <= end);
        self.clear();
        if grounded || grace {
            return Some(Takeoff::Ground);
        }
        if air_available {
            return Some(Takeoff::Air);
        }
        if aids.early {
            self.buffer_until = Some(now + BUFFER);
        }
        None
    }
    pub fn land(&mut self, now: u64, aids: Aids) -> bool {
        let buffered = aids.early && self.buffer_until.is_some_and(|end| now <= end);
        self.clear();
        buffered
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_combination_at_both_boundaries() {
        for late in [true, false] {
            for early in [true, false] {
                let aids = Aids { late, early };
                for dt in [1, 14, 15, 16, 17, 18, 19] {
                    let mut j = Jumps::default();
                    j.left_edge(100, aids);
                    assert_eq!(
                        j.press(100 + dt, false, false, aids).is_some(),
                        late && dt <= 15
                    );
                    j.clear();
                    assert_eq!(j.press(100, false, false, aids), None);
                    assert_eq!(j.land(100 + dt, aids), early && dt <= 18);
                    assert!(!j.land(100 + dt, aids));
                }
            }
        }
    }
    #[test]
    fn grace_then_air_never_queue_a_consumed_press() {
        let a = Aids::default();
        let mut j = Jumps::default();
        j.left_edge(0, a);
        assert_eq!(j.press(2, false, true, a), Some(Takeoff::Ground));
        assert_eq!(j.press(3, false, true, a), Some(Takeoff::Air));
        assert!(!j.land(4, a));
        assert_eq!(j.press(5, true, false, a), Some(Takeoff::Ground));
        assert_eq!(j.press(6, false, false, a), None);
        j.clear();
        assert!(!j.land(9, a));
    }
    #[test]
    fn disabling_or_reset_drops_pending_assistance() {
        let mut j = Jumps::default();
        let off = Aids {
            late: false,
            early: false,
        };
        j.left_edge(0, Aids::default());
        assert_eq!(j.press(1, false, false, off), None);
        j.press(2, false, false, Aids::default());
        assert!(!j.land(3, off));
        j.left_edge(4, Aids::default());
        j.clear();
        assert_eq!(j.press(5, false, false, Aids::default()), None);
    }
}
