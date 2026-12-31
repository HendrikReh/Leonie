//! Floor plan in metres. Looking into the home from the dining table (+X),
//! the bedroom lies to the left (-Z), the parents' room to the right.
use crate::{
    Journey,
    bath::{FOAM, TUB, TUB_HALF},
    garden,
    wash::{BASINS, LOOS, STEP},
};
use bevy::prelude::*;

pub const FRONT: f32 = -4.5;
pub const WEST: f32 = -16.;
pub const EAST: f32 = -7.6;
pub const HALL: f32 = 4.5;
pub const KITCHEN: f32 = 12.5;
/// The parents' room lies between the end of the hall and this wall.
pub const PARENTS: f32 = 7.5;
pub const BACK: f32 = 13.1;
/// The end of the hall. Behind it lies the bathroom, as deep as the hall.
pub const BATH: f32 = 0.6;
pub const BATH_END: f32 = 6.2;
/// Between the entrance hall and the pantry or the guest toilet
pub const SIDE: f32 = -12.5;
/// The guest toilet begins behind the pantry and leads to a corner of its own.
pub const CLOSET: f32 = 15.7;
pub const CLOSET_EAST: f32 = -9.2;
pub const CLOSET_SOUTH: f32 = 19.2;
/// The wall with the front door
pub const PORCH: f32 = 18.2;
pub const SOFA: Vec2 = vec2(-8.37, 0.62);
/// The big bed is as high as the sofa.
pub const BIG_BED: Vec2 = vec2(-4.9, 9.17);
pub const SEAT: f32 = 0.64;

/// What throws Leonie up in the flat like the mattress of her own bed
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spring {
    Sofa,
    BigBed,
}
pub fn spring(p: Vec3) -> Option<Spring> {
    let over = |at: Vec2, half: Vec2| (p.xz() - at).abs().cmple(half).all();
    if over(SOFA, vec2(0.675, 1.775)) {
        Some(Spring::Sofa)
    } else if over(BIG_BED, vec2(1.2, 1.55)) {
        Some(Spring::BigBed)
    } else {
        None
    }
}

/// Centre x and z, width and length of every wall. The Blender scripts in
/// art/wohnung read this table, too.
pub const WALLS: [(f32, f32, f32, f32); 24] = [
    (WEST, 6.85, 0.16, 22.7),
    (EAST, 0., 0.16, 9.),
    (EAST, 11.6, 0.16, 8.2),
    (-5.25, HALL, 4.7, 0.16),
    (-0.15, HALL, 1.5, 0.16),
    (BATH, 4.75, 0.16, 0.5),
    (-5.25, PARENTS, 4.7, 0.16),
    (-15.625, KITCHEN, 0.75, 0.16),
    (-11.825, KITCHEN, 2.85, 0.16),
    (-8., KITCHEN, 0.8, 0.16),
    (-12., 14.1, 0.16, 3.2),
    (SIDE, 14.225, 0.16, 3.45),
    (-14.25, PORCH, 3.5, 0.16),
    (-10.05, CLOSET, 4.9, 0.16),
    (-0.15, PARENTS, 1.5, 0.16),
    (BATH, 10.3, 0.16, 5.6),
    (-3.5, BACK, 8.2, 0.16),
    // The bathroom: beside its door, towards the bedroom, its end and the garden
    (BATH, 7.25, 0.16, 0.5),
    (3.4, HALL, 5.6, 0.16),
    (BATH_END, 6., 0.16, 3.16),
    (3.4, PARENTS, 5.6, 0.16),
    // The guest toilet: beside its door, its end and the garden
    (SIDE, 18.575, 0.16, 1.25),
    (CLOSET_EAST, 17.45, 0.16, 3.66),
    (-10.85, CLOSET_SOUTH, 3.3, 0.16),
];

