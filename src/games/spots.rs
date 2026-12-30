//! The hiding places. Leonie and Ina share them, so whoever has seen Ina in one of
//! them knows a new place for herself.
use super::rooms::Room;
use crate::{
    bath::{self, TUB},
    garden::at,
    movement::TENT,
};
use bevy::prelude::*;

pub struct Spot {
    /// Where the feet stand
    pub at: Vec3,
    /// Where Ina's scarf waves from behind the cover
    pub flag: Vec3,
}
impl Spot {
    pub fn room(&self) -> Room {
        Room::of(self.at.xz())
    }
}
const fn spot(at: Vec3, flag: Vec3) -> Spot {
    Spot { at, flag }
}

/// This one needs a view of its own.
pub const BELOW_SLIDE: usize = 1;

/// Every room but the guest toilet has at least two of them, so that Ina can look into
/// a wrong one first.
pub const ALL: [Spot; 30] = [
    // ---- Bedroom
    // In the den, between the ladder and the slide
    spot(vec3(-3.95, 0., -2.85), vec3(-3.32, 0.62, -1.66)),
    // Below the slide
    spot(vec3(-2.45, 0., -1.22), vec3(-1.82, 0.70, -0.95)),
    // In the tent
    spot(
        vec3(TENT.x - 0.02, 0., TENT.z + 0.35),
        vec3(TENT.x - 0.95, 1.05, TENT.z + 1.62),
    ),
    // Behind the tent
    spot(vec3(2.05, 0., -3.35), vec3(2.42, 1.10, -2.70)),
    // Between the play kitchen and the chest
    spot(vec3(5.70, 0., 2.35), vec3(6.05, 1.02, 2.72)),
    // Between the wardrobe and the ladder
    spot(vec3(-5.92, 0., -1.12), vec3(-5.60, 1.00, -0.85)),
    // ---- Hall
    // At its end
    spot(vec3(-0.25, 0., 6.75), vec3(-0.30, 1.05, 6.95)),
    // Behind the corner to the living room
    spot(vec3(-6.90, 0., 5.12), vec3(-7.18, 1.05, 4.92)),
    // ---- Living room
    // Between the sofa and the desk
    spot(vec3(-8.25, 0., -1.55), vec3(-8.72, 0.92, -1.40)),
    // Beside the plant next to the television
    spot(vec3(-14.95, 0., 2.25), vec3(-15.20, 1.10, 2.52)),
    // Beside the plant at the glass front
    spot(vec3(-15.35, 0., -3.40), vec3(-15.20, 1.05, -2.45)),
    // ---- Kitchen
    // Behind the long worktop
    spot(vec3(-9.65, 0., 11.60), vec3(-10.42, 1.05, 11.70)),
    // Beside the herbs
    spot(vec3(-14.95, 0., 11.55), vec3(-15.30, 1.35, 11.05)),
    // Between the table and the worktop
    spot(vec3(-11.25, 0., 7.08), vec3(-11.25, 1.05, 7.72)),
    // ---- Pantry
    // Behind the coloured crates
    spot(vec3(-11.30, 0., 14.05), vec3(-10.85, 1.25, 14.42)),
    // Beside the shelf
    spot(vec3(-8.95, 0., 15.10), vec3(-8.95, 1.05, 15.35)),
    // ---- Entrance hall
    // Below the jackets, at the end of the bench
    spot(vec3(-15.35, 0., 14.55), vec3(-15.45, 1.10, 14.95)),
    // In the corner beside the front door
    spot(vec3(-15.50, 0., 17.50), vec3(-15.62, 1.05, 17.78)),
    // ---- Parents' room
    // Beside the big bed
    spot(vec3(-6.70, 0., 9.05), vec3(-6.42, 1.00, 8.35)),
    // Behind the wardrobe
    spot(vec3(0.02, 0., 8.62), vec3(-0.35, 1.45, 9.10)),
    // ---- Garden
    // Behind the hedge
    spot(at(-6.10, 0., 1.20), at(-5.75, 0.78, 1.85)),
    // Beside the little house
    spot(at(-5.28, 0., -4.30), at(-5.42, 1.10, -3.62)),
    // Behind the blue mushroom
    spot(at(-3.10, 0., -2.98), at(-3.10, 0.86, -2.30)),
    // Beside the trunk of the apple tree
    spot(at(1.92, 0., -4.20), at(1.25, 1.15, -3.70)),
    // Behind the reeds
    spot(at(5.00, 0., -1.15), at(5.05, 0.95, -0.62)),
    // ---- Playground
    // Behind the slide
    spot(at(14.90, 0., -4.05), at(14.90, 1.62, -3.42)),
    // Behind the tower
    spot(at(18.55, 0., -4.45), at(18.62, 1.05, -4.02)),
    // ---- Bathroom
    // In the foam of the tub
    spot(
        vec3(TUB.x, bath::NEST, TUB.y),
        vec3(TUB.x + 0.42, 0.72, TUB.y + 0.2),
    ),
    // Behind the shower curtain
    spot(vec3(5.72, 0., 5.20), vec3(5.24, 1.05, 5.62)),
    // ---- Guest toilet
    // Behind its open door, seen from the hall. The panel makes room for Leonie once
    // she comes in.
    spot(vec3(-10.85, 0., 17.50), vec3(-10.40, 1.05, 17.80)),
];
