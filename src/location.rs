//! Logical travel is exclusive. Within the connected apartment and garden,
//! the physical thresholds determine which neighbours can be seen.
use crate::{
    Journey, garden, home,
    portal::{DESCEND, FLY, Passage},
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Route {
    #[default]
    Local,
    Portal(u64),
    Island,
    Glade,
}

impl Passage {
    pub fn start(&self) -> Option<u64> {
        if let Route::Portal(at) = self.route {
            Some(at)
        } else {
            None
        }
    }
    pub fn island(&self) -> bool {
        self.route == Route::Island
    }
    pub fn glade(&self) -> bool {
        self.route == Route::Glade
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    Room,
    Home,
    Garden,
    Tunnel,
    Island,
    Glade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Transit {
    Still,
    Approach,
    Flight,
    Descent,
    Blossom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Location {
    pub place: Place,
    pub transit: Transit,
}

impl Journey {
    pub(crate) fn location(&self) -> Location {
        use Place::*;
        use Transit::*;
        let (place, transit) = match self.passage.route {
            Route::Local => {
                let p = self.player.feet;
                let here = if garden::outdoors(p) {
                    Garden
                } else if home::apartment(p.xz()) {
                    Home
                } else {
                    Room
                };
                (here, Still)
            }
            Route::Portal(start) => match self.tick.saturating_sub(start) {
                t if t < FLY => (Garden, Approach),
                t if t < DESCEND => (Tunnel, Flight),
                _ => (Island, Descent),
            },
            route @ (Route::Glade | Route::Island) => (
                if route == Route::Island {
                    Island
                } else {
                    Glade
                },
                if self.passing().is_some() {
                    Blossom
                } else {
                    Still
                },
            ),
        };
        Location { place, transit }
    }
}
impl Place {
    pub fn of(game: &Journey) -> Self {
        game.location().place
    }
    pub fn local(self) -> bool {
        matches!(self, Self::Room | Self::Home | Self::Garden)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        home::Door,
        lumies::Lumie,
        movement::{EXIT, Interaction},
        portal::{ARCH, ARRIVE, LAND},
    };
    fn check(j: &Journey, p: Place, phase: Transit) {
        assert_eq!(
            j.location(),
            Location {
                place: p,
                transit: phase
            }
        );
        assert_eq!(j.at_tree(), p == Place::Island);
        assert_eq!(j.in_home(), p == Place::Home);
        assert_eq!(j.in_tunnel(), p == Place::Tunnel);
        assert_eq!(j.outside(), !matches!(p, Place::Room | Place::Home));
        if let Some(t) = j.travel_time() {
            let (pos, focus) = j.flight_camera(t);
            assert!(pos.is_finite() && focus.is_finite());
        }
    }
    #[test]
    fn both_entrances_and_portal_boundaries() {
        use Place::*;
        use Transit::*;
        let mut j = Journey::checkpoint(true);
        j.lumies.rescue(Lumie::Fips, j.tick);
        for _ in 0..2 {
            j.player.feet = crate::garden::GATE;
            j.interact(Interaction::Return);
            check(&j, Room, Still);
            j.player.feet = EXIT + Vec3::Z;
            j.interact(Interaction::Leave);
            check(&j, Garden, Still);
            let d = Door::Glass;
            let doorway = d.center();
            if !j.home.open(d) {
                j.home.toggle(d);
            }
            for _ in 0..50 {
                j.home.step(doorway + Vec2::Y);
            }
            for (step, place) in [(0.8, Home), (-0.8, Garden)] {
                j.player.feet = vec3(doorway.x, 0.01, doorway.y + step);
                assert!(j.home.contains(j.player.feet.xz()) || place == Garden);
                check(&j, place, Still);
            }
            j.player.feet = ARCH + Vec3::Z * 0.23;
            j.tick += 700;
            j.try_portal(Vec2::NEG_Y);
            check(&j, Garden, Approach);
            for t in 1..=ARRIVE {
                j.tick += 1;
                j.travel_step(t, Vec2::ZERO);
                let (p, phase) = if t < FLY {
                    (Garden, Approach)
                } else if t < DESCEND {
                    (Tunnel, Flight)
                } else if t < ARRIVE {
                    (Island, Descent)
                } else {
                    (Island, Still)
                };
                check(&j, p, phase);
            }
            assert_eq!(j.player.feet, LAND);
            j.interact(Interaction::BackGarden);
            check(&j, Garden, Still);
        }
    }
}
