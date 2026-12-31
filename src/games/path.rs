//! Where Ina can run. One coarse map per area, measured from the same solid bodies
//! that stop Leonie, so both of them always have the same ways.
use super::rooms::{Room, heart_door};
use crate::{
    Journey,
    bath::{self, TUB},
    bricks::{CHEST, CHEST_TURN},
    enchantment::BUNNIES,
    garden::{self, at},
    home::{Door, Home, PIECES},
    lumies::BUBBLE,
    playground::{self, SAND, SAND_HALF, SWING},
};
use avian3d::prelude::{Collider, SimpleCollider};
use bevy::prelude::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    sync::OnceLock,
};

const CELL: f32 = 0.25;
/// Free space around the middle of whoever walks there
const GIRTH: f32 = 0.27;

/// How far a round leads
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Area {
    /// The whole house together with the garden and the playground. Doors are ways,
    /// whether they stand open or not.
    Everywhere,
    /// Only outside
    Garden,
}

impl Area {
    /// Whether Leonie is on this ground
    pub fn holds(self, game: &Journey) -> bool {
        !game.away()
            && game.passage.start().is_none()
            && (self == Self::Everywhere || game.outside())
    }

    fn within(self, p: Vec2) -> bool {
        match self {
            Self::Everywhere => Home::unlocked().contains(p) || heart_door(p),
            Self::Garden => garden::outdoors(p.extend(0.).xzy()) && Home::default().contains(p),
        }
    }

    fn solids(self) -> Vec<Solid> {
        let block = |(at, size): (Vec3, Vec3)| {
            Solid::new(
                Collider::cuboid(size.x, size.y, size.z),
                Transform::from_translation(at),
            )
        };
        let mut all: Vec<_> = playground::show::solids()
            .into_iter()
            .map(|(body, place)| Solid::new(body, place))
            .collect();
        all.extend(
            [
                (garden::TREE, vec3(1.63, 5.4, 1.52)),
                (garden::SHED, vec3(3.12, 4.9, 2.35)),
                (at(-6.12, 0.33, 2.), vec3(3.22, 0.66, 0.72)),
            ]
            .map(block),
        );
        if self == Self::Garden {
            return all;
        }
        all.extend(crate::room::tent().into_iter().map(block));
        all.extend(crate::room::loft().map(|(at, size, turn)| {
            Solid::new(
                Collider::cuboid(size.x, size.y, size.z),
                Transform::from_translation(at).with_rotation(turn),
            )
        }));
        all.push(Solid::new(
            Collider::cuboid(1.34, 0.96, 0.84),
            Transform::from_translation(CHEST + Vec3::Y * 0.48)
                .with_rotation(Quat::from_rotation_y(CHEST_TURN)),
        ));
        // Whoever hides in the tub climbs over its edge.
        let around = PIECES.iter().filter(|p| p.at != TUB);
        all.extend(around.map(|p| {
            block((
                vec3(p.at.x, p.height * 0.5, p.at.y),
                vec3(p.size.x, p.height, p.size.y),
            ))
        }));
        // The open door of the guest toilet, because somebody can stand behind it
        let leaf = Door::Guest.center() + vec2(1., 1.);
        all.push(block((
            vec3(leaf.x, 1.45, leaf.y),
            vec3(Door::Guest.width(), 2.9, 0.08),
        )));
        all
    }

    /// Nobody stumbles there, but the way around it looks better: middle, half
    /// size and how many steps one step counts.
    fn detours(self) -> Vec<(Vec2, Vec2, u8)> {
        let spot = |p: Vec3, r: f32, n| (p.xz(), Vec2::splat(r), n);
        let mut all = vec![
            (garden::POND.xz(), vec2(2.1, 1.6), 9),
            (garden::CARROT.xz(), vec2(1.35, 0.85), 6),
            (garden::PICNIC.xz(), vec2(1.5, 1.2), 3),
            (SAND.xz(), SAND_HALF + 0.2, 3),
            (SWING.xz(), vec2(1.7, 1.7), 5),
            (at(0., 0., -2.9).xz(), vec2(1.7, 0.7), 4),
            spot(garden::LUNA, 0.75, 9),
            spot(BUNNIES, 0.95, 9),
            spot(BUBBLE, 0.5, 9),
        ];
        all.extend(garden::CAPS.map(|c| spot(c, 1.05, 6)));
        if self == Self::Everywhere {
            // The chairs between the table and the kitchen
            all.push((vec2(-12., 6.76), vec2(1.2, 0.38), 6));
        }
        all
    }
}