// Solid furniture doubles as a placement map for toys. The seat, table and
// worktop can all be reached with an ordinary jump.
pub(crate) struct Piece {
    pub at: Vec2,
    pub size: Vec2,
    pub height: f32,
}
const fn piece(x: f32, z: f32, w: f32, l: f32, h: f32) -> Piece {
    Piece {
        at: vec2(x, z),
        size: vec2(w, l),
        height: h,
    }
}
pub(crate) const PIECES: &[Piece] = &[
    piece(SOFA.x, SOFA.y, 1.35, 3.55, SEAT),
    piece(-8.14, -2.86, 0.91, 1.84, 0.93),
    piece(-15.53, 0., 0.78, 3.34, 1.91),
    piece(-11.14, 0.35, 1.52, 2.1, 0.51),
    piece(-12.2, 5.64, 3.5, 1.48, 0.93),
    piece(-12.2, 4.24, 2.94, 0.55, 0.52),
    piece(-15.57, 6.42, 0.75, 7.26, 2.65),
    piece(-8.14, 9.95, 0.98, 4.9, 2.86),
    piece(-11.31, 10.05, 1.57, 4.86, 0.97),
    piece(-11.35, 14.94, 0.84, 0.83, 1.74),
    piece(-8.08, 14.24, 0.78, 2.63, 2.6),
    piece(-15.58, 15.92, 0.67, 1.84, 1.05),
    // Plants, the standing lamp, the basket for toys, herbs and the shoe shelf
    piece(-15.62, 2.26, 0.5, 0.5, 1.2),
    piece(-15.6, -2.45, 0.5, 0.5, 1.2),
    piece(-7.98, 2.86, 0.34, 0.34, 1.9),
    piece(-8.02, 3.62, 0.56, 0.56, 1.12),
    piece(-15.62, 10.66, 0.5, 0.8, 1.5),
    piece(-0.18, 4.77, 1.12, 0.36, 1.12),
    // The big bed with its two small tables, the wardrobe, the dressing table, the
    // armchair and the laundry basket
    piece(BIG_BED.x, BIG_BED.y, 2.4, 3.1, SEAT),
    piece(-6.42, 7.92, 0.52, 0.5, 0.66),
    piece(-3.38, 7.92, 0.52, 0.5, 0.66),
    piece(0.13, 10.3, 0.78, 2.1, 2.5),
    piece(-7.2, 11.85, 0.62, 1.34, 0.86),
    piece(-0.35, 12.35, 1.1, 1.0, 0.95),
    piece(-7.24, 10.35, 0.5, 0.5, 0.9),
    // The tub, the shower curtain, the washstand and the shelf with the towels
    piece(TUB.x, TUB.y, 2. * TUB_HALF.x, 2. * TUB_HALF.y, FOAM),
    piece(5.72, 5.78, 0.84, 0.08, 2.1),
    piece(5.83, 6.75, 0.56, 1.2, 0.84),
    piece(4.66, 4.76, 0.64, 0.34, 1.1),
    // The toilet, the small basin and the stool with the paper rolls
    piece(LOOS[0].x, LOOS[0].y, 0.5, 0.86, 0.5),
    piece(-9.46, 17.15, 0.42, 0.8, 0.7),
    piece(-9.55, 16.02, 0.4, 0.4, 0.5),
    // The toilet in the bathroom and the step in front of the washstand
    piece(LOOS[1].x, LOOS[1].y, 0.5, 0.86, 0.5),
    piece(5.32, BASINS[1].z, 0.34, 0.5, STEP),
];
/// Do the pillows of the big bed lie here?
fn pillow(p: Vec2) -> bool {
    let d = p - BIG_BED;
    d.x.abs() < 1.2 && (-1.55..-0.75).contains(&d.y)
}

pub(crate) fn drop_height(p: Vec2, y: f32) -> Option<f32> {
    if !apartment(p) || !Home::default().contains(p) || Door::ALL.iter().any(|d| d.near(p)) {
        return None;
    }
    for piece in PIECES {
        let d = (p - piece.at).abs() - piece.size * 0.5;
        if d.max_element() < 0.27 {
            return (d.max_element() < -0.07
                && piece.height < 1.1
                && (y - piece.height).abs() < 0.56)
                .then_some(piece.height + if pillow(p) { 0.16 } else { 0.02 });
        }
    }
    (y < 0.24).then_some(0.04)
}

