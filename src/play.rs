//! The objects Leonie can rearrange. Their positions belong to this visit to the room.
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
}

#[derive(Default)]
pub struct Friends {
    pub awake: bool,
    pub held: Option<Toy>,
    selected: Option<Toy>,
    // None means the original place in the tent. Never duplicate a toy when carried.
    pub placed: [Option<Vec3>; Toy::ALL.len()],
}

impl Friends {
    fn reachable(&self, toy: Toy, feet: Vec3) -> bool {
        if self.held.is_some() || (self.awake && toy == Toy::Ina) {
            return false;
        }
        match self.placed[toy as usize] {
            Some(p) => (feet.y - p.y).abs() < 0.55 && feet.xz().distance(p.xz()) <= 1.24,
            None => feet.xz().distance(TENT.xz()) < 1.78,
        }
    }

    pub fn enter_tent(&mut self) {
        self.selected = None;
    }

    pub fn choice(&self, feet: Vec3) -> Option<Toy> {
        self.selected
            .filter(|&t| self.reachable(t, feet))
            .or_else(|| {
                // All toys at home tie at distance zero. Start at the end of the
                // pile (pink cat), so one forward step wraps around to Ina.
                Toy::ALL
                    .into_iter()
                    .rev()
                    .filter(|&t| self.reachable(t, feet))
                    .min_by(|a, b| {
                        let distance = |t: Toy| {
                            self.placed[t as usize].map_or(0., |p| feet.distance_squared(p))
                        };
                        distance(*a).total_cmp(&distance(*b))
                    })
            })
    }

    pub fn next_choice(&self, feet: Vec3, direction: i32) -> Option<Toy> {
        let current = self.choice(feet)?;
        let count = Toy::ALL.len() as i32;
        (1..count)
            .map(|offset| (current as i32 + direction * offset).rem_euclid(count))
            .map(|i| Toy::ALL[i as usize])
            .find(|&toy| self.reachable(toy, feet))
    }

    pub fn cycle(&mut self, feet: Vec3, direction: i32) {
        if let Some(toy) = self.next_choice(feet, direction) {
            self.selected = Some(toy);
        }
    }

    pub fn pickup(&mut self, toy: Toy) {
        self.held = Some(toy);
        self.placed[toy as usize] = None;
        self.selected = None;
    }

    pub fn put_down(&mut self, feet: Vec3, yaw: f32, props: &Props) {
        let Some(toy) = self.held.take() else { return };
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
                    0.04
                } else if crate::home::apartment(feet.xz()) {
                    let Some(height) = crate::home::drop_height(p, feet.y) else {
                        continue;
                    };
                    height
                } else {
                    if feet.y > 0.35
                        || !open_floor(p)
                        || props.positions.iter().any(|q| p.distance(*q) < 0.63)
                    {
                        continue;
                    }
                    0.05
                };
                let spot = Vec3::new(p.x, y, p.y);
                if self
                    .placed
                    .iter()
                    .flatten()
                    .all(|q| spot.distance(*q) > 0.66)
                {
                    place = Some(spot);
                    break;
                }
            }
        }
        if place.is_none() && crate::home::apartment(feet.xz()) {
            self.held = Some(toy);
            return;
        }
        self.placed[toy as usize] = place;
        self.selected = Some(toy);
    }
}

pub const CAT: usize = 0;
pub const HOMES: [Vec2; 5] = [
    Vec2::new(-1.10, -1.51),
    Vec2::new(3.94, 2.67),
    Vec2::new(4.5, 2.95),
    Vec2::new(4.15, 2.22),
    Vec2::new(-3.95, 2.5),
];

// Soft props never block a route. Reserve space around the slide, tent and ladder.
fn open_floor(p: Vec2) -> bool {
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
}

pub struct Props {
    pub positions: [Vec2; HOMES.len()],
    pub previous: [Vec2; HOMES.len()],
    pub carried: Option<usize>,
    pub levels: [u8; HOMES.len()],
    pub last_push: [Option<(u64, Vec2)>; HOMES.len()],
}

impl Default for Props {
    fn default() -> Self {
        Self {
            positions: HOMES,
            previous: HOMES,
            carried: None,
            levels: default(),
            last_push: [None; HOMES.len()],
        }
    }
}

impl Props {
    pub fn top(&self, feet: Vec3) -> Option<usize> {
        if feet.y > 0.22 {
            return None;
        }
        (1..HOMES.len())
            .filter(|&i| Some(i) != self.carried && feet.xz().distance(self.positions[i]) < 1.1)
            .min_by(|&a, &b| {
                let d = |i: usize| feet.xz().distance_squared(self.positions[i]);
                d(a).total_cmp(&d(b))
                    .then(self.levels[b].cmp(&self.levels[a]))
            })
    }
    pub fn lift(&mut self, i: usize) {
        self.carried = Some(i);
        self.last_push[i] = None;
    }
    pub fn stack(&mut self, base: usize) {
        if let Some(i) = self.carried.take() {
            self.levels[i] = self.levels[base] + 1;
            self.positions[i] = self.positions[base];
            self.previous[i] = self.positions[i];
        }
    }
    pub fn lower(&mut self, feet: Vec3, yaw: f32, toys: &Friends) {
        let Some(i) = self.carried else { return };
        if feet.y > 0.22 {
            return;
        }
        for r in [0.72, 1.08, 1.45] {
            for turn in [0, 1, -1, 2, -2, 3, -3, 4] {
                let a = yaw + turn as f32 * std::f32::consts::FRAC_PI_4;
                let p = feet.xz() + Vec2::new(a.sin(), a.cos()) * r;
                if open_floor(p)
                    && self
                        .positions
                        .iter()
                        .enumerate()
                        .all(|(j, q)| i == j || p.distance(*q) > 0.5)
                    && toys
                        .placed
                        .iter()
                        .flatten()
                        .all(|q| q.y > 0.5 || q.xz().distance(p) > 0.6)
                {
                    self.positions[i] = p;
                    self.previous[i] = p;
                    self.levels[i] = 0;
                    self.carried = None;
                    return;
                }
            }
        }
    }