/// Something that stands in the way, with the box around it
struct Solid {
    body: Collider,
    place: Transform,
    low: Vec3,
    high: Vec3,
}
impl Solid {
    fn new(body: Collider, place: Transform) -> Self {
        let around = body.aabb(place.translation, place.rotation, 0.);
        Self {
            body,
            place,
            low: around.min,
            high: around.max,
        }
    }
    fn within(&self, p: Vec3, reach: f32) -> bool {
        // Most of them are far away.
        p.cmpge(self.low - reach).all()
            && p.cmple(self.high + reach).all()
            && self
                .body
                .distance_to_point(self.place.translation, self.place.rotation, p, true)
                < reach
    }
}

/// Walls between these parts of the house sink or are never in the picture, so
/// furniture only hides somebody in the same part.
fn part(p: Vec2) -> u8 {
    match Room::of(p) {
        Room::Bedroom => 0,
        Room::Hall | Room::Lounge | Room::Kitchen => 1,
        Room::Pantry | Room::Entry => 2,
        Room::Garden | Room::Playground => 3,
        Room::Parents => 4,
        Room::Bath => 5,
        Room::Guest => 6,
    }
}

/// The part of an area that never changes
pub struct Map {
    low: Vec2,
    size: IVec2,
    /// 0 is closed, 1 a free floor, more a detour
    price: Vec<u8>,
    /// Something here is higher than a child and hides her from the camera.
    tall: Vec<bool>,
}

impl Map {
    pub fn of(area: Area) -> &'static Self {
        static MAPS: [OnceLock<Map>; 2] = [const { OnceLock::new() }; 2];
        MAPS[area as usize].get_or_init(|| Self::measure(area))
    }

    fn measure(area: Area) -> Self {
        let (low, high) = match area {
            // The same grid as in the garden, so both maps agree there
            Area::Everywhere => (at(-9.5, 0., -5.).xz(), vec2(at(22., 0., 0.).x, 19.5)),
            Area::Garden => (at(-9., 0., -5.).xz(), at(22., 0., 7.75).xz()),
        };
        let size = ((high - low) / CELL).ceil().as_ivec2();
        let solids = area.solids();
        let detours = area.detours();
        let mut map = Self {
            low,
            size,
            price: vec![],
            tall: vec![],
        };
        let near = |p: Vec2, height: f32, reach: f32| {
            let p = vec3(p.x, height, p.y);
            solids.iter().any(|s| s.within(p, reach))
        };
        for n in 0..size.x * size.y {
            let p = map.middle(ivec2(n % size.x, n / size.x));
            let free = area.within(p) && ![0.3, 0.65, 1.].iter().any(|h| near(p, *h, GIRTH));
            let slow = detours
                .iter()
                .filter(|(c, half, _)| ((p - c) / half).length() < 1.)
                .map(|d| d.2)
                .chain(bath::over(p, GIRTH).then_some(12))
                .max();
            map.price.push(if free { slow.unwrap_or(1) } else { 0 });
            map.tall.push(near(p, 1.25, 0.2));
        }
        map
    }

    fn middle(&self, cell: IVec2) -> Vec2 {
        self.low + (cell.as_vec2() + 0.5) * CELL
    }
    fn cell(&self, p: Vec2) -> IVec2 {
        ((p - self.low) / CELL).floor().as_ivec2()
    }
    fn index(&self, c: IVec2) -> Option<usize> {
        (c.cmpge(IVec2::ZERO).all() && c.cmplt(self.size).all())
            .then(|| (c.y * self.size.x + c.x) as usize)
    }
    fn price(&self, c: IVec2) -> u8 {
        self.index(c).map_or(0, |i| self.price[i])
    }
}

/// The map together with everything that children move around
pub struct Ground<'a> {
    map: &'static Map,
    game: &'a Journey,
}

impl<'a> Ground<'a> {
    pub fn new(area: Area, game: &'a Journey) -> Self {
        Self {
            map: Map::of(area),
            game,
        }
    }

