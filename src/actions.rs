//! Gameplay choices independent of input device, labels and tip visibility.
use crate::{
    Journey,
    movement::{Goal, Interaction},
    playground::Play,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Action {
    Jump,
    Use,
    Place,
    Stomp,
    Previous,
    Next,
    Pause,
    Forward,
    Left,
    Backward,
    Right,
    Restart,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cycle {
    Turn,
    Chest,
    Sand,
    Friends,
    Games,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Secondary {
    Set,
    PutDown,
    Tidy,
    Cast,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Available {
    pub primary: Option<Interaction>,
    pub secondary: Option<Secondary>,
    pub cycle: Option<Cycle>,
    pub jump: bool,
    pub stomp: bool,
    pub ride: Option<Play>,
    pub climbing: bool,
}

impl Journey {
    /// Resolve the target once for a decision. A cycle can change the target
    /// in the same tick, so simultaneous confirmation resolves it again.
    pub(crate) fn available(&self) -> Available {
        if self.on_stage()
            || self.passage.start().is_some()
            || self.led().is_some()
            || self.goal == Goal::Hug
        {
            return Available::default();
        }
        let ride = self.play_ride().map(|r| r.kind);
        let primary = self.interaction();
        let secondary = self.secondary();
        let cycle = if !self.player.grounded || self.riding().is_some() {
            None
        } else if self.bricks.carried.is_some() {
            Some(Cycle::Turn)
        } else {
            match primary {
                Some(Interaction::Chest) => Some(Cycle::Chest),
                Some(Interaction::Play(Play::Bake | Play::Dig)) => Some(Cycle::Sand),
                Some(Interaction::Pickup(_))
                    if self
                        .friends
                        .target(self.player.feet, self.sand_marker(), 1)
                        .is_some() =>
                {
                    Some(Cycle::Friends)
                }
                Some(Interaction::Hug | Interaction::Invite(_))
                    if self.awake() && self.friends.held.is_none() && self.pastimes().len() > 1 =>
                {
                    Some(Cycle::Games)
                }
                _ => None,
            }
        };
        Available {
            primary,
            secondary,
            cycle,
            ride,
            climbing: self.climbing(),
            jump: !self.crawling()
                && !ride.is_some_and(Play::digs)
                && (ride.is_some() || self.riding().is_none()),
            stomp: self.can_stomp(),
        }
    }

    pub(crate) fn secondary(&self) -> Option<Secondary> {
        if self.riding().is_some()
            || self.goal == Goal::Hug
            || self.on_stage()
            || self.passage.start().is_some()
            || self.led().is_some()
        {
            return None;
        }
        if self.bricks.carried.is_some() {
            return (self.player.grounded && self.bricks.preview.is_some())
                .then_some(Secondary::Set);
        }
        if self.friends.held.is_some() {
            // Not in the tub, on a toilet or at a basin
            return (self.player.grounded && !self.occupied()).then_some(Secondary::PutDown);
        }
        if self.at_chest() {
            return (self.player.grounded && self.bricks.any()).then_some(Secondary::Tidy);
        }
        (self.awake() && !self.in_round()).then_some(Secondary::Cast)
    }

    pub(crate) fn cycle_target(&mut self, choice: Cycle, step: i32) {
        match choice {
            Cycle::Turn => {
                self.bricks.turn = (i32::from(self.bricks.turn) - step).rem_euclid(4) as u8
            }
            Cycle::Chest => self.bricks.browse(step),
            Cycle::Sand => self.sand_browse(step),
            Cycle::Games => {
                self.browse_games(step);
            }
            Cycle::Friends => self
                .friends
                .cycle_at(self.player.feet, self.sand_marker(), step),
        }
    }
}
