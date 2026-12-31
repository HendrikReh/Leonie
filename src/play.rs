//! The plush friends and the wooden cat. The parts to build with live in bricks.rs.
use crate::bricks::{Bricks, CHEST};
use crate::movement::{BED, DEN, EDGE, EXIT, LADDER, SLIDE, TENT};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toy {
    Ina,
    Bird,
    Bunny,
    Doll,
    Cap,
    Panda,
    Bear,
    GreyBunny,
    Cub,
    Orange,
    Chick,
    Cat,
}

impl Toy {
    // Follow the pile from the basket on the left around to the pink cat.
    pub const ALL: [Self; 12] = [
        Self::Ina,
        Self::Bird,
        Self::Bunny,
        Self::Doll,
        Self::Cap,
        Self::Panda,
        Self::Bear,
        Self::GreyBunny,
        Self::Cub,
        Self::Orange,
        Self::Chick,
        Self::Cat,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Ina => "Ina",
            Self::Bird => "Vögelchen",
            Self::Bunny => "Häschen",
            Self::Doll => "Puppe",
            Self::Cap => "Bär mit Mütze",
            Self::Panda => "Panda",
            Self::Bear => "Teddy",
            Self::GreyBunny => "Grauer Hase",
            Self::Cub => "Weißer Tiger",
            Self::Orange => "Oranger Freund",
            Self::Chick => "Küken",
            Self::Cat => "Rosa Katze",
        }
    }

    /// Node in art/freunde/build.py. Ina has a file of her own.
    pub fn model(self) -> &'static str {
        match self {
            Self::Ina => "Ina",
            Self::Bird => "Bird",
            Self::Bunny => "Bunny",
            Self::Doll => "Doll",
            Self::Cap => "Cap",
            Self::Panda => "Panda",
            Self::Bear => "Bear",
            Self::GreyBunny => "GreyBunny",
            Self::Cub => "Cub",
            Self::Orange => "Orange",
            Self::Chick => "Chick",
            Self::Cat => "Cat",
        }
    }

    // Most toy meshes have their pivot at their feet. Ina's is at her scarf.
    pub fn centre(self) -> f32 {
        match self {
            Self::Ina => 0.,
            Self::Bird => 0.24,
            Self::Chick | Self::Cat => 0.34,
            _ => 0.50,
        }
    }

    /// Where it sits on Leonie's back while she crawls, measured from her feet,
    /// and how far it leans back. The toys are made to sit, only Ina has to bend
    /// her legs for it. The two round ones keep clear of the brim of the hat.
    pub fn saddle(self) -> (Vec3, f32) {
        match self {
            Self::Ina => (Vec3::new(0., 0.43, 0.01), 0.05),
            Self::Chick | Self::Cat => (Vec3::new(0., 0.39, -0.12), 0.17),
            _ => (Vec3::new(0., 0.39, -0.05), 0.05),
        }
    }
}

#[derive(Default)]
pub struct Friends {
    pub awake: bool,
    pub held: Option<Toy>,
    selected: Option<Toy>,
    // None means the original place in the tent. Never duplicate a toy when carried.
    pub placed: [Option<Vec3>; Toy::ALL.len()],
    /// Where a friend fell from when a building came down, and when
    pub fell: [Option<(Vec3, u64)>; Toy::ALL.len()],
}

impl Friends {
    fn reachable(&self, toy: Toy, feet: Vec3) -> bool {
        if self.held.is_some() || (self.awake && toy == Toy::Ina) {
            return false;
        }
        match self.placed[toy as usize] {
            Some(p) => (feet.y - p.y).abs() < 0.95 && feet.xz().distance(p.xz()) <= 1.24,
            None => feet.xz().distance(TENT.xz()) < 1.78,
        }
    }

    pub fn enter_tent(&mut self) {
        self.selected = None;
    }

