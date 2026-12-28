//! Six pictures to build. They are an offer, nothing depends on them.
use super::{Bricks, COUNT, Kind, Place, SET, U};
use bevy::prelude::*;

pub struct Card {
    pub name: &'static str,
    pub done: &'static str,
    /// Kind, cell along the picture and height in half cubes
    pub parts: &'static [(Kind, i32, i32)],
}

pub const ALL: u8 = 0x3f;

use Kind::*;
// art/bausteine/build.py reads these lines and renders the pictures from them.
#[rustfmt::skip]
pub const CARDS: [Card; 6] = [
    Card { name: "Turm", done: "Dein Turm ist fertig!", parts: &[(Cube, 0, 0), (Cube, 0, 2), (Cube, 0, 4), (Flag, 0, 6)] },
    Card { name: "Haus", done: "Dein Haus ist fertig!", parts: &[(Cube, 0, 0), (Cube, 1, 0), (Cube, 0, 2), (Cube, 1, 2), (Roof, 0, 4)] },
    Card { name: "Brücke", done: "Deine Brücke ist fertig!", parts: &[(Cube, 0, 0), (Cube, 2, 0), (Cube, 3, 0), (Cube, 5, 0), (Beam, 0, 2), (Beam, 3, 2)] },
    Card { name: "Treppe", done: "Deine Treppe ist fertig!", parts: &[(Cube, 0, 0), (Cube, 1, 0), (Cube, 1, 2), (Cube, 2, 0), (Cube, 2, 2), (Cube, 2, 4)] },
    Card { name: "Tor", done: "Dein Tor ist fertig!", parts: &[(Pillar, 0, 0), (Pillar, 3, 0), (Arch, 0, 4), (Roof, 1, 8)] },
    Card { name: "Schloss", done: "Dein Schloss ist fertig!", parts: &[(Pillar, 0, 0), (Arch, 1, 0), (Pillar, 5, 0), (Cube, 0, 4), (Roof, 2, 4), (Cube, 5, 4), (Flag, 0, 6)] },
];

/// The middle of a part in half cells, so that quarter turns stay whole numbers
fn middle(kind: Kind, p: &Place) -> IVec2 {
    ivec2(p.x, p.z) * 2 + p.size(kind)
}

impl Bricks {
    /// The parts that show this picture, seen from any side and mirrored as well.
    /// Whatever else stands around does not matter.
    pub(super) fn shows(&self, card: usize) -> Option<Vec<usize>> {
        let parts = CARDS[card].parts;
        let (first, x0, h0) = parts[0];
        let centre = |kind: Kind, x: i32| x * 2 + kind.wide();
        let matches = |anchor: &Place, along: IVec2| {
            let start = middle(first, anchor);
            let mut found: Vec<usize> = Vec::with_capacity(parts.len());
            for &(kind, x, h) in parts {
                let want = start + along * (centre(kind, x) - centre(first, x0));
                let y = anchor.y + (h - h0) as f32 * U * 0.5;
                let i = (0..COUNT).find(|i| {
                    SET[*i] == kind
                        && !found.contains(i)
                        && self.places[*i].is_some_and(|p| {
                            !p.lies(kind)
                                && middle(kind, &p) == want
                                && (p.y - y).abs() < 0.03
                                && (kind.wide() == 1 || p.turn.is_multiple_of(2) == (along.y == 0))
                        })
                })?;
                found.push(i);
            }
            Some(found)
        };
        self.standing()
            .filter(|(_, kind, _)| *kind == first)
            .find_map(|(_, _, place)| {
                [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
                    .into_iter()
                    .find_map(|along| matches(place, along))
            })
    }
}
