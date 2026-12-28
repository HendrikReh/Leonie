//! Six moulds, a shovel and six treasures. The cakes stay for the next visit.
use super::{Play, SAND, SAND_HALF, SAND_TOP, in_sand};
use crate::Journey;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const MOULDS: [&str; 6] = ["Muschel", "Stern", "Herz", "Turm", "Igel", "Gugelhupf"];
pub const TREASURES: [&str; 6] = [
    "Eine Goldmünze",
    "Eine kleine Krone",
    "Ein alter Schlüssel",
    "Ein Edelstein",
    "Eine Perle in der Muschel",
    "Ein Knochen vom Dino",
];
/// Where they lie, from the middle of the sandbox
const HIDDEN: [Vec2; 6] = [
    vec2(-1.45, 0.75),
    vec2(-0.55, -0.85),
    vec2(0.25, 0.95),
    vec2(0.85, -0.55),
    vec2(1.55, 0.55),
    vec2(-0.25, 0.10),
];
/// Bowl for the treasures, on the rim of the sandbox
pub const BOWL: Vec3 = vec3(SAND.x + 1.35, 0.20, SAND.z - SAND_HALF.y - 0.28);
/// Place of the treasure `i` in the bowl
pub fn shelf(i: usize) -> Vec3 {
    BOWL + vec3((i as f32 - 2.5) * 0.21, 0.13, 0.02)
}
/// Ina's corner and the cake she bakes there
pub const CORNER: Vec3 = vec3(SAND.x - 1.45, SAND_TOP, SAND.z - 0.85);
const HERS: Vec2 = vec2(-1.02, -0.62);

const MOST: usize = 14;
pub const BAKE: u32 = 104;
pub const DIG: u32 = 76;
pub const ADORN: u32 = 34;
const APART: f32 = 0.44;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cake {
    pub mould: u8,
    /// 0 plain, then flag, shells, blossoms and candle
    pub deco: u8,
    /// From the middle of the sandbox
    pub at: Vec2,
    pub born: u64,
    /// Since when it has its decoration
    pub dressed: u64,
}
impl Cake {
    pub fn place(&self) -> Vec3 {
        SAND + vec3(self.at.x, SAND_TOP, self.at.y)
    }
}

/// What stays for the next visit
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Save {
    cakes: Vec<(u8, u8, f32, f32)>,
    found: u8,
}