    pub fn choice(&self, feet: Vec3) -> Option<Toy> {
        self.target(feet, None, 0)
    }
    /// Filter before choosing the nearest or selected friend, and use
    /// exactly the same candidates for cycling.
    pub(crate) fn target(&self, feet: Vec3, marker: Option<Vec2>, direction: i32) -> Option<Toy> {
        let eligible = |t: Toy| {
            self.reachable(t, feet)
                && marker.is_none_or(|spot| {
                    self.placed[t as usize].is_some_and(|p| p.xz().distance(spot) < 0.5)
                })
        };
        let current = self.selected.filter(|&t| eligible(t)).or_else(|| {
            // All toys at home tie at distance zero. Start at the end of the
            // pile (pink cat), so one forward step wraps around to Ina.
            Toy::ALL
                .into_iter()
                .rev()
                .filter(|&t| eligible(t))
                .min_by(|a, b| {
                    let distance =
                        |t: Toy| self.placed[t as usize].map_or(0., |p| feet.distance_squared(p));
                    distance(*a).total_cmp(&distance(*b))
                })
        })?;
        if direction == 0 {
            return Some(current);
        }
        let count = Toy::ALL.len() as i32;
        (1..count)
            .map(|offset| (current as i32 + direction * offset).rem_euclid(count))
            .map(|i| Toy::ALL[i as usize])
            .find(|&toy| eligible(toy))
    }

    pub(crate) fn cycle_at(&mut self, feet: Vec3, marker: Option<Vec2>, direction: i32) {
        if let Some(toy) = self.target(feet, marker, direction) {
            self.selected = Some(toy);
        }
    }
    #[cfg(test)]
    pub fn next_choice(&self, feet: Vec3, direction: i32) -> Option<Toy> {
        self.target(feet, None, direction)
    }
    #[cfg(test)]
    pub fn cycle(&mut self, feet: Vec3, direction: i32) {
        self.cycle_at(feet, None, direction)
    }

    pub fn pickup(&mut self, toy: Toy) {
        self.held = Some(toy);
        self.placed[toy as usize] = None;
        self.selected = None;
    }

    /// Falls to a new place on the floor.
    pub fn drop_to(&mut self, toy: usize, to: Vec3, tick: u64) {
        self.fell[toy] = self.placed[toy].map(|from| (from, tick));
        self.placed[toy] = Some(to);
    }

