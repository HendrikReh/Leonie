//! The rooms that hide and seek leads through, and the doors between them.
use crate::{
    Journey, garden,
    home::{self, Door, EAST, FRONT, KITCHEN},
    movement::EXIT,
    playground,
    voice::Line,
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
    Parents,
    Bath,
    Guest,
    Garden,
    Playground,
}
use Room::*;

impl Room {
    pub const ALL: [Self; 11] = [
        Bedroom, Hall, Lounge, Kitchen, Pantry, Entry, Parents, Bath, Guest, Garden, Playground,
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
        } else if home::parents(p) {
            Parents
        } else if home::bathroom(p) {
            Bath
        } else if home::closet(p) {
            Guest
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
    /// What Ina says about it from her hiding place
    pub fn riddle(self) -> Line {
        match self {
            Bedroom => Line::RiddleBedroom,
            Hall => Line::RiddleHall,
            Lounge => Line::RiddleLounge,
            Kitchen => Line::RiddleKitchen,
            Pantry => Line::RiddlePantry,
            Entry => Line::RiddleEntry,
            Parents => Line::RiddleParents,
            Bath => Line::RiddleBath,
            Guest => Line::RiddleGuest,
            Garden => Line::RiddleGarden,
            Playground => Line::RiddlePlayground,
        }
    }
    pub fn outside(self) -> bool {
        matches!(self, Garden | Playground)
    }
    /// The only door to this room, which nobody looks into while it is shut
    pub(super) fn lock(self) -> Option<Door> {
        match self {
            Pantry => Some(Door::Pantry),
            Entry => Some(Door::Entry),
            Parents => Some(Door::Parents),
            Bath => Some(Door::Bath),
            Guest => Some(Door::Guest),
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

/// Where a step passes the line of a wall, given how far both ends are from it
fn passes(a: Vec2, b: Vec2, from: f32, to: f32) -> Option<Vec2> {
    ((from < 0.) != (to < 0.)).then(|| a.lerp(b, from / (from - to)))
}
/// Whether a step leads through the heart door
pub fn slips_through(a: Vec2, b: Vec2) -> bool {
    passes(a, b, a.y - FRONT, b.y - FRONT).is_some_and(heart_door)
}
/// The doors on a straight piece of a way and where it passes them, the next one
/// first. The doors of both bedrooms face each other across the hall.
pub fn doors_between(a: Vec2, b: Vec2) -> Vec<(Door, Vec2)> {
    let mut doors: Vec<_> = Door::ALL
        .into_iter()
        .filter_map(|door| {
            let across = |p| door.measure(p).y;
            passes(a, b, across(a), across(b))
                .filter(|p| door.measure(*p).x.abs() < door.width() * 0.5)
                .map(|p| (door, p))
        })
        .collect();
    doors.sort_by(|p, q| p.1.distance(a).total_cmp(&q.1.distance(a)));
    doors
}
/// The first door on a straight piece of a way
pub fn door_between(a: Vec2, b: Vec2) -> Option<(Door, Vec2)> {
    doors_between(a, b).into_iter().next()
}

impl Journey {
    /// Whether something that was left in the parents' room, the bathroom or the guest
    /// toilet would float in the picture, because the things around it are not drawn
    pub fn stowed(&self, p: Vec2) -> bool {
        (home::parents(p) || home::bathroom(p) || home::closet(p)) && !self.drawn(p)
    }
    /// Whether the part of the house or the garden around `p` is drawn at all. What
    /// belongs to a round must not float where a room is left out of the picture.
    /// The rules follow the sections in room/home.rs.
    pub fn drawn(&self, p: Vec2) -> bool {
        let (here, there) = (Room::of(self.player.feet.xz()), Room::of(p));
        if here == there {
            return true;
        }
        if let Some(door) = there.lock() {
            // Seen from the kitchen a cover lies on the parents' room.
            let faces = match there {
                Parents | Bath => here == Hall,
                Guest => here == Entry,
                // Nothing leads to the guest toilet but the entrance hall.
                Entry if here == Guest => return true,
                _ => !here.outside() && here != Bedroom,
            };
            return faces && self.home.amount(door) > 0.;
        }
        match there {
            Bedroom => here == Hall,
            // Painted hills stand behind the windows of the bedroom.
            Garden | Playground => here != Bedroom,
            _ if here.outside() => there == Lounge,
            _ => here != Bedroom || self.player.feet.z >= 1.6,
        }
    }
}
