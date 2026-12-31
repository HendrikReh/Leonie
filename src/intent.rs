//! Actor identity outlives a model, a device and its connection.
use crate::controls::Actions;
use bevy::prelude::*;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Actor {
    Leonie,
    Ina,
}

/// Optional assignment on a gamepad. Solo play has no assigned second pad.
#[derive(Component)]
pub(crate) struct Pilot(pub Actor);

/// Both character controllers consume a tick of action intent. Only the
/// companion implements autonomous movement. Leonie idles without input.
#[derive(Default)]
pub(crate) enum Intent {
    #[default]
    Automatic,
    Directed(Actions),
}

#[derive(Resource, Default)]
pub(crate) struct CompanionInput(pub Option<Actions>);

#[derive(Resource, Default)]
pub(crate) struct Orders {
    pub leonie: Actions,
    pub ina: Intent,
}
impl Orders {
    pub fn set(&mut self, actor: Actor, source: Option<&mut Actions>) {
        let intent = source.map_or(Intent::Automatic, |a| Intent::Directed(a.take_tick()));
        match actor {
            Actor::Leonie => {
                self.leonie = match intent {
                    Intent::Directed(a) => a,
                    Intent::Automatic => default(),
                }
            }
            Actor::Ina => self.ina = intent,
        }
    }
}