    pub fn put_down(&mut self, feet: Vec3, yaw: f32, cat: Vec2, bricks: &Bricks) {
        let Some(toy) = self.held.take() else { return };
        self.fell[toy as usize] = None;
        let apart = |spot: Vec3, placed: &[Option<Vec3>]| {
            placed.iter().flatten().all(|q| spot.distance(*q) > 0.66)
        };
        // A building right in front of her offers the best seat.
        if !crate::garden::outdoors(feet) {
            let seat = [0.55, 0.75, 0.95].into_iter().find_map(|r| {
                let p = feet.xz() + Vec2::new(yaw.sin(), yaw.cos()) * r;
                bricks
                    .seat(p, feet.y)
                    .filter(|s| apart(*s, &self.placed) && s.distance(feet) > 0.3)
            });
            if let Some(spot) = seat {
                self.placed[toy as usize] = Some(spot);
                self.selected = Some(toy);
                return;
            }
        }
        let on_bed = feet.y >= BED - 0.1 && crate::movement::over_mattress(feet);
        let in_den = !crate::garden::outdoors(feet)
            && feet.y < 0.25
            && ((feet.x - DEN).abs() < 2.3 && feet.z < EDGE
                || (feet.x - DEN).abs() < 0.73 && feet.z < EDGE + 0.52);
        // Two rows fit the whole collection. Use the closest free spot in front,
        // then search the whole surface instead of sending a friend back to the tent.
        if on_bed || in_den {
            let ideal = feet.xz() + Vec2::new(yaw.sin(), yaw.cos()) * 0.73;
            let spot = (0..12)
                .map(|i| {
                    let x = DEN + (i % 6) as f32 * 0.69 - 1.725;
                    let z = if on_bed { -3.36 } else { -3.48 } + (i / 6) as f32 * 0.86;
                    Vec3::new(x, if on_bed { BED } else { 0.07 }, z)
                })
                .filter(|p| self.placed.iter().flatten().all(|q| q.distance(*p) > 0.65))
                .filter(|p| bricks.leaves(*p))
                .min_by(|a, b| {
                    let score = |p: &Vec3| {
                        p.xz().distance_squared(ideal)
                            + if p.xz().distance(feet.xz()) < 0.4 {
                                1.0
                            } else {
                                0.
                            }
                    };
                    score(a).total_cmp(&score(b))
                });
            if let Some(p) = spot {
                self.placed[toy as usize] = Some(p);
                self.selected = Some(toy);
            } else {
                self.held = Some(toy);
            }
            return;
        }
        let mut place = None;
        if feet.xz().distance(TENT.xz()) >= 1.78 {
            for turn in [0, 1, -1, 2, -2, 3, -3, 4] {
                let a = yaw + turn as f32 * std::f32::consts::FRAC_PI_4;
                let p = feet.xz() + Vec2::new(a.sin(), a.cos()) * 0.76;
                let y = if feet.x > crate::portal::CENTER.x - 7. {
                    if p.distance(crate::portal::CENTER.xz()) > 5.6
                        || p.distance(crate::portal::TREE.xz()) < 1.23
                        || p.distance(crate::portal::BACK.xz()) < 1.3
                        || p.y < -2.8
                    {
                        continue;
                    }
                    0.04
                } else if crate::garden::outdoors(feet) {
                    if !crate::garden::drop_spot(p) {
                        continue;
                    }
                    0.04 + crate::garden::floor(vec3(p.x, 0., p.y))
                } else if crate::home::apartment(feet.xz()) {
                    let Some(height) = crate::home::drop_height(p, feet.y) else {
                        continue;
                    };
                    height
                } else {
                    if feet.y > 0.95 || !open_floor(p) || p.distance(cat) < 0.63 {
                        continue;
                    }
                    0.05
                };
                let spot = Vec3::new(p.x, y, p.y);
                if apart(spot, &self.placed) && bricks.leaves(spot) {
                    place = Some(spot);
                    break;
                }
            }
        }
        if place.is_none() && (crate::home::apartment(feet.xz()) || crate::playground::area(feet)) {
            self.held = Some(toy);
            return;
        }
        self.placed[toy as usize] = place;
        self.selected = Some(toy);
    }
}

pub const CAT_HOME: Vec2 = Vec2::new(-1.10, -1.51);

// Nothing here blocks a route. Reserve space around the slide, tent, ladder and chest.
pub fn open_floor(p: Vec2) -> bool {
    if crate::home::apartment(p) {
        return crate::home::drop_height(p, 0.).is_some_and(|y| y < 0.1);
    }
    p.x.abs() <= 5.86
        && p.y.abs() <= 3.88
        && !(p.x < -1.15 && p.y < EDGE + 0.35)
        && !((p.x - SLIDE).abs() < 0.99 && p.y < 2.45)
        && !((p.x - LADDER).abs() < 0.76 && p.y < -0.5)
        && p.distance(TENT.xz()) >= 2.10
        && p.distance(EXIT.xz()) >= 1.05
        && p.distance(CHEST.xz()) >= 1.8
}

/// The wooden cat rolls away when Leonie walks against it.
pub struct WoodCat {
    pub position: Vec2,
    pub previous: Vec2,
    pub last_push: Option<(u64, Vec2)>,
}

impl Default for WoodCat {
    fn default() -> Self {
        Self {
            position: CAT_HOME,
            previous: CAT_HOME,
            last_push: None,
        }
    }
}

