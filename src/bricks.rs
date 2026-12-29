//! Wooden parts from the chest in the bedroom. Leonie sets them on a grid all
//! over the house, climbs on them and knocks them down. Everything here is plain
//! state on the clock of the game, bricks/show.rs puts it on the screen.
use crate::{
    Journey,
    glide::noise,
    home::{self, Door},
    movement::{BED, EXIT, SPAWN},
    play::{Friends, Toy, open_floor},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub mod cards;
pub mod push;
pub mod show;

/// Width of a cell of the grid. Leonie jumps onto two cubes at once.
pub const U: f32 = 0.4;
/// The chest in the free corner beside the play kitchen, turned to the viewer
pub const CHEST: Vec3 = vec3(6.70, 0., 3.46);
pub const CHEST_TURN: f32 = 0.29 - FRAC_PI_2;
/// Ticks to hold the button until everything flies back into the chest
pub const TIDY: u16 = 75;
/// How far a stomp and a big wave of magic reach
pub const STOMP: f32 = 1.3;
pub const BLAST: f32 = 1.9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Cube,
    Beam,
    Pillar,
    Arch,
    Roof,
    Flag,
}
use Kind::*;
impl Kind {
    pub const ALL: [Self; 6] = [Cube, Beam, Pillar, Arch, Roof, Flag];
    pub fn label(self) -> &'static str {
        match self {
            Cube => "Würfel",
            Beam => "Balken",
            Pillar => "Säule",
            Arch => "Bogen",
            Roof => "Dach",
            Flag => "Fahne",
        }
    }
    /// Cells along its long side. The other side is always one cell.
    pub const fn wide(self) -> i32 {
        match self {
            Beam => 3,
            Arch => 4,
            Roof => 2,
            _ => 1,
        }
    }
    pub const fn tall(self) -> f32 {
        match self {
            Cube | Roof => U,
            Beam => U * 0.5,
            Pillar | Arch => U * 2.,
            Flag => U * 2.25,
        }
    }
    /// The arch leaves its two middle cells open up to this height.
    fn under(self, cell: i32) -> f32 {
        if self == Arch && (1..=2).contains(&cell) {
            0.5
        } else {
            0.
        }
    }
    fn half(self) -> Vec3 {
        vec3(self.wide() as f32 * U, self.tall(), U) * 0.5
    }
    /// Size in Leonie's hands and on her back
    fn carried(self) -> f32 {
        if self == Arch { 0.72 } else { 0.9 }
    }
    /// Where the middle of its underside rests while Leonie crawls, measured from
    /// her feet, and how it lies there. Her back rises towards the neck, and the
    /// high parts keep clear of the brim of the hat. A pillar would tip over and
    /// an arch would hide her, so both lie on their side.
    fn saddle(self) -> (Vec3, Quat) {
        let (z, side) = match self {
            Beam => (-0.04, Quat::IDENTITY),
            Pillar => (-0.06, Quat::from_rotation_z(FRAC_PI_2)),
            Arch => (
                -0.19,
                Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_y(PI),
            ),
            _ => (-0.06, Quat::IDENTITY),
        };
        (vec3(0., 0.426 + 0.2 * z, z), side)
    }
}

pub const COUNT: usize = 24;
/// All parts of the chest. art/bausteine/build.py models them in this order.
pub const SET: [Kind; COUNT] = [
    Cube, Cube, Cube, Cube, Cube, Cube, Cube, Cube, //
    Beam, Beam, Beam, Beam, Beam, //
    Pillar, Pillar, Pillar, Pillar, //
    Arch, Arch, //
    Roof, Roof, Roof, Roof, //
    Flag,
];

/// Where a part stands: its corner cell, the height of its foot and quarter turns
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Place {
    pub x: i32,
    pub z: i32,
    pub y: f32,
    pub turn: u8,
    /// Dropped or tumbled, so it lies a little askew
    #[serde(default)]
    pub loose: bool,
}

fn middle(cell: IVec2) -> Vec2 {
    (cell.as_vec2() + 0.5) * U
}