    fn cost(&self, c: IVec2) -> u8 {
        let price = self.map.price(c);
        let p = self.map.middle(c);
        // Nothing is put down in the way outside.
        if price == 0 || garden::outdoors(p.extend(0.).xzy()) {
            return price;
        }
        let cat = p.distance(self.game.cat.position) < 0.45;
        let toy = self
            .game
            .friends
            .placed
            .iter()
            .flatten()
            .any(|q| q.y < 0.5 && q.xz().distance(p) < 0.42);
        if self.game.bricks.blocks(p, 0.24) {
            0
        } else if cat || toy {
            8
        } else {
            price
        }
    }
    pub fn free(&self, p: Vec2) -> bool {
        self.cost(self.map.cell(p)) > 0
    }
    /// Free floor without any detour
    pub fn flat(&self, p: Vec2) -> bool {
        self.toll(p) == 1
    }
    /// How much a step costs here
    pub fn toll(&self, p: Vec2) -> u8 {
        self.cost(self.map.cell(p))
    }
    /// The free place next to `p`
    pub fn nearest(&self, p: Vec2) -> Option<Vec2> {
        let home = self.map.cell(p);
        if self.cost(home) > 0 {
            return Some(p);
        }
        (1..9).find_map(|r: i32| {
            let ring = (-r..=r).flat_map(|x| (-r..=r).map(move |y| ivec2(x, y)));
            ring.filter(|d| d.abs().max_element() == r)
                .map(|d| home + d)
                .filter(|c| self.cost(*c) > 0)
                .map(|c| self.map.middle(c))
                .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        })
    }
    /// A straight walk without anything in between
    pub fn clear(&self, a: Vec2, b: Vec2) -> bool {
        self.straight(a, b, u8::MAX)
    }
    fn straight(&self, a: Vec2, b: Vec2, most: u8) -> bool {
        let steps = (a.distance(b) / (CELL * 0.4)).ceil().max(1.) as i32;
        let mut last = IVec2::MIN;
        (0..=steps).all(|i| {
            let c = self.map.cell(a.lerp(b, i as f32 / steps as f32));
            c == std::mem::replace(&mut last, c) || (1..=most).contains(&self.cost(c))
        })
    }
    /// How much room there is around a place, 0 in a corner to 1 on a meadow
    pub fn open(&self, p: Vec2) -> f32 {
        let free = (0..12)
            .flat_map(|k| {
                [0.8, 1.6].map(|r| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_6) * r)
            })
            .filter(|d| self.map.price(self.map.cell(p + d)) > 0)
            .count();
        free as f32 / 24.
    }

    /// Metres on foot from one place to every cell of the map
    fn reach(&self, from: Vec2) -> Vec<f32> {
        let size = self.map.size;
        let mut far = vec![u32::MAX; (size.x * size.y) as usize];
        let mut open = BinaryHeap::new();
        if let Some(start) = self.nearest(from).map(|p| self.map.cell(p)) {
            far[(start.y * size.x + start.x) as usize] = 0;
            open.push((Reverse(0), start.x, start.y));
        }
        while let Some((Reverse(cost), x, y)) = open.pop() {
            if far[(y * size.x + x) as usize] < cost {
                continue;
            }
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let c = ivec2(x + dx, y + dy);
                if let Some(i) = self.map.index(c)
                    && self.cost(c) > 0
                    && (dx == 0
                        || dy == 0
                        || self.cost(ivec2(c.x, y)) * self.cost(ivec2(x, c.y)) > 0)
                {
                    let next = cost + if dx != 0 && dy != 0 { 14 } else { 10 };
                    if next < far[i] {
                        far[i] = next;
                        open.push((Reverse(next), c.x, c.y));
                    }
                }
            }
        }
        far.iter()
            .map(|d| {
                if *d == u32::MAX {
                    f32::MAX
                } else {
                    *d as f32 * 0.1 * CELL
                }
            })
            .collect()
    }

    /// Metres on foot from one place to any other
    pub fn distances(&self, from: Vec2) -> impl Fn(Vec2) -> f32 {
        let far = self.reach(from);
        move |p| {
            self.nearest(p)
                .and_then(|q| self.map.index(self.map.cell(q)))
                .map_or(f32::MAX, |i| far[i])
        }
    }

    /// A place far from `hunter` that whoever stands at `from` reaches first
    pub fn refuge(&self, from: Vec2, hunter: Vec2) -> Option<Vec2> {
        let (mine, theirs) = (self.reach(from), self.reach(hunter));
        let size = self.map.size;
        (0..size.y)
            .step_by(2)
            .flat_map(|y| (0..size.x).step_by(2).map(move |x| ivec2(x, y)))
            .filter_map(|c| {
                let i = self.map.index(c)?;
                let (near, far) = (mine[i], theirs[i]);
                if near == f32::MAX || far == f32::MAX || !(2.0..14.).contains(&near) {
                    return None;
                }
                let p = self.map.middle(c);
                let score =
                    far.min(15.) - 0.3 * near + 3. * self.open(p) - 0.3 * f32::from(self.cost(c));
                (near * 1.12 + 0.3 < far).then_some((score, p))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|p| p.1)
    }

    /// The way from `from` to the free place next to `to`, without the start
    pub fn way(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        let (start, goal) = (self.nearest(from)?, self.nearest(to)?);
        let end = self.map.cell(goal);
        let cells = self.search(self.map.cell(start), |c| c == end, |c| gap(c, end))?;
        let mut points: Vec<_> = cells.iter().map(|c| self.map.middle(*c)).collect();
        points[0] = start;
        points.push(goal);
        Some(self.pull(&points))
    }

    /// The closest place on foot that is good for something
    pub fn find(&self, from: Vec2, good: impl Fn(Vec2) -> bool) -> Option<Vec2> {
        let start = self.map.cell(self.nearest(from)?);
        let good = |c: IVec2| good(self.map.middle(c));
        let cells = self.search(start, good, |_| 0)?;
        cells.last().map(|c| self.map.middle(*c))
    }

    /// Neither furniture nor a tower hides two friends who stand here.
    pub fn in_view(&self, p: Vec2) -> bool {
        let here = part(p);
        (0..15).all(|i| {
            let q = p + vec2(0., i as f32 * CELL);
            let tall = |q: Vec2| {
                let n = self.map.index(self.map.cell(q));
                part(q) == here && n.is_some_and(|n| self.map.tall[n])
            };
            [-0.1, 0.45, 0.95].iter().all(|x| !tall(q + Vec2::X * *x))
        })
    }

    /// Open ground in front of two friends, so that the close picture of their hug
    /// is not full of leaves
    pub fn stage(&self, p: Vec2) -> bool {
        self.in_view(p)
            && (0..9).all(|i| {
                let q = p + vec2(0., i as f32 * CELL);
                [-0.35, 0., 0.45, 0.9, 1.25].iter().all(|x| {
                    let q = q + Vec2::X * *x;
                    let reeds = ((q - garden::POND.xz()) / vec2(2.9, 2.5)).length() < 1.;
                    self.flat(q) && !reeds
                })
            })
    }

    fn search(
        &self,
        start: IVec2,
        done: impl Fn(IVec2) -> bool,
        ahead: impl Fn(IVec2) -> u32,
    ) -> Option<Vec<IVec2>> {
        let mut open = BinaryHeap::from([(Reverse(0), 0_u32, start.x, start.y)]);
        let mut best = HashMap::from([(start, (0_u32, start))]);
        while let Some((_, cost, x, y)) = open.pop() {
            let c = ivec2(x, y);
            if best[&c].0 < cost {
                continue;
            }
            if done(c) {
                let mut way = vec![c];
                let mut last = c;
                while last != start {
                    last = best[&last].1;
                    way.push(last);
                }
                way.reverse();
                return Some(way);
            }
            for d in [-1, 0, 1]
                .into_iter()
                .flat_map(|x| [-1, 0, 1].map(|y| ivec2(x, y)))
            {
                let next = c + d;
                let price = u32::from(self.cost(next));
                // Nobody squeezes diagonally past a corner.
                if d == IVec2::ZERO
                    || price == 0
                    || self.cost(ivec2(c.x + d.x, c.y)) == 0
                    || self.cost(ivec2(c.x, c.y + d.y)) == 0
                {
                    continue;
                }
                let cost = cost + price * if d.x != 0 && d.y != 0 { 14 } else { 10 };
                if best.get(&next).is_none_or(|b| cost < b.0) {
                    best.insert(next, (cost, c));
                    open.push((Reverse(cost + ahead(next)), cost, next.x, next.y));
                }
            }
        }
        None
    }

    /// Straightens the steps of the grid like a string that is pulled tight.
    fn pull(&self, points: &[Vec2]) -> Vec<Vec2> {
        let mut way = vec![];
        let mut i = 0;
        while i + 1 < points.len() {
            let most = |j: usize| {
                points[i..=j]
                    .iter()
                    .map(|p| self.cost(self.map.cell(*p)))
                    .max()
                    .unwrap_or(1)
            };
            let next = (i + 1..points.len())
                .rev()
                .find(|&j| self.straight(points[i], points[j], most(j)))
                .unwrap_or(i + 1);
            way.push(points[next]);
            i = next;
        }
        way
    }
}

fn gap(a: IVec2, b: IVec2) -> u32 {
    let d = (a - b).abs();
    let (far, near) = (d.max_element() as u32, d.min_element() as u32);
    10 * far + 4 * near
}