impl WoodCat {
    pub fn push(&mut self, from: Vec3, to: Vec3, tick: u64, toys: &Friends, bricks: &Bricks) {
        let movement = to.xz() - from.xz();
        if to.y > 0.22 || movement.length_squared() < 1e-8 {
            return;
        }
        let delta = self.position - from.xz();
        // Her arms touch the slim figure at this distance.
        if delta.length() > 0.46 || delta.dot(movement) <= 0. {
            return;
        }
        let normal = delta.normalize_or_zero();
        let shift = normal * movement.dot(normal);
        // Slide along boundaries. Leave the player free to walk around a cornered cat.
        for step in [shift, Vec2::new(shift.x, 0.), Vec2::new(0., shift.y)] {
            let next = self.position + step;
            if step.length_squared() > 1e-8
                && open_floor(next)
                && !bricks.blocks(next, 0.3)
                && toys
                    .placed
                    .iter()
                    .flatten()
                    .all(|q| q.y >= 0.5 || q.xz().distance(next) >= 0.60)
            {
                self.position = next;
                self.last_push = Some((tick, step.normalize()));
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twelve_friends_fit_on_either_surface_even_from_the_entrance() {
        for feet in [Vec3::new(DEN, BED, -2.), Vec3::new(DEN, 0.01, -1.43)] {
            let mut f = Friends::default();
            for id in Toy::ALL {
                f.pickup(id);
                f.put_down(feet, 0., CAT_HOME, &default());
            }
            for id in Toy::ALL {
                let p = f.placed[id as usize].unwrap();
                assert!((feet.y - p.y).abs() < 0.1);
                assert!(f.reachable(id, p));
                assert_eq!(
                    f.placed
                        .iter()
                        .flatten()
                        .filter(|q| q.distance(p) < 0.65)
                        .count(),
                    1
                );
            }
        }
    }
    #[test]
    fn the_cat_responds_to_contact_only_and_stays_accessible() {
        let friends = Friends::default();
        let bricks = Bricks::default();
        let mut cat = WoodCat::default();
        let start = Vec3::new(CAT_HOME.x, 0., CAT_HOME.y - 0.4);
        cat.push(start, start - Vec3::Z * 0.05, 0, &friends, &bricks);
        let above = start + Vec3::Y;
        cat.push(above, above + Vec3::Z * 0.05, 1, &friends, &bricks);
        assert_eq!(cat.position, CAT_HOME);
        cat.push(start, start + Vec3::Z * 0.05, 2, &friends, &bricks);
        assert!(cat.position.y > CAT_HOME.y);
        for tick in 3..180 {
            let p = cat.position;
            let from = Vec3::new(p.x - 0.1, 0., p.y + 0.38);
            cat.push(
                from,
                from - Vec3::new(-0.02, 0., 0.05),
                tick,
                &friends,
                &bricks,
            );
            assert!(open_floor(cat.position));
            assert!(!bricks.blocks(cat.position, 0.3));
        }
    }
    #[test]
    fn placement_is_reversible_and_never_stacks_two_friends() {
        let mut f = Friends::default();
        let bricks = Bricks::default();
        for id in [Toy::Doll, Toy::Bear] {
            f.pickup(id);
            f.put_down(Vec3::Z, 0., CAT_HOME, &bricks);
        }
        assert!(f.next_choice(Vec3::Z, 1).is_some());
        let p = f.placed[Toy::Doll as usize].unwrap();
        assert!(p.distance(f.placed[Toy::Bear as usize].unwrap()) > 0.66);
        assert_eq!(f.choice(Vec3::Z), Some(Toy::Bear));
        f.cycle(Vec3::Z, -1);
        assert_eq!(f.choice(Vec3::Z), Some(Toy::Doll));
        f.pickup(Toy::Doll);
        f.put_down(TENT, 0., CAT_HOME, &bricks);
        assert_eq!(f.choice(Vec3::Z), Some(Toy::Bear));
        assert_eq!(f.next_choice(Vec3::Z, 1), None);
    }
}