impl Place {
    fn lies(&self, kind: Kind) -> bool {
        self.loose && kind == Pillar
    }
    /// Cells along x and z
    fn size(&self, kind: Kind) -> IVec2 {
        let wide = if self.lies(kind) { 2 } else { kind.wide() };
        if self.turn.is_multiple_of(2) {
            ivec2(wide, 1)
        } else {
            ivec2(1, wide)
        }
    }
    pub fn tall(&self, kind: Kind) -> f32 {
        if self.lies(kind) { U } else { kind.tall() }
    }
    fn flat(&self, kind: Kind) -> bool {
        !self.lies(kind) && !matches!(kind, Roof | Flag)
    }
    /// Its cells with the height of the wood above the foot
    fn cells(&self, kind: Kind) -> impl Iterator<Item = (IVec2, f32)> + use<> {
        let size = self.size(kind);
        let (corner, long) = (ivec2(self.x, self.z), size.max_element());
        let step = if size.x > 1 { IVec2::X } else { IVec2::Y };
        (0..long).map(move |n| (corner + step * n, kind.under(n)))
    }
    pub fn half(&self, kind: Kind) -> Vec2 {
        self.size(kind).as_vec2() * U * 0.5
    }
    /// Middle of its foot
    pub fn centre(&self, kind: Kind) -> Vec3 {
        let p = ivec2(self.x, self.z).as_vec2() * U + self.half(kind);
        vec3(p.x, self.y, p.y)
    }
    /// Distance on the floor from a point to its edge
    fn gap(&self, kind: Kind, p: Vec2) -> f32 {
        let d = (p - self.centre(kind).xz()).abs() - self.half(kind);
        d.max(Vec2::ZERO).length()
    }
    /// Whether the wood reaches into an upright body
    fn meets(&self, kind: Kind, body: Body) -> bool {
        self.cells(kind).any(|(cell, under)| {
            let d = (body.foot.xz() - middle(cell)).abs() - U * 0.5;
            d.max(Vec2::ZERO).length() < body.radius
                && self.y + under < body.foot.y + body.tall
                && body.foot.y < self.y + self.tall(kind) - 0.01
        })
    }
    /// Tumbled parts lie a little askew.
    fn askew(&self, kind: Kind) -> f32 {
        if !self.loose {
            return 0.;
        }
        let luck = noise((self.x * 31 + self.z * 17 + 4096) as u32) * 2. - 1.;
        luck * if kind.wide() > 1 { 0.10 } else { 0.32 }
    }
    fn rotation(&self, kind: Kind) -> Quat {
        self.turned(kind, self.askew(kind))
    }
    /// Turn of the model. A tumbled pillar lies on its side.
    fn turned(&self, kind: Kind, askew: f32) -> Quat {
        let yaw = Quat::from_rotation_y(f32::from(self.turn) * FRAC_PI_2 + askew);
        if self.lies(kind) {
            yaw * Quat::from_rotation_z(FRAC_PI_2)
        } else {
            yaw
        }
    }
}

/// An upright body that no part may touch
#[derive(Clone, Copy)]
struct Body {
    foot: Vec3,
    radius: f32,
    tall: f32,
}
fn plush(foot: Vec3) -> Body {
    Body {
        foot,
        radius: 0.20,
        tall: 0.75,
    }
}

/// Everybody around who needs their own space
pub struct Around<'a> {
    pub feet: Vec3,
    pub yaw: f32,
    pub cat: Vec2,
    pub toys: &'a Friends,
}
impl Around<'_> {
    fn ahead(&self) -> Vec2 {
        vec2(self.yaw.sin(), self.yaw.cos())
    }
    fn free(&self, place: &Place, kind: Kind) -> bool {
        let child = Body {
            foot: self.feet,
            radius: 0.30,
            tall: 1.28,
        };
        let cat = Body {
            foot: self.cat.extend(0.).xzy(),
            radius: 0.34,
            tall: 1.4,
        };
        !place.meets(kind, child)
            && !place.meets(kind, cat)
            && !self
                .toys
                .placed
                .iter()
                .flatten()
                .any(|p| place.meets(kind, plush(*p)))
    }
}

/// Floor of a cell where building is allowed: all rooms, the sofa and the bed.
/// Doors, the ladder, the slide, the tent and the chest stay free.
fn ground(cell: IVec2) -> Option<f32> {
    let p = middle(cell);
    if home::apartment(p) {
        return home::building_ground(p);
    }
    if (-5.2..=-2.5).contains(&p.x) && (-3.95..=-2.75).contains(&p.y) {
        return (p.distance(SPAWN.xz()) > 0.8).then_some(BED);
    }
    (open_floor(p) && !Door::Bedroom.near(p) && p.distance(EXIT.xz() + vec2(0., 1.7)) > 0.8)
        .then_some(0.)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Part(Kind),
    Card(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    /// Out of her hands into place
    Set,
    Hop,
    /// Around a level axis
    Tumble(Vec2),
    /// Back into the chest
    Home,
}
/// What is to be heard when a part arrives
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Landing {
    Set,
    Fall,
    Home,
}

/// A part on its way. Where it ends is settled from the start.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    start: u64,
    from: Transform,
    how: How,
}

const FALL: f32 = 9.8;
/// Three arcs of a tumbling part that drops by `h`: speed at the start and length
fn arcs(h: f32) -> [(f32, f32); 3] {
    let up = 2.1;
    let down = (up * up + 2. * FALL * h.max(0.)).sqrt();
    let (second, third) = (down * 0.32, down * 0.13);
    [
        (up, (up + down) / FALL),
        (second, 2. * second / FALL),
        (third, 2. * third / FALL),
    ]
}

impl Motion {
    fn length(&self, to: Vec3) -> f32 {
        match self.how {
            How::Set => 26.,
            How::Hop => 34.,
            How::Home => 52.,
            How::Tumble(_) => {
                100. * arcs(self.from.translation.y - to.y)
                    .iter()
                    .map(|a| a.1)
                    .sum::<f32>()
            }
        }
    }
    /// The tick in which it first touches down
    fn lands(&self, to: Vec3) -> u64 {
        self.start
            + match self.how {
                How::Set => 15,
                How::Hop => 24,
                How::Home => 50,
                How::Tumble(_) => (100. * arcs(self.from.translation.y - to.y)[0].1) as u64,
            }
    }
}

