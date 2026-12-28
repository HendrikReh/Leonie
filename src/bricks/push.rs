//! Leonie shoves single parts over the floor by walking against them. A part always
//! belongs to one cell of the grid and is only drawn a little beside it, so what is
//! saved, built and bumped into stays in order while it slides.
use super::{Around, Bricks, COUNT, Kind, Place, SET, U, ground};
use crate::play::Friends;
use bevy::prelude::*;

/// From the middle of Leonie to the part in front of her hands
const REACH: f32 = 0.34;
/// She catches up with a part no faster than this, in metres per tick.
const HASTE: f32 = 0.05;
/// Ticks in which a push counts as the same one
const HOLD: u64 = 12;

/// A part between two cells
#[derive(Clone, Copy, Debug)]
pub(super) struct Slide {
    /// From the middle of its place
    pub shift: Vec2,
    /// Its turn beside the quarter turns. It straightens up while it moves.
    pub askew: f32,
    /// The last tick in which she pushed it
    pushed: u64,
    /// Where it was before
    from: Place,
}

/// The latest push, for the sound, the dust and Leonie's arms
#[derive(Clone, Copy, Debug)]
pub struct Shove {
    pub tick: u64,
    pub part: usize,
    pub way: Vec2,
}

impl Bricks {
    pub fn slides(&self, i: usize) -> bool {
        self.slides[i].is_some()
    }
    /// Height of the floor below a part
    pub fn foot(&self, i: usize) -> f32 {
        self.places[i].map_or(0., |p| p.y)
    }

    /// Two parts side by side at the same height
    fn touch(&self, i: usize, j: usize) -> bool {
        let (Some(a), Some(b)) = (self.places[i], self.places[j]) else {
            return false;
        };
        let (k, l) = (SET[i], SET[j]);
        i != j
            && a.y < b.y + b.tall(l) - 0.01
            && b.y < a.y + a.tall(k) - 0.01
            && a.cells(k)
                .any(|(c, _)| b.cells(l).any(|(d, _)| (c - d).abs().element_sum() == 1))
    }
    /// Whether it belongs to something Leonie has built. What lies around does not.
    fn joined(&self, i: usize) -> bool {
        (0..COUNT).any(|j| self.touch(i, j) && self.places[j].is_some_and(|p| !p.loose))
    }
    /// A part on the floor that carries no other part
    fn bare(&self, i: usize) -> bool {
        self.motions[i].is_none()
            && self.places[i].is_some_and(|p| {
                p.cells(SET[i])
                    .all(|(c, _)| ground(c).is_some_and(|g| (g - p.y).abs() < 0.02))
            })
            && !(0..COUNT).any(|j| self.rests(j, i))
    }

    fn middle(&self, i: usize) -> Option<Vec2> {
        let shift = self.slides[i].map_or(Vec2::ZERO, |s| s.shift);
        self.places[i].map(|p| p.centre(SET[i]).xz() + shift)
    }

    /// The part in front of her and the axis along which it gives way
    fn before_her(&self, feet: Vec3, way: Vec2, tick: u64) -> Option<(usize, Vec2, f32)> {
        let mut best: Option<(usize, Vec2, f32)> = None;
        for (i, kind, p) in self.standing() {
            if (p.y - feet.y).abs() > 0.12 {
                continue;
            }
            let turn = self.slides[i].map_or(p.askew(kind), |s| s.askew);
            let (sin, cos) = turn.sin_cos();
            let half = p.half(kind);
            let half = half * cos.abs() + half.yx() * sin.abs();
            let delta = self.middle(i)? - feet.xz();
            let gap = delta.abs() - half;
            let (gap, beside, axis) = if gap.x > gap.y {
                (gap.x, gap.y, Vec2::X * delta.x.signum())
            } else {
                (gap.y, gap.x, Vec2::Y * delta.y.signum())
            };
            if !(0. ..REACH).contains(&gap)
                || beside > 0.10
                || way.dot(axis) < 0.55 * way.length()
                || best.is_some_and(|b| b.2 <= gap)
            {
                continue;
            }
            // Once it slides it may pass a building. It joins in when she lets go.
            let same = self.slides[i].is_some_and(|s| tick <= s.pushed + HOLD);
            if self.bare(i) && (same || !self.joined(i)) {
                best = Some((i, axis, gap));
            }
        }
        best
    }