#[derive(Default)]
pub struct Sandbox {
    pub cakes: Vec<Cake>,
    /// Flattened by a stomp: where, which and when
    pub crumbs: Vec<(Vec3, u64)>,
    /// 0 is the shovel, then the moulds
    pub tool: usize,
    /// Spot in front of Leonie that the light marks
    pub spot: Option<Vec2>,
    pub holes: Vec<(Vec2, u64)>,
    pub found: u8,
    pub treasure: Option<(usize, u64)>,
    pub worked: Option<(Play, u64)>,
    pub hidden_at: Option<u64>,
    pub dirty: bool,
}
impl Sandbox {
    pub fn save(&self) -> Save {
        Save {
            cakes: self
                .cakes
                .iter()
                .map(|c| (c.mould, c.deco, c.at.x, c.at.y))
                .collect(),
            found: self.found,
        }
    }
    pub fn restore(save: &Save) -> Self {
        let cakes = save
            .cakes
            .iter()
            .filter(|c| {
                (c.0 as usize) < MOULDS.len()
                    && c.1 <= 4
                    && c.2.is_finite()
                    && c.3.is_finite()
                    && vec2(c.2, c.3).abs().cmple(SAND_HALF).all()
            })
            .take(MOST)
            .map(|c| Cake {
                mould: c.0,
                deco: c.1,
                at: vec2(c.2, c.3),
                born: 0,
                dressed: 0,
            })
            .collect();
        Self {
            cakes,
            found: save.found & 0x3f,
            ..default()
        }
    }
    pub fn has(&self, treasure: usize) -> bool {
        self.found & 1 << treasure != 0
    }
    pub fn full(&self) -> bool {
        self.found == 0x3f
    }
    /// The cake in front of her
    pub fn cake(&self) -> Option<usize> {
        let spot = self.spot?;
        (0..self.cakes.len())
            .filter(|&i| self.cakes[i].at.distance(spot) < APART)
            .min_by(|&a, &b| {
                let d = |i: usize| self.cakes[i].at.distance(spot);
                d(a).total_cmp(&d(b))
            })
    }
    /// A place in the sand that glitters, because something lies below
    pub fn glints(&self) -> impl Iterator<Item = Vec3> + '_ {
        (0..HIDDEN.len())
            .filter(|&i| !self.has(i))
            .map(|i| SAND + vec3(HIDDEN[i].x, SAND_TOP + 0.03, HIDDEN[i].y))
    }
    /// One cake of every kind for the gallery
    #[cfg(feature = "playtest")]
    pub fn town(&mut self) {
        for i in 0..6 {
            let at = vec2(-1.1 + 0.52 * i as f32, 0.95 - 0.12 * (i % 2) as f32);
            self.bake(Cake {
                mould: i as u8,
                deco: (i % 5) as u8,
                at,
                born: 0,
                dressed: 0,
            });
        }
        self.found = 0b010111;
    }
    fn bake(&mut self, cake: Cake) {
        if self.cakes.len() == MOST {
            // The oldest one has become dry and falls apart.
            let old = self.cakes.remove(0);
            self.crumbs.push((old.place(), cake.born));
        }
        self.cakes.push(cake);
        self.dirty = true;
    }
}

impl Journey {
    pub fn sand_choice(&self) -> Option<Play> {
        let hands = self.friends.held.is_none();
        let sand = &self.playground.sand;
        if sand.full() && hands && self.nearby(BOWL, 1.05) {
            return Some(Play::Hide);
        }
        if !in_sand(self.feet) || !hands {
            return None;
        }
        sand.spot?;
        Some(if sand.cake().is_some() {
            Play::Adorn
        } else if sand.tool == 0 {
            Play::Dig
        } else {
            Play::Bake
        })
    }
    /// She stands in the sand and still has a friend in her arms.
    pub fn sand_full_hands(&self) -> bool {
        self.at_playground() && in_sand(self.feet) && self.friends.held.is_some()
    }

    /// The marked spot is taken by this friend.
    pub fn sand_friend(&self, toy: crate::play::Toy) -> bool {
        let spot = self.playground.sand.spot;
        self.friends.placed[toy as usize]
            .zip(spot)
            .is_none_or(|(p, spot)| p.xz().distance(SAND.xz() + spot) < 0.5)
    }

    pub fn sand_browse(&mut self, step: i32) {
        let sand = &mut self.playground.sand;
        sand.tool = (sand.tool as i32 + step).rem_euclid(MOULDS.len() as i32 + 1) as usize;
    }

    /// Follows her steps. The marked spot stays where it is while she works.
    pub(super) fn sand_settle(&mut self) {
        let working = self.play_ride().is_some();
        let (feet, yaw, tick) = (self.feet, self.yaw, self.tick);
        let inside = self.outside() && in_sand(feet);
        let sand = &mut self.playground.sand;
        sand.holes.retain(|h| tick < h.1 + 1500);
        sand.crumbs.retain(|c| tick < c.1 + 90);
        if !working {
            sand.spot = inside.then(|| {
                let ahead = feet.xz() + vec2(yaw.sin(), yaw.cos()) * 0.58 - SAND.xz();
                ahead.clamp(-SAND_HALF + 0.30, SAND_HALF - 0.30)
            });
        }
    }