/// A picture that has just been built
#[derive(Clone, Debug)]
pub struct Party {
    pub tick: u64,
    pub card: usize,
    pub parts: Vec<usize>,
    /// Foot of the building and its height
    pub centre: Vec3,
    pub tall: f32,
}
impl Party {
    pub const LENGTH: u64 = 420;
}

/// What stays in the room for the next visit
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Save {
    places: Vec<Option<Place>>,
    toys: Vec<(usize, [f32; 3])>,
    stars: u8,
}

#[derive(Clone)]
pub struct Bricks {
    places: [Option<Place>; COUNT],
    motions: [Option<Motion>; COUNT],
    slides: [Option<push::Slide>; COUNT],
    pub shoved: Option<push::Shove>,
    /// The part that has just come to rest in another cell
    pub snapped: Option<(u64, usize)>,
    /// How far Leonie leans into a push
    pub lean: f32,
    pub carried: Option<usize>,
    pub turn: u8,
    /// Where the carried part would go right now
    pub preview: Option<Place>,
    pub choice: Choice,
    /// The picture card in the corner of the screen
    pub card: Option<usize>,
    pub stars: u8,
    built: u8,
    pub party: Option<Party>,
    /// How far the lid of the chest is open
    pub lid: f32,
    pub tidying: u16,
    /// Something has to be saved.
    pub dirty: bool,
}

impl Default for Bricks {
    /// Four cubes lie around in the room, the rest waits in the chest.
    fn default() -> Self {
        let mut places = [None; COUNT];
        for (i, (x, z, turn)) in [(9, 6, 0), (11, 7, 3), (10, 5, 1), (-10, 6, 0)]
            .into_iter()
            .enumerate()
        {
            places[i] = Some(Place {
                x,
                z,
                y: 0.,
                turn,
                loose: true,
            });
        }
        Self {
            places,
            motions: [None; COUNT],
            slides: [None; COUNT],
            shoved: None,
            snapped: None,
            lean: 0.,
            carried: None,
            turn: 0,
            preview: None,
            choice: Choice::Part(Cube),
            card: None,
            stars: 0,
            built: 0,
            party: None,
            lid: 0.,
            tidying: 0,
            dirty: false,
        }
    }
}