    pub fn push(&mut self, from: Vec3, to: Vec3, tick: u64, toys: &Friends) {
        let movement = to.xz() - from.xz();
        if to.y > 0.22 || movement.length_squared() < 1e-8 {
            return;
        }
        for i in 0..HOMES.len() {
            if self.carried == Some(i) || self.levels[i] > 0 {
                continue;
            }
            let p = self.positions[i];
            let delta = p - from.xz();
            let radius = if i == CAT { 0.58 } else { 0.48 };
            if delta.length() > radius || delta.dot(movement) <= 0. {
                continue;
            }
            let normal = delta.normalize_or_zero();
            let shift = normal * movement.dot(normal);
            // Slide along boundaries. Leave the player free to walk around a cornered object.
            for step in [shift, Vec2::new(shift.x, 0.), Vec2::new(0., shift.y)] {
                if step.length_squared() > 1e-8 && self.shift_group(i, step, tick, toys) {
                    break;
                }
            }
        }
    }

    // Work out the complete chain before moving anything. A blocked end leaves
    // the whole group where it was, so a row of blocks cannot collapse together.
    fn shift_group(&mut self, first: usize, step: Vec2, tick: u64, toys: &Friends) -> bool {
        let mut moving = [false; HOMES.len()];
        moving[first] = true;
        loop {
            let mut grew = false;
            for (i, p) in self.positions.iter().enumerate() {
                if !moving[i] {
                    continue;
                }
                let next = *p + step;
                if !open_floor(next)
                    || self.last_push[i].is_some_and(|(t, _)| t == tick)
                    || toys
                        .placed
                        .iter()
                        .flatten()
                        .any(|q| q.y < 0.5 && q.xz().distance(next) < 0.60)
                {
                    return false;
                }
                for (j, q) in self.positions.iter().enumerate() {
                    if !moving[j] && self.carried != Some(j) && (p == q || next.distance(*q) < 0.46)
                    {
                        moving[j] = true;
                        grew = true;
                    }
                }
            }
            if !grew {
                break;
            }
        }
        for (i, move_it) in moving.into_iter().enumerate() {
            if move_it {
                self.positions[i] += step;
                self.last_push[i] = Some((tick, step.normalize()));
            }
        }
        true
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
                f.put_down(feet, 0., &Props::default());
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
    fn tower_keeps_its_order_when_pushed_and_can_be_taken_apart() {
        let mut p = Props::default();
        let toys = Friends::default();
        for i in 2..=4 {
            p.lift(i);
            p.stack(i - 1);
        }
        let start = Vec3::new(HOMES[1].x, 0., HOMES[1].y - 0.4);
        p.push(start, start + Vec3::Z * 0.05, 1, &toys);
        assert!(p.positions[1].y > HOMES[1].y);
        assert!(p.positions[1..].iter().all(|q| *q == p.positions[1]));
        for i in (2..=4).rev() {
            assert_eq!(p.top(start), Some(i));
            p.lift(i);
            p.lower(start, 0., &toys);
            assert!(p.carried.is_none());
            assert_eq!(p.levels[i], 0);
        }
    }
    #[test]
    fn cat_and_blocks_respond_to_contact_only_and_stay_accessible() {
        let friends = Friends::default();
        for (i, home) in HOMES.iter().copied().enumerate() {
            let mut props = Props::default();
            let start = Vec3::new(home.x, 0., home.y - 0.4);
            props.push(start, start - Vec3::Z * 0.05, 0, &friends);
            props.push(
                start + Vec3::Y,
                start + Vec3::Y + Vec3::Z * 0.05,
                1,
                &friends,
            );
            assert_eq!(props.positions[i], home);
            props.push(start, start + Vec3::Z * 0.05, 2, &friends);
            assert!(props.positions[i].y > home.y);
            for tick in 3..180 {
                let p = props.positions[i];
                let from = Vec3::new(p.x, 0., p.y + 0.38);
                props.push(from, from - Vec3::Z * 0.05, tick, &friends);
                assert!(open_floor(props.positions[i]));
                assert!(
                    props
                        .positions
                        .iter()
                        .enumerate()
                        .all(|(j, q)| i == j || props.positions[i].distance(*q) >= 0.46)
                );
            }
        }
    }
    #[test]
    fn placement_is_reversible_and_never_stacks_two_friends() {
        let mut f = Friends::default();
        let props = Props::default();
        for id in [Toy::Doll, Toy::Bear] {
            f.pickup(id);
            f.put_down(Vec3::Z, 0., &props);
        }
        assert!(f.next_choice(Vec3::Z, 1).is_some());
        let p = f.placed[Toy::Doll as usize].unwrap();
        assert!(p.distance(f.placed[Toy::Bear as usize].unwrap()) > 0.66);
        assert_eq!(f.choice(Vec3::Z), Some(Toy::Bear));
        f.cycle(Vec3::Z, -1);
        assert_eq!(f.choice(Vec3::Z), Some(Toy::Doll));
        f.pickup(Toy::Doll);
        f.put_down(TENT, 0., &props);
        assert_eq!(f.choice(Vec3::Z), Some(Toy::Bear));
        assert_eq!(f.next_choice(Vec3::Z, 1), None);
    }
}
