//! The rooms that hide and seek leads through, and the doors between them.
use crate::{
    Journey, garden,
    home::{self, Door, EAST, FRONT, KITCHEN},
    movement::EXIT,
    playground,
};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room {
    Bedroom,
    Hall,
    Lounge,
    /// Together with the dining table
    Kitchen,
    Pantry,
    Entry,
    Garden,
    Playground,
}
use Room::*;

impl Room {
    pub const ALL: [Self; 8] = [
        Bedroom, Hall, Lounge, Kitchen, Pantry, Entry, Garden, Playground,
    ];

    pub fn of(p: Vec2) -> Self {
        let ground = p.extend(0.).xzy();
        if garden::outdoors(ground) {
            if playground::area(ground) {
                Playground
            } else {
                Garden
            }
        } else if !home::apartment(p) {
            Bedroom
        } else if p.x >= EAST {
            Hall
        } else if p.y >= KITCHEN {
            if p.x < -12. { Entry } else { Pantry }
        } else if p.y > 3.1 {
            Kitchen
        } else {
            Lounge
        }
    }
    pub fn outside(self) -> bool {
        matches!(self, Garden | Playground)
    }
    /// The door that closes this room off from the kitchen
    fn lock(self) -> Option<Door> {
        match self {
            Pantry => Some(Door::Pantry),
            Entry => Some(Door::Entry),
            _ => None,
        }
    }
}

/// The opening of the heart door. It leads straight through the wall onto the
/// terrace, so Ina slips through it on foot.
pub fn heart_door(p: Vec2) -> bool {
    let d = (p - vec2(EXIT.x, FRONT)).abs();
    d.x < 0.42 && d.y < 0.55
}

/// Where a step passes the line of a wall at `z`
fn passes(a: Vec2, b: Vec2, z: f32) -> Option<Vec2> {
    let (from, to) = (a.y - z, b.y - z);
    ((from < 0.) != (to < 0.)).then(|| a.lerp(b, from / (from - to)))
}
/// Whether a step leads through the heart door
pub fn slips_through(a: Vec2, b: Vec2) -> bool {
    passes(a, b, FRONT).is_some_and(heart_door)
}
/// The door on a straight piece of a way, and where the way passes it
pub fn door_between(a: Vec2, b: Vec2) -> Option<(Door, Vec2)> {
    Door::ALL.into_iter().find_map(|door| {
        let c = door.center();
        passes(a, b, c.y)
            .filter(|p| (p.x - c.x).abs() < door.width() * 0.5)
            .map(|p| (door, p))
    })
}

impl Journey {
    /// Whether the part of the house or the garden around `p` is drawn at all. What
    /// belongs to a round must not float where a room is left out of the picture.
    /// The rules follow the sections in room/home.rs.
    pub fn drawn(&self, p: Vec2) -> bool {
        let (here, there) = (Room::of(self.feet.xz()), Room::of(p));
        if here == there {
            return true;
        }
        if let Some(door) = there.lock() {
            return !here.outside() && here != Bedroom && self.home.amount(door) > 0.;
        }
        match there {
            Bedroom => here == Hall,
            // Painted hills stand behind the windows of the bedroom.
            Garden | Playground => here != Bedroom,
            _ if here.outside() => there == Lounge,
            _ => here != Bedroom || self.feet.z >= 1.6,
        }
    }
}