impl Bricks {
    fn standing(&self) -> impl Iterator<Item = (usize, Kind, &Place)> {
        self.places
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Some((i, SET[i], p.as_ref()?)))
    }
    pub fn any(&self) -> bool {
        self.places.iter().any(Option::is_some)
    }
    #[cfg(feature = "playtest")]
    pub fn place(&self, i: usize) -> Option<Place> {
        self.places[i]
    }
    /// A little town for the gallery, or as many parts of it as are given
    #[cfg(any(test, feature = "playtest"))]
    pub fn town(&mut self, parts: &[(Kind, i32, i32, u8)]) {
        self.places = [None; COUNT];
        for &(kind, x, z, turn) in parts {
            let i = (0..COUNT).find(|&i| self.waits(i, kind)).expect("a part");
            let place = Place {
                x,
                z,
                y: 0.,
                turn,
                loose: false,
            };
            self.places[i] = self.settle(i, place);
            assert!(self.places[i].is_some(), "{kind:?} at {x}, {z}");
        }
    }
    /// How many parts of this kind are still in the chest
    pub fn left(&self, kind: Kind) -> usize {
        (0..COUNT).filter(|&i| self.waits(i, kind)).count()
    }
    fn waits(&self, i: usize, kind: Kind) -> bool {
        SET[i] == kind && self.places[i].is_none() && self.carried != Some(i)
    }
    /// The part that would come out of the chest next
    pub fn next(&self) -> Option<usize> {
        let Choice::Part(kind) = self.choice else {
            return None;
        };
        (0..COUNT).find(|&i| self.waits(i, kind))
    }
    fn choices(&self) -> Vec<Choice> {
        Kind::ALL
            .into_iter()
            .filter(|&k| self.left(k) > 0)
            .map(Choice::Part)
            .chain((0..cards::CARDS.len()).map(Choice::Card))
            .collect()
    }
    pub fn browse(&mut self, direction: i32) {
        let all = self.choices();
        let now = all.iter().position(|c| *c == self.choice).unwrap_or(0) as i32;
        self.choice = all[(now + direction).rem_euclid(all.len() as i32) as usize];
    }
    /// Never offer a kind that has run out.
    fn tempt(&mut self) {
        if let Choice::Part(kind) = self.choice
            && self.left(kind) == 0
        {
            self.choice = self.choices()[0];
        }
    }

    /// Highest thing in a cell and whether something can stand on it
    fn top(&self, cell: IVec2, skip: usize) -> Option<(f32, bool)> {
        let mut top = (ground(cell)?, true);
        for (i, kind, p) in self.standing() {
            let height = p.y + p.tall(kind);
            if i != skip && height > top.0 + 0.01 && p.cells(kind).any(|c| c.0 == cell) {
                top = (height, p.flat(kind));
            }
        }
        Some(top)
    }

    /// Lets a part down from above. It has to rest under its middle or at both ends.
    fn settle(&self, i: usize, mut place: Place) -> Option<Place> {
        let kind = SET[i];
        let columns = place
            .cells(kind)
            .map(|(cell, under)| {
                self.top(cell, i)
                    .map(|(top, flat)| (top - under, flat, under))
            })
            .collect::<Option<Vec<_>>>()?;
        place.y = columns.iter().map(|c| c.0).fold(f32::MIN, f32::max);
        let holds = |c: &(f32, bool, f32)| c.2 == 0. && c.1 && (place.y - c.0).abs() < 0.02;
        let first = columns.iter().position(holds)?;
        let last = columns.iter().rposition(holds)?;
        let n = columns.len();
        let steady = if kind == Arch {
            first == 0 && last == n - 1
        } else {
            2 * first < n && 2 * (last + 1) > n
        };
        steady.then_some(place)
    }

    /// The best spot in front of Leonie for the part in her hands
    fn aim(&self, i: usize, around: &Around) -> Option<Place> {
        let kind = SET[i];
        let mut place = Place {
            x: 0,
            z: 0,
            y: 0.,
            turn: self.turn,
            loose: false,
        };
        let (half, ahead) = (place.half(kind), around.ahead());
        let want = around.feet.xz() + ahead * (0.44 + ahead.abs().dot(half));
        let corner = ((want - half) / U).round().as_ivec2();
        let mut best: Option<(f32, Place)> = None;
        for dx in -2..=2 {
            for dz in -2..=2 {
                (place.x, place.z) = (corner.x + dx, corner.y + dz);
                let mut far = place.centre(kind).xz().distance(want);
                if far > 0.68 {
                    continue;
                }
                let Some(spot) = self.settle(i, place) else {
                    continue;
                };
                if !(-0.95..=1.7).contains(&(spot.y - around.feet.y)) || !around.free(&spot, kind) {
                    continue;
                }
                // A tower beside her attracts the part, and the light does not
                // jump to and fro between two cells.
                let floor = spot.cells(kind).filter_map(|c| ground(c.0));
                if spot.y > floor.fold(f32::MIN, f32::max) + 0.05 {
                    far -= 0.16;
                }
                if self.preview == Some(spot) {
                    far -= 0.06;
                }
                if best.is_none_or(|(b, _)| far < b) {
                    best = Some((far, spot));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Whether part `j` rests on part `i`
    fn rests(&self, j: usize, i: usize) -> bool {
        let (Some(a), Some(b)) = (self.places[j], self.places[i]) else {
            return false;
        };
        let top = b.y + b.tall(SET[i]);
        i != j
            && a.cells(SET[j]).any(|(cell, under)| {
                (a.y + under - top).abs() < 0.02 && b.cells(SET[i]).any(|c| c.0 == cell)
            })
    }
    fn seats(&self, i: usize, toy: Vec3) -> bool {
        self.places[i].is_some_and(|p| {
            p.gap(SET[i], toy.xz()) < 0.02 && (toy.y - p.y - p.tall(SET[i])).abs() < 0.08
        })
    }

    /// The part Leonie would pick up: nothing stands on it, and she neither.
    pub fn within_reach(&self, around: &Around) -> Option<usize> {
        let feet = around.feet;
        let hand = feet.xz() + around.ahead() * 0.5;
        self.standing()
            .filter(|&(i, kind, p)| {
                let gap = p.gap(kind, feet.xz());
                gap < 0.78
                    && (-0.65..=1.75).contains(&(p.y - feet.y))
                    && !(gap < 0.27 && p.y + p.tall(kind) < feet.y + 0.07)
                    && !(0..COUNT).any(|j| self.rests(j, i))
                    && !around
                        .toys
                        .placed
                        .iter()
                        .flatten()
                        .any(|t| self.seats(i, *t))
            })
            .min_by(|a, b| {
                let score = |(_, kind, p): &(usize, Kind, &Place)| {
                    p.gap(*kind, hand) - 0.05 * (p.y - feet.y) / U
                };
                score(a).total_cmp(&score(b))
            })
            .map(|(i, _, _)| i)
    }

    pub fn take(&mut self, i: usize) {
        if let Some(p) = self.places[i].take() {
            self.turn = p.turn;
            self.motions[i] = None;
            self.slides[i] = None;
            self.carried = Some(i);
            self.changed();
        }
    }
    /// A part or a picture card from the chest
    pub fn fetch(&mut self) {
        match self.choice {
            Choice::Part(_) => {
                self.carried = self.next();
                self.turn = 0;
                if let Some(i) = self.carried {
                    self.motions[i] = None;
                }
                self.tempt();
            }
            Choice::Card(k) => {
                self.card = (self.card != Some(k)).then_some(k);
                self.party = None;
            }
        }
    }
    pub fn stow(&mut self, hands: Transform, tick: u64) {
        if let Some(i) = self.carried.take() {
            self.choice = Choice::Part(SET[i]);
            self.motions[i] = Some(Motion {
                start: tick,
                from: hands,
                how: How::Home,
            });
        }
    }
    /// Sets the carried part where the light shows it.
    pub fn set(&mut self, hands: Transform, tick: u64) -> bool {
        let (Some(i), Some(place)) = (self.carried, self.preview.take()) else {
            return false;
        };
        self.carried = None;
        self.places[i] = Some(place);
        self.motions[i] = Some(Motion {
            start: tick,
            from: hands,
            how: How::Set,
        });
        // A tumbled part straightens up when it has to carry another.
        for j in 0..COUNT {
            if self.rests(i, j)
                && let Some(p) = &mut self.places[j]
            {
                p.loose = false;
            }
        }
        self.changed();
        self.judge(Some(tick));
        true
    }
    fn changed(&mut self) {
        self.dirty = true;
        self.tempt();
        let mut built = 0;
        for card in 0..cards::CARDS.len() {
            if self.built & 1 << card != 0 && self.shows(card).is_some() {
                built |= 1 << card;
            }
        }
        self.built = built;
    }
    /// Looks for finished pictures. Without a tick nobody celebrates.
    fn judge(&mut self, tick: Option<u64>) {
        for card in 0..cards::CARDS.len() {
            let bit = 1 << card;
            if self.built & bit != 0 {
                continue;
            }
            let Some(parts) = self.shows(card) else {
                continue;
            };
            self.built |= bit;
            let news = self.stars & bit == 0 || self.card == Some(card);
            if let Some(tick) = tick
                && news
            {
                self.stars |= bit;
                self.card = Some(card);
                let spots = parts
                    .iter()
                    .map(|&i| (SET[i], self.places[i].expect("part of the picture")));
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                for (kind, p) in spots {
                    let half = p.half(kind).extend(0.).xzy();
                    lo = lo.min(p.centre(kind) - half);
                    hi = hi.max(p.centre(kind) + half + Vec3::Y * p.tall(kind));
                }
                self.party = Some(Party {
                    tick,
                    card,
                    parts,
                    centre: ((lo + hi) * 0.5).with_y(lo.y),
                    tall: hi.y - lo.y,
                });
            }
        }
    }

    /// Everything flies back into the chest. Toys sit down on the floor.
    pub fn tidy(&mut self, toys: &mut Friends, tick: u64) {
        for t in 0..Toy::ALL.len() {
            if let Some(p) = toys.placed[t]
                && (0..COUNT).any(|i| self.seats(i, p))
                && let Some(floor) = ground(cell(p.xz()))
            {
                toys.drop_to(t, p.with_y(floor + 0.05), tick);
            }
        }
        let mut late = 0;
        for i in 0..COUNT {
            let from = self.pose(i, tick as f32);
            let (Some(place), Some(from)) = (self.places[i].take(), from) else {
                continue;
            };
            self.slides[i] = None;
            // Parts in the other rooms are simply gone.
            let near = !home::apartment(place.centre(SET[i]).xz());
            self.motions[i] = near.then_some(Motion {
                start: tick + late,
                from,
                how: How::Home,
            });
            late += 5 * u64::from(near);
        }
        self.changed();
    }

    /// Knocks buildings down around a point. Single parts on the floor only hop.
    pub fn knock(&mut self, at: Vec3, radius: f32, tick: u64, cat: Vec2, toys: &mut Friends) {
        let mut hit = [false; COUNT];
        for (i, kind, p) in self.standing() {
            hit[i] = p.gap(kind, at.xz()) < radius && (p.y - at.y).abs() < 2.4;
        }
        // Whatever stands on a falling part comes down with it.
        while let Some(j) =
            (0..COUNT).find(|&j| !hit[j] && (0..COUNT).any(|i| hit[i] && self.rests(j, i)))
        {
            hit[j] = true;
        }
        let mut falls: Vec<(usize, Place)> = Vec::new();
        for i in (0..COUNT).filter(|&i| hit[i]) {
            let place = self.places[i].expect("standing");
            let low = ground(cell(place.centre(SET[i]).xz())).is_none_or(|y| place.y < y + 0.05);
            if low && !(0..COUNT).any(|j| self.rests(j, i)) {
                self.motions[i] = Some(Motion {
                    start: tick + (place.gap(SET[i], at.xz()) * 14.) as u64,
                    from: self.rest(i).expect("standing"),
                    how: How::Hop,
                });
            } else {
                falls.push((i, place));
            }
        }
        let mut homeless = Vec::new();
        for (t, spot) in toys.placed.iter().enumerate() {
            if let Some(p) = spot
                && falls.iter().any(|(i, _)| self.seats(*i, *p))
            {
                homeless.push((t, *p));
            }
        }
        for (t, _) in &homeless {
            toys.placed[*t] = None;
        }
        falls.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        let poses: Vec<_> = falls.iter().map(|f| self.pose(f.0, tick as f32)).collect();
        for (i, _) in &falls {
            self.places[*i] = None;
            self.slides[*i] = None;
        }
        for ((i, old), from) in falls.into_iter().zip(poses) {
            let kind = SET[i];
            let luck = |k: u32| noise(tick as u32 ^ (i as u32 * 97 + k));
            let from = from.expect("standing");
            let away = old.centre(kind).xz() - at.xz();
            let away = if away.length() < 0.12 {
                Vec2::from_angle(i as f32 * 2.4)
            } else {
                Vec2::from_angle(luck(1) * 1.2 - 0.6).rotate(away.normalize())
            };
            let far = 0.3 + 0.4 * (old.y / U).min(4.) + 0.4 * luck(2);
            let want = old.centre(kind).xz() + away * far;
            let around = Around {
                feet: at,
                yaw: 0.,
                cat,
                toys,
            };
            let place = self.lie(i, want, old.y, (luck(3) * 4.) as u8 % 4, &around);
            self.places[i] = place;
            self.motions[i] = Some(Motion {
                start: tick,
                from,
                how: if place.is_some() {
                    How::Tumble(away)
                } else {
                    How::Home
                },
            });
        }
        for (t, from) in homeless {
            let spot = (1..60).find_map(|n| {
                let p = from.xz() + Vec2::from_angle(n as f32 * 2.4) * 0.2 * (n as f32).sqrt();
                let foot = p.extend(ground(cell(p))? + 0.05).xzy();
                (foot.y <= from.y
                    && p.distance(cat) > 0.63
                    && toys
                        .placed
                        .iter()
                        .flatten()
                        .all(|q| q.distance(foot) > 0.66)
                    && self.leaves(foot))
                .then_some(foot)
            });
            // Without any room the friend goes back to the tent.
            toys.placed[t] = Some(from);
            match spot {
                Some(p) => toys.drop_to(t, p, tick),
                None => toys.placed[t] = None,
            }
        }
        self.changed();
    }

    /// Free floor for a tumbling part, as close to `want` as possible
    fn lie(&self, i: usize, want: Vec2, y: f32, turn: u8, around: &Around) -> Option<Place> {
        let kind = SET[i];
        let mut place = Place {
            x: 0,
            z: 0,
            y: 0.,
            turn,
            loose: true,
        };
        let corner = ((want - place.half(kind)) / U).round().as_ivec2();
        let mut best: Option<(f32, Place)> = None;
        for dx in -7..=7 {
            for dz in -7..=7 {
                (place.x, place.z) = (corner.x + dx, corner.y + dz);
                let far = place.centre(kind).xz().distance(want);
                if best.is_some_and(|(b, _)| far >= b) {
                    continue;
                }
                let floor = place
                    .cells(kind)
                    .map(|(c, _)| ground(c).filter(|&g| self.top(c, i) == Some((g, true))))
                    .collect::<Option<Vec<_>>>();
                let Some(floor) = floor else { continue };
                place.y = floor[0];
                if floor.iter().all(|g| *g == place.y)
                    && place.y <= y + 0.05
                    && place.gap(kind, around.feet.xz()) > 0.36
                    && around.free(&place, kind)
                {
                    best = Some((far, place));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// No part reaches into a toy that sits here.
    pub fn leaves(&self, foot: Vec3) -> bool {
        self.standing().all(|(_, k, p)| !p.meets(k, plush(foot)))
    }
    /// A flat top within reach where a toy can sit, at the middle of its cell
    pub fn seat(&self, p: Vec2, feet: f32) -> Option<Vec3> {
        let cell = cell(p);
        self.standing()
            .filter(|(_, kind, q)| q.flat(*kind) && q.cells(*kind).any(|c| c.0 == cell))
            .map(|(_, kind, q)| middle(cell).extend(q.y + q.tall(kind) + 0.04).xzy())
            .filter(|s| (-1.0..=0.95).contains(&(s.y - feet)) && self.leaves(*s))
            .max_by(|a, b| a.y.total_cmp(&b.y))
    }
    /// Something as wide as the wooden cat would bump into a part here.
    pub fn blocks(&self, p: Vec2, radius: f32) -> bool {
        self.standing().any(|(_, k, q)| {
            q.meets(
                k,
                Body {
                    foot: p.extend(0.).xzy(),
                    radius,
                    tall: 1.4,
                },
            )
        })
    }
    /// Whether the light shows a place on another part
    pub fn on_top(&self) -> bool {
        self.preview
            .is_some_and(|p| ground(ivec2(p.x, p.z)).is_some_and(|floor| p.y > floor + 0.05))
    }
    /// Whether there is a building around Leonie to knock down
    pub fn tower(&self, feet: Vec3, radius: f32) -> bool {
        self.standing().any(|(i, kind, p)| {
            p.gap(kind, feet.xz()) < radius && (0..COUNT).any(|j| self.rests(j, i))
        })
    }

    /// One tick: the lid, the light in front of Leonie and the end of all motions
    pub fn step(&mut self, around: &Around, near: bool, free: bool, tick: u64) {
        let open = if near { 0.045 } else { -0.03 };
        self.lid = (self.lid + open).clamp(0., 1.);
        for i in 0..COUNT {
            if let Some(m) = self.motions[i] {
                let to = self.rest(i).map_or(CHEST, |t| t.translation);
                if tick as f32 > m.start as f32 + m.length(to) {
                    self.motions[i] = None;
                }
            }
        }
        if self
            .party
            .as_ref()
            .is_some_and(|p| tick > p.tick + Party::LENGTH)
        {
            self.party = None;
            self.card = None;
        }
        self.preview = self
            .carried
            .filter(|_| free)
            .and_then(|i| self.aim(i, around));
    }

    /// The pose of a model at rest. Its origin is the middle of its foot.
    pub fn rest(&self, i: usize) -> Option<Transform> {
        let kind = SET[i];
        self.places[i].map(|p| match self.slides[i] {
            Some(s) => {
                let shift = vec3(s.shift.x, 0., s.shift.y);
                lay(kind, p.centre(kind) + shift, p.turned(kind, s.askew))
            }
            None => lay(kind, p.centre(kind), p.rotation(kind)),
        })
    }
    /// The solid body of a part, as soon as it has landed
    pub fn solid(&self, i: usize) -> Option<Transform> {
        self.rest(i)
            .filter(|_| !self.motions[i].is_some_and(|m| matches!(m.how, How::Tumble(_))))
    }
    /// Whether Leonie stands where this part would become solid
    pub fn crowds(&self, i: usize, feet: Vec3) -> bool {
        self.places[i].is_some_and(|p| {
            p.meets(
                SET[i],
                Body {
                    foot: feet + Vec3::Y * 0.02,
                    radius: 0.25,
                    tall: 1.2,
                },
            )
        })
    }
    /// The tick in which a part first touches down
    pub fn landing(&self, i: usize) -> Option<(u64, Landing)> {
        let m = self.motions[i]?;
        let to = self.rest(i).map_or(CHEST, |t| t.translation);
        Some((
            m.lands(to),
            match m.how {
                How::Set => Landing::Set,
                How::Home => Landing::Home,
                How::Hop | How::Tumble(_) => Landing::Fall,
            },
        ))
    }
    /// How high a part stands, in storeys of a cube
    pub fn storey(&self, i: usize) -> usize {
        self.places[i].map_or(0, |p| {
            let base = ground(ivec2(p.x, p.z)).unwrap_or(0.);
            ((p.y - base) / U).round().max(0.) as usize
        })
    }

    /// Where a part is to be seen. None inside the chest and in Leonie's hands
    pub fn pose(&self, i: usize, now: f32) -> Option<Transform> {
        let kind = SET[i];
        let rest = self.rest(i);
        let Some(m) = self.motions[i] else {
            return rest;
        };
        let t = now - m.start as f32;
        if t <= 0. {
            return Some(m.from);
        }
        let to = rest.unwrap_or(Transform::from_translation(CHEST + Vec3::Y * 0.5));
        let s = (t / m.length(to.translation)).min(1.);
        Some(match m.how {
            How::Set => {
                let u = (t / 15.).min(1.);
                let u = u * u * (3. - 2. * u);
                let mut p = Transform {
                    translation: m.from.translation.lerp(to.translation, u)
                        + Vec3::Y * 0.9 * u * (1. - u),
                    rotation: m.from.rotation.slerp(to.rotation, u),
                    scale: m.from.scale.lerp(Vec3::ONE, u),
                };
                let soft = 0.07 * (((t - 15.) / 11.).clamp(0., 1.) * PI).sin();
                p.scale *= vec3(1. + soft * 0.5, 1. - soft, 1. + soft * 0.5);
                p
            }
            How::Hop => {
                let u = (t / 24.).min(1.);
                let tilt = 0.16 * (u * TAU).sin() * (1. - u);
                let mut p = to;
                p.translation.y += 0.62 * u * (1. - u);
                p.rotation *= Quat::from_rotation_x(tilt) * Quat::from_rotation_z(tilt * 0.7);
                p
            }
            How::Home => {
                let u = s * s * (3. - 2. * s);
                let end = CHEST + Vec3::Y * 0.62;
                let high = 0.9 + 0.12 * m.from.translation.distance(end);
                Transform {
                    translation: m.from.translation.lerp(end, u)
                        + Vec3::Y * high * 4. * u * (1. - u),
                    rotation: Quat::from_rotation_y(u * TAU) * m.from.rotation,
                    scale: m.from.scale * (1. - 0.62 * u * u),
                }
            }
            How::Tumble(away) => {
                let mut time = t * 0.01;
                let drop = m.from.translation.y - to.translation.y;
                let mut foot = 0.;
                for (n, (speed, length)) in arcs(drop).into_iter().enumerate() {
                    if time <= length {
                        foot = speed * time - 0.5 * FALL * time * time
                            + if n == 0 { drop } else { 0. };
                        break;
                    }
                    time -= length;
                }
                let axis = vec3(away.y, 0., -away.x);
                let spin = Quat::from_axis_angle(axis, -TAU * (1. - s).powf(1.7));
                let rest = self.places[i].expect("a part tumbles to a place");
                let slide = 1. - (1. - s).powi(2);
                let from = m.from.translation.lerp(rest.centre(kind), slide);
                let turned = m.from.rotation.slerp(to.rotation, slide);
                lay(
                    kind,
                    from.with_y(rest.y + foot.max(0.)),
                    (spin * turned).normalize(),
                )
            }
        })
    }

    pub fn save(&self, toys: &Friends) -> Save {
        Save {
            places: self.places.to_vec(),
            toys: toys
                .placed
                .iter()
                .enumerate()
                .filter(|(t, _)| *t != Toy::Ina as usize)
                .filter_map(|(t, p)| Some((t, (*p)?.to_array())))
                .filter(|(_, p)| !crate::garden::outdoors(Vec3::from_array(*p)))
                .collect(),
            stars: self.stars,
        }
    }
    /// Rebuilds from the bottom up. What does not fit any more goes into the chest.
    pub fn restore(save: &Save, toys: &mut Friends) -> Self {
        let mut all = Self {
            places: [None; COUNT],
            stars: save.stars & cards::ALL,
            ..default()
        };
        let mut order: Vec<(usize, Place)> = save
            .places
            .iter()
            .take(COUNT)
            .enumerate()
            .filter_map(|(i, p)| Some((i, (*p)?)))
            .filter(|(_, p)| p.x.abs() < 200 && p.z.abs() < 200 && p.y.is_finite())
            .collect();
        order.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        for (i, mut p) in order {
            p.turn %= 4;
            all.places[i] = all.settle(i, p).filter(|q| (q.y - p.y).abs() < 0.05);
        }
        for (t, p) in &save.toys {
            let p = Vec3::from_array(*p);
            if (1..Toy::ALL.len()).contains(t) && p.is_finite() && home::indoors(p) {
                toys.placed[*t] = Some(p);
            }
        }
        all.judge(None);
        all.tempt();
        all
    }
}

fn cell(p: Vec2) -> IVec2 {
    (p / U).floor().as_ivec2()
}

/// Puts a turned model down so that its lowest point touches `foot`.
fn lay(kind: Kind, foot: Vec3, rotation: Quat) -> Transform {
    let half = kind.half();
    let m = Mat3::from_quat(rotation);
    let low = m.x_axis.y.abs() * half.x + m.y_axis.y.abs() * half.y + m.z_axis.y.abs() * half.z;
    let origin = foot + Vec3::Y * low - rotation * Vec3::Y * half.y;
    Transform::from_translation(origin).with_rotation(rotation)
}

impl Journey {
    pub fn around(&self) -> Around<'_> {
        Around {
            feet: self.feet,
            yaw: self.yaw,
            cat: self.cat.position,
            toys: &self.friends,
        }
    }
    pub fn at_chest(&self) -> bool {
        !self.outside()
            && self.feet.y < 0.9
            && self.feet.xz().distance(CHEST.xz()) < 1.42
            && self.friends.held.is_none()
    }
    /// The part Leonie carries. Long ones are held across. While she crawls it
    /// lies on her back and sways a little with her.
    pub fn carried_brick(&self) -> Transform {
        let facing = Quat::from_rotation_y(self.yaw);
        let kind = self.bricks.carried.map_or(Cube, |i| SET[i]);
        let size = kind.carried();
        if self.crawling() {
            let (seat, side) = kind.saddle();
            let sway = facing
                * Quat::from_rotation_z(self.step.sin() * 0.05)
                * Quat::from_rotation_x(-0.2);
            let part = lay(kind, Vec3::ZERO, side);
            return Transform {
                translation: self.feet + facing * seat + sway * part.translation * size,
                rotation: sway * part.rotation,
                scale: Vec3::splat(size),
            };
        }
        Transform {
            translation: self.feet + facing * vec3(0., 0.62 - kind.tall() * 0.32 * size, 0.42),
            rotation: facing,
            scale: Vec3::splat(size),
        }
    }
    /// In the house a stomp knocks buildings down, in the garden it digs and on
    /// the playground it flattens sand cakes.
    pub fn can_stomp(&self) -> bool {
        !self.grounded
            && self.riding().is_none()
            && (self.enchanted()
                || self.at_playground()
                || !self.outside() && self.bricks.carried.is_none())
    }
    /// One tick of building at the end of a step
    pub fn build(&mut self, holding: bool) {
        let near = self.at_chest();
        let free = self.grounded && self.riding().is_none() && !self.crawling() && !self.outside();
        self.bricks.glide(&mut self.friends, self.tick);
        let around = Around {
            feet: self.feet,
            yaw: self.yaw,
            cat: self.cat.position,
            toys: &self.friends,
        };
        self.bricks.step(&around, near, free, self.tick);
        let ready = near && holding && self.bricks.carried.is_none() && self.grounded;
        self.bricks.tidying = match self.bricks.tidying {
            _ if !ready => 0,
            // Let go before the next time.
            n if n > TIDY => n,
            0 if !self.bricks.any() => 0,
            n => n + 1,
        };
        if self.bricks.tidying == TIDY {
            self.bricks.tidying += 1;
            self.bricks.tidy(&mut self.friends, self.tick);
        }
    }
    /// Walking against a single part pushes it along. The push slows her down and
    /// keeps her behind the part.
    pub fn lean_on_bricks(&mut self, direction: Vec2, seconds: f32) -> Vec2 {
        if !self.grounded || self.crawling() || self.outside() {
            return direction;
        }
        let way = self.bricks.shove(
            self.feet,
            direction * 5. * seconds,
            self.cat.position,
            &mut self.friends,
            self.tick,
        );
        let (Some(way), Some(shove)) = (way, self.bricks.shoved) else {
            return direction;
        };
        let along = direction.dot(way);
        way * along * push::weight(SET[shove.part]) + (direction - way * along) * 0.3
    }
    pub fn knock_down(&mut self, radius: f32) {
        if !self.outside() {
            self.bricks.knock(
                self.feet,
                radius,
                self.tick,
                self.cat.position,
                &mut self.friends,
            );
        }
    }
}

#[cfg(test)]
mod tests;
