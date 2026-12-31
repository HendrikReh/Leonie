//! Ina is awake and wants to play as well. She takes the other seat, digs in her
//! own corner and comes down the slide behind Leonie, always without being asked.
use super::{CHUTE_END, Play, Playground, area, chute_point, chute_slope, in_sand, on_deck, sand};
use crate::{Journey, movement::Goal};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fun {
    Swing(usize),
    Sand,
    Chute,
}

/// Leonie stands still for this long before Ina starts without her.
const BORED: u16 = 260;

impl Playground {
    pub fn ina_on(&self, fun: Fun) -> bool {
        self.fun.is_some_and(|f| f.0 == fun)
    }
}

impl Journey {
    fn ina_wish(&mut self) -> Option<Fun> {
        if !self.enchanted()
            || self.goal == Goal::Hug
            || self.in_round()
            || self.performance().is_some()
            || !area(self.player.feet)
        {
            self.playground.idle = 0;
            return None;
        }
        let ride = self.play_ride();
        if self.playground.ina_on(Fun::Chute) {
            return Some(Fun::Chute);
        }
        match ride.map(|r| r.kind) {
            Some(Play::Swing(i)) => return Some(Fun::Swing(1 - i)),
            Some(Play::Chute) => return Some(Fun::Chute),
            Some(kind) if kind.digs() => return Some(Fun::Sand),
            Some(_) => return None,
            None => {}
        }
        if in_sand(self.player.feet) {
            return Some(Fun::Sand);
        }
        let calm = self.player.speed < 0.1 && self.player.grounded && !on_deck(self.player.feet);
        self.playground.idle = if calm {
            self.playground.idle.saturating_add(1)
        } else {
            0
        };
        // Once she swings she goes on until Leonie walks away.
        let stays = matches!(self.playground.fun, Some((Fun::Swing(_), _)))
            && self.nearby(super::SWING, 6.);
        if stays {
            return self.playground.fun.map(|f| f.0);
        }
        (self.playground.idle > BORED).then_some(Fun::Swing(1))
    }

    pub(super) fn ina_plays(&mut self) {
        let wish = self.ina_wish();
        let tick = self.tick;
        let before = self.playground.fun.map(|f| f.0);
        if wish != before {
            self.playground.fun = wish.map(|w| (w, tick));
            self.playground.run = 0.;
        }
        match self.playground.fun {
            Some((Fun::Chute, since)) if tick > since + 70 => {
                let run = &mut self.playground.run;
                *run += 0.01 * (1.2 + 2.0 * (*run / CHUTE_END).min(1.));
                if *run >= CHUTE_END {
                    self.playground.fun = None;
                }
            }
            Some((Fun::Sand, since)) if tick > since => self.ina_bakes(tick - since),
            _ => {}
        }
    }

    /// How she moves the empty seat below her
    pub(super) fn ina_push(&self, seat: usize) -> f32 {
        if !self.playground.ina_on(Fun::Swing(seat)) || !self.ina_settled() {
            return 0.;
        }
        let own = self.playground.swings[seat];
        // She never swings quite as high as Leonie.
        let goal = match self.play_ride().map(|r| r.kind) {
            Some(Play::Swing(i)) => (self.playground.swings[i].reach() * 0.8).max(0.34),
            _ => 0.52,
        };
        let side = if own.rate == 0. {
            1.
        } else {
            own.rate.signum()
        };
        (goal - own.reach()).clamp(-0.4, 0.4) * 1.6 * side
    }

    fn ina_settled(&self) -> bool {
        self.ina_seat()
            .is_some_and(|s| s.0.distance(self.heart.companion) < 0.35)
    }

    /// Where Ina's scarf is while she plays, and how she is turned
    pub fn ina_seat(&self) -> Option<(Vec3, Quat)> {
        let (fun, since) = self.playground.fun?;
        let t = (self.tick - since) as f32 * 0.01;
        Some(match fun {
            Fun::Swing(i) => {
                let turn = Quat::from_rotation_z(self.playground.swings[i].angle);
                (
                    self.playground.board(i) + turn * vec3(0.03, 0.40, 0.),
                    turn * Quat::from_rotation_y(1.15) * Quat::from_rotation_x(-0.10),
                )
            }
            Fun::Sand => {
                // She digs with both paws and looks up now and then.
                let work = (t * 0.7).sin() > -0.3;
                let paws = if work { (t * 9.).sin() } else { 0. };
                let to = self.player.feet.xz() - sand::CORNER.xz();
                let yaw = if work { 0.75 } else { to.x.atan2(to.y) };
                (
                    sand::CORNER + vec3(0., 0.42 + 0.02 * paws, 0.),
                    Quat::from_rotation_y(yaw)
                        * Quat::from_rotation_x(if work { 0.34 + 0.07 * paws } else { 0. })
                        * Quat::from_rotation_z(0.06 * paws),
                )
            }
            Fun::Chute => {
                let u = self.playground.run;
                let turn = Quat::from_rotation_z(-chute_slope(u).atan());
                (
                    chute_point(u) + turn * vec3(0.05, 0.40, 0.),
                    turn * Quat::from_rotation_y(-1.25)
                        * Quat::from_rotation_z(0.08 * (t * 7.).sin()),
                )
            }
        })
    }
}