    /// Leonie walks against a part. Returns the way it slides, None if nothing moves.
    pub fn shove(
        &mut self,
        feet: Vec3,
        way: Vec2,
        cat: Vec2,
        toys: &mut Friends,
        tick: u64,
    ) -> Option<Vec2> {
        if self.carried.is_some() || way.length() < 0.004 {
            return None;
        }
        let (i, axis, gap) = self.before_her(feet, way, tick)?;
        let kind = SET[i];
        let place = self.places[i]?;
        let mut slide = self.slides[i].unwrap_or(Slide {
            shift: Vec2::ZERO,
            askew: place.askew(kind),
            pushed: tick,
            from: place,
        });
        let start = self.middle(i)?;
        let along = slide.shift.dot(axis);
        let mut goal = along + (REACH - gap).min(HASTE);
        let mut home = place;
        let step = axis.as_ivec2();
        (home.x, home.z) = (home.x + step.x, home.z + step.y);
        if goal > 0. && !self.room(i, home, feet, cat, toys) {
            goal = goal.min(along.max(0.));
        } else if goal > U * 0.5 {
            goal -= U;
            self.places[i] = Some(home);
        }
        let side = slide.shift - axis * along;
        slide.shift = axis * goal + side * 0.9;
        slide.askew *= 0.92;
        slide.pushed = tick;
        self.slides[i] = Some(slide);
        let moved = self.middle(i)? - start;
        self.carry(i, moved, start, toys);
        if moved.dot(axis) < 1e-4 {
            return None;
        }
        self.shoved = Some(Shove {
            tick,
            part: i,
            way: axis,
        });
        Some(axis)
    }

    /// Whether a part fits onto the floor there without touching anybody
    fn room(&self, i: usize, place: Place, feet: Vec3, cat: Vec2, toys: &Friends) -> bool {
        let around = Around {
            feet,
            yaw: 0.,
            cat,
            toys,
        };
        self.settle(i, place)
            .is_some_and(|q| (q.y - place.y).abs() < 0.01)
            && place
                .cells(SET[i])
                .all(|(c, _)| self.top(c, i).is_some_and(|t| (t.0 - place.y).abs() < 0.02))
            && around.free(&place, SET[i])
    }

    /// Friends on top ride along.
    fn carry(&self, i: usize, moved: Vec2, start: Vec2, toys: &mut Friends) {
        let Some(p) = self.places[i] else { return };
        let (half, top) = (p.half(SET[i]), p.y + p.tall(SET[i]));
        for spot in toys.placed.iter_mut().flatten() {
            let beside = (spot.xz() - start).abs() - half;
            if beside.max_element() < 0.02 && (spot.y - top).abs() < 0.08 {
                *spot += vec3(moved.x, 0., moved.y);
            }
        }
    }

    /// One tick: parts that nobody pushes glide into their cell.
    pub fn glide(&mut self, toys: &mut Friends, tick: u64) {
        let busy = self.shoved.is_some_and(|s| tick <= s.tick + 4);
        self.lean += (f32::from(u8::from(busy)) - self.lean) * 0.14;
        for i in 0..COUNT {
            let Some(mut slide) = self.slides[i].filter(|s| s.pushed < tick) else {
                continue;
            };
            let kind = SET[i];
            let (Some(start), joined) = (self.middle(i), self.joined(i)) else {
                self.slides[i] = None;
                continue;
            };
            let place = self.places[i].as_mut().expect("it has a middle");
            if joined && !place.lies(kind) && tick > slide.pushed + HOLD {
                place.loose = false;
            }
            let (place, askew) = (*place, place.askew(kind));
            slide.shift = (slide.shift * 0.88).move_towards(Vec2::ZERO, 0.0008);
            slide.askew += (askew - slide.askew) * 0.12;
            let done = slide.shift == Vec2::ZERO
                && (askew - slide.askew).abs() < 0.004
                && tick > slide.pushed + HOLD + 1;
            self.slides[i] = (!done).then_some(slide);
            let moved = self.middle(i).expect("still there") - start;
            self.carry(i, moved, start, toys);
            if done && (place.x, place.z) != (slide.from.x, slide.from.z) {
                self.snapped = Some((tick, i));
                self.changed();
                self.judge(Some(tick));
            }
        }
    }
}

/// How heavy a part looks while she pushes it
pub fn weight(kind: Kind) -> f32 {
    match kind {
        Kind::Cube | Kind::Flag => 0.50,
        Kind::Roof | Kind::Pillar => 0.46,
        Kind::Beam | Kind::Arch => 0.42,
    }
}