/// Floor of the flat for a cell of the building grid: free floor, the sofa or the
/// big bed
pub(crate) fn building_ground(p: Vec2) -> Option<f32> {
    if !Home::default().contains(p) || Door::ALL.iter().any(|d| d.near(p)) {
        return None;
    }
    for piece in PIECES {
        let d = ((p - piece.at).abs() - piece.size * 0.5).max_element();
        if d < 0.24 {
            return (piece.height == SEAT && d < -0.2 && !pillow(p)).then_some(SEAT);
        }
    }
    Some(0.)
}
/// Somewhere in the bedroom or the flat, not in the garden
pub(crate) fn indoors(p: Vec3) -> bool {
    !garden::outdoors(p) && Home::default().contains(p.xz()) && (0. ..4.).contains(&p.y)
}

const SKIN: f32 = 0.33;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    Bedroom,
    Glass,
    Pantry,
    Entry,
    Parents,
    Bath,
    Guest,
}
use Door::*;
impl Door {
    pub const ALL: [Self; 7] = [Bedroom, Glass, Pantry, Entry, Parents, Bath, Guest];
    pub fn center(self) -> Vec2 {
        match self {
            Bedroom => vec2(-1.9, HALL),
            Glass => vec2(-14.6, FRONT),
            Pantry => vec2(-9.4, KITCHEN),
            Entry => vec2(-14.25, KITCHEN),
            Parents => vec2(-1.9, PARENTS),
            Bath => vec2(BATH, 6.),
            Guest => vec2(SIDE, 16.95),
        }
    }
    /// Whether it sits in a wall that runs away from the camera
    pub fn sideways(self) -> bool {
        matches!(self, Bath | Guest)
    }
    /// A place seen from the middle of the opening: along the wall and across it
    pub fn measure(self, p: Vec2) -> Vec2 {
        let d = p - self.center();
        if self.sideways() { d.yx() } else { d }
    }
    /// Width and depth of the opening on the floor
    pub fn span(self, deep: f32) -> Vec2 {
        let size = vec2(self.width(), deep);
        if self.sideways() { size.yx() } else { size }
    }
    pub fn width(self) -> f32 {
        if self == Glass { 2.8 } else { 2. }
    }
    pub fn near(self, p: Vec2) -> bool {
        let d = self.measure(p).abs();
        d.x < self.width() * 0.5 + 0.35 && d.y < 1.48
    }
    pub fn label(self, open: bool) -> &'static str {
        match (self, open) {
            (Glass, true) => "Glastür zuschieben",
            (Glass, false) => "Glastür aufschieben",
            (_, true) => "Tür schließen",
            (Bedroom, false) => "Zimmertür öffnen",
            (Pantry, false) => "Abstellkammer öffnen",
            (Entry, false) => "Zum zweiten Flur",
            (Parents, false) => "Schlafzimmer öffnen",
            (Bath, false) => "Badezimmer öffnen",
            (Guest, false) => "Gäste-WC öffnen",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Home {
    open: [bool; Door::ALL.len()],
    amount: [f32; Door::ALL.len()],
}
impl Default for Home {
    fn default() -> Self {
        Self {
            open: Door::ALL.map(|d| d == Bedroom),
            amount: Door::ALL.map(|d| f32::from(d == Bedroom)),
        }
    }
}
impl Home {
    /// Every door stands open.
    pub fn unlocked() -> Self {
        Self {
            open: [true; Door::ALL.len()],
            amount: [1.; Door::ALL.len()],
        }
    }
    pub fn open(&self, d: Door) -> bool {
        self.open[d as usize]
    }
    pub fn amount(&self, d: Door) -> f32 {
        let f = self.amount[d as usize];
        f * f * (3. - 2. * f)
    }
    pub fn toggle(&mut self, d: Door) {
        self.open[d as usize] ^= true;
    }
    pub fn swing_open(&mut self, d: Door) {
        self.open[d as usize] = true;
    }
    pub fn step(&mut self, p: Vec2) {
        for d in Door::ALL {
            let i = d as usize;
            let delta = d.measure(p).abs();
            // Never close on a child standing in the opening.
            if delta.y < SKIN + 0.07 && delta.x < d.width() * 0.5 && self.amount[i] > 0. {
                self.open[i] = true;
            }
            self.amount[i] =
                (self.amount[i] + if self.open[i] { 0.025 } else { -0.025 }).clamp(0., 1.);
        }
    }
    // A union of inset floor rectangles, joined only across open thresholds.
    // The same limits apply in the air so a double jump cannot skip a wall.
    pub fn contains(&self, p: Vec2) -> bool {
        let rect = |x1: f32, z1: f32, x2: f32, z2: f32| {
            (x1..=x2).contains(&p.x) && (z1..=z2).contains(&p.y)
        };
        rect(-6.15, -4.18, 6.15, 4.14)
            || rect(WEST + SKIN, FRONT + SKIN, EAST - SKIN, KITCHEN - SKIN)
            || rect(EAST - 0.5, HALL + SKIN, BATH - SKIN, PARENTS - SKIN)
            || rect(EAST + SKIN, PARENTS + SKIN, BATH - SKIN, BACK - SKIN)
            || rect(WEST + SKIN, KITCHEN + SKIN, SIDE - SKIN, PORCH - SKIN)
            || rect(-12. + SKIN, KITCHEN + SKIN, EAST - SKIN, CLOSET - SKIN)
            || rect(BATH + SKIN, HALL + SKIN, BATH_END - SKIN, PARENTS - SKIN)
            || rect(
                SIDE + SKIN,
                CLOSET + SKIN,
                CLOSET_EAST - SKIN,
                CLOSET_SOUTH - SKIN,
            )
            || rect(
                garden::X - 9.,
                garden::Z - 4.65,
                garden::X + 9.,
                FRONT - SKIN,
            )
            || crate::playground::contains(p)
            || Door::ALL.into_iter().any(|d| {
                let a = self.amount(d);
                let delta = d.measure(p);
                let gap = if d == Glass {
                    d.width() * a
                } else if a >= 0.98 {
                    d.width()
                } else {
                    0.
                };
                let x = delta.x + d.width() * 0.5;
                delta.y.abs() <= 0.45 && x >= SKIN && x <= gap - SKIN
            })
    }
    pub fn constrain(&self, from: Vec3, mut to: Vec3) -> Vec3 {
        if !self.contains(to.xz()) {
            if !self.contains(vec2(to.x, from.z)) {
                to.x = from.x;
            }
            if !self.contains(to.xz()) {
                to.z = from.z;
            }
        }
        to
    }
}

pub fn apartment(p: Vec2) -> bool {
    p.y >= FRONT && (p.x < EAST || p.y >= HALL)
}
/// Whether a place in the flat belongs to the parents' room
pub fn parents(p: Vec2) -> bool {
    (EAST..BATH).contains(&p.x) && p.y >= PARENTS
}
/// Or to the bathroom, up to its walls
pub fn bathroom(p: Vec2) -> bool {
    p.x > BATH && (HALL..PARENTS + 0.1).contains(&p.y)
}
/// Or to the guest toilet
pub fn closet(p: Vec2) -> bool {
    p.x > SIDE && p.x < EAST && p.y > CLOSET
}
pub fn room(p: Vec2) -> &'static str {
    if parents(p) {
        "Elternschlafzimmer"
    } else if bathroom(p) {
        "Badezimmer"
    } else if closet(p) {
        "Gäste-WC"
    } else if p.x >= EAST {
        "Flur zum Kinderzimmer"
    } else if p.y >= KITCHEN {
        if p.x < -12. {
            "Eingangsflur"
        } else {
            "Abstellkammer"
        }
    } else if p.y > 7.5 {
        "Küche"
    } else if p.y > 3.1 {
        "Essbereich"
    } else {
        "Wohnzimmer"
    }
}

impl Journey {
    pub fn in_home(&self) -> bool {
        !self.outside() && apartment(self.feet.xz())
    }
    pub fn home_target(&self) -> Vec3 {
        let p = self.feet;
        let target = if parents(p.xz()) {
            Parents
        } else if bathroom(p.xz()) {
            Bath
        } else if closet(p.xz()) {
            Guest
        } else if p.z > KITCHEN {
            if p.x < -12. { Entry } else { Pantry }
        } else if p.x > EAST {
            Bedroom
        } else {
            Glass
        };
        let q = target.center();
        vec3(q.x, 1.48, q.y)
    }
    // The garden story needs free hands for Ina. Keep the visible slider
    // where it is while a block is held, but reserve the threshold.
    pub fn walkable_home(&self) -> Home {
        let mut layout = self.home;
        if self.bricks.carried.is_some() {
            layout.amount[Glass as usize] = 0.;
        }
        layout
    }
    pub fn home_door(&self) -> Option<Door> {
        let here = self.feet.xz();
        Door::ALL
            .into_iter()
            .filter(|&d| {
                d.near(here)
                    && (d != Glass || (self.guide.is_some() && self.bricks.carried.is_none()))
            })
            // At the end of the hall two of them are close.
            .min_by(|a, b| {
                let gap = |d: &Door| d.measure(here).length();
                gap(a).total_cmp(&gap(b))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_left_pane_moves_and_cannot_trap_player() {
        let mut h = Home::default();
        let threshold = Glass.center();
        assert!(!h.contains(threshold));
        h.toggle(Glass);
        for _ in 0..45 {
            h.step(threshold + Vec2::Y);
        }
        assert!(h.contains(threshold));
        for n in [1., 2.] {
            assert!(!h.contains(threshold + Vec2::X * Glass.width() * n));
        }
        h.toggle(Glass);
        h.step(threshold);
        assert!(h.open(Glass));
        h.toggle(Glass);
        for _ in 0..45 {
            h.step(threshold - Vec2::Y);
        }
        assert!(!h.contains(threshold));
    }

    #[test]
    fn every_room_is_accessible_before_ina() {
        let mut game = Journey::default();
        for door in [Bedroom, Entry, Pantry, Parents, Bath, Guest, Glass] {
            let p =
                door.center() - door.span(0.8) * if door.sideways() { Vec2::X } else { Vec2::Y };
            game.feet = vec3(p.x, 0.01, p.y);
            assert_eq!(game.home_door(), (door != Glass).then_some(door));
        }
        game.guide = Some((0, game.feet));
        assert_eq!(game.home_door(), Some(Glass));
    }

    #[test]
    fn putting_down_a_block_restores_the_open_garden_route() {
        let mut game = Journey::default();
        let p = Glass.center();
        game.feet = vec3(p.x, 0.01, p.y + 0.6);
        game.guide = Some((0, game.feet));
        game.home.toggle(Glass);
        for _ in 0..45 {
            game.home.step(game.feet.xz());
        }
        game.bricks.fetch();
        assert!(game.home.open(Glass));
        assert_eq!(game.home_door(), None);
        assert!(!game.walkable_home().contains(p));
        game.bricks.stow(default(), 0);
        assert_eq!(game.home_door(), Some(Glass));
        assert!(game.walkable_home().contains(p));
    }

    #[test]
    fn walls_and_openings_block_even_a_gliding_child() {
        let h = Home::default();
        for door in Door::ALL {
            assert_eq!(h.contains(door.center()), door == Bedroom);
        }
        let p = vec3(-12., 3., -4.16);
        assert_eq!(h.constrain(p, p - Vec3::Z * 0.05), p);
        assert!(!h.contains(vec2(-4., PARENTS)));
        assert!(!h.contains(vec2(-4., BACK)) && !h.contains(vec2(EAST, 10.)));
        assert!(!h.contains(vec2(0.6, 10.)) && h.contains(vec2(-2., 11.)));
        assert!(!h.contains(vec2(-14., PORCH)));
        // Both small rooms are floor from the start, only their doors are shut.
        for (door, inside) in [(Bath, vec2(3., 6.4)), (Guest, vec2(-11., 17.2))] {
            let p = door.center();
            let (before, behind) = (p - Vec2::X * 0.6, p + Vec2::X * 0.6);
            assert!(h.contains(before) && h.contains(behind) && h.contains(inside));
            let mut open = h;
            open.swing_open(door);
            for _ in 0..45 {
                open.step(Vec2::ZERO);
            }
            for k in 0..=24 {
                let q = before.lerp(behind, k as f32 / 24.);
                assert!(open.contains(q), "{door:?} {q}");
            }
            assert!(!open.contains(p + Vec2::Y) && !open.contains(p - Vec2::Y));
        }
    }
}