    pub(super) fn sand_start(&mut self, kind: Play) {
        let sand = &mut self.playground.sand;
        sand.worked = Some((kind, self.tick));
        if let Some(spot) = sand.spot
            && kind != Play::Hide
        {
            let to = SAND.xz() + spot - self.feet.xz();
            if to.length() > 0.1 {
                self.yaw = to.x.atan2(to.y);
            }
        }
    }

    /// One tick of work in the sand, true once it is finished
    pub(super) fn sand_work(&mut self, kind: Play, age: u32) -> bool {
        let tick = self.tick;
        let sand = &mut self.playground.sand;
        let spot = sand.spot.unwrap_or_default();
        match kind {
            Play::Bake => {
                if age == 70 {
                    let mould = (sand.tool.max(1) - 1) as u8;
                    sand.bake(Cake {
                        mould,
                        deco: 0,
                        at: spot,
                        born: tick,
                        dressed: 0,
                    });
                }
                age >= BAKE
            }
            Play::Adorn => {
                if age == 16
                    && let Some(i) = sand.cake()
                {
                    let cake = &mut sand.cakes[i];
                    cake.deco = cake.deco % 4 + 1;
                    cake.dressed = tick;
                    sand.dirty = true;
                }
                age >= ADORN
            }
            Play::Dig => {
                if age == 40 {
                    sand.holes.push((spot, tick));
                    let near = (0..HIDDEN.len())
                        .filter(|&i| !sand.has(i) && HIDDEN[i].distance(spot) < 0.62)
                        .min_by(|&a, &b| {
                            HIDDEN[a]
                                .distance(spot)
                                .total_cmp(&HIDDEN[b].distance(spot))
                        });
                    if let Some(i) = near {
                        sand.found |= 1 << i;
                        sand.treasure = Some((i, tick));
                        sand.dirty = true;
                    }
                }
                age >= DIG
            }
            _ => {
                if age == 20 {
                    sand.found = 0;
                    sand.treasure = None;
                    sand.hidden_at = Some(tick);
                    sand.dirty = true;
                }
                age >= 40
            }
        }
    }

    /// A stomp in the sand makes a pancake of everything around.
    pub fn sand_flatten(&mut self) {
        if !in_sand(self.feet) || !self.at_playground() {
            return;
        }
        let (at, tick) = (self.feet.xz() - SAND.xz(), self.tick);
        let sand = &mut self.playground.sand;
        let mut flat = vec![];
        sand.cakes.retain(|c| {
            let near = c.at.distance(at) < 1.05;
            if near {
                flat.push((c.place(), tick));
            }
            !near
        });
        sand.dirty |= !flat.is_empty();
        sand.crumbs.extend(flat);
    }

    /// After a while in her corner Ina has a cake of her own.
    pub(super) fn ina_bakes(&mut self, age: u64) {
        let tick = self.tick;
        let sand = &mut self.playground.sand;
        if age == 620 && sand.cakes.iter().all(|c| c.at.distance(HERS) > APART) {
            sand.bake(Cake {
                mould: 4,
                deco: 3,
                at: HERS,
                born: tick,
                dressed: tick,
            });
        }
    }
}

/// 1 in the sand, 0 a step beside it
pub fn near(p: Vec3) -> f32 {
    let out = ((p.xz() - SAND.xz()).abs() - SAND_HALF)
        .max(Vec2::ZERO)
        .length();
    crate::heart::ease(0.9 - out, 0., 0.9)
}

/// Where the mould is while she bakes: height above the sand and its turn
pub fn mould_way(age: f32) -> (f32, f32) {
    let f = |a: f32, b: f32| crate::heart::ease(age, a, b);
    let up = 0.34 * (1. - f(22., 44.)) + 0.50 * f(74., BAKE as f32);
    let tap = 0.05 * ((age - 48.) / 9. * PI).sin().max(0.) * window(age, 48., 66.);
    (up + tap, PI * (1. - f(16., 40.)))
}
fn window(x: f32, a: f32, b: f32) -> f32 {
    f32::from(x >= a && x <= b)
}
