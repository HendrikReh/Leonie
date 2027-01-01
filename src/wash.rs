//! Both toilets, all basins and the shower can be used. The water is as magic as the
//! foam in the tub: Leonie keeps her clothes on and stays dry. Everything runs on the
//! fixed clock.
use crate::{Journey, heart::ease, movement::Interaction};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// The middle of each toilet, which looks to the camera: in the guest toilet and in the
/// bathroom. The chain hangs to its left.
pub const LOOS: [Vec2; 2] = [vec2(-10.35, 16.2), vec2(1.4, 5.)];
/// Where Leonie's feet stand while she washes her hands: in the guest toilet, in the
/// bathroom and in the kitchen. The last two are too high without a little step.
pub const BASINS: [Vec3; 3] = [
    vec3(-9.93, 0.01, 17.15),
    vec3(5.35, STEP + 0.01, 6.75),
    vec3(-8.83, STOOL + 0.01, 10.),
];
pub const STEP: f32 = 0.24;
pub const STOOL: f32 = 0.3;
/// Who stands so near in front of a basin can use it.
const REACH: [(Vec2, f32); BASINS.len()] = [
    (vec2(-10.02, 17.17), 0.42),
    (vec2(4.98, 6.75), 0.56),
    (vec2(-9.14, 10.), 0.56),
];
/// Here the water of each tap falls into its basin.
pub const JETS: [Vec3; BASINS.len()] = [
    vec3(-9.59, 0.745, 17.15),
    vec3(5.69, 1.035, 6.75),
    vec3(-8.47, 1.095, 10.),
];
/// The tray below the sunflower
pub const TRAY: Vec2 = vec2(5.66, 5.18);
const TRAY_HALF: Vec2 = vec2(0.5, 0.42);
/// The sunflower rains from here.
pub const SPOUT: f32 = 2.38;
/// The top of the seat
const SEAT: Vec3 = vec3(0., 0.462, 0.17);

/// So long the water runs after a pull at the chain.
pub const FLUSH: u64 = 420;
/// Ticks for a hop onto the seat or the step, and down again
const HOP: u64 = 34;
/// So long clean hands take.
const WASH: u64 = 350;
/// Whoever leans away for so long gets up.
const LEAN: u16 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stay {
    Loo(usize),
    Basin(usize),
}
#[derive(Clone, Copy, Debug)]
struct Visit {
    stay: Stay,
    start: u64,
    from: Vec3,
    yaw: f32,
    /// When she got up, and whether she pulls the chain then
    left: Option<(u64, bool)>,
}
impl Visit {
    fn spot(&self) -> Vec3 {
        match self.stay {
            Stay::Loo(i) => LOOS[i].extend(0.).xzy() + SEAT,
            Stay::Basin(i) => BASINS[i],
        }
    }
    fn facing(&self) -> f32 {
        match self.stay {
            Stay::Loo(_) => 0.,
            Stay::Basin(_) => FRAC_PI_2,
        }
    }
}

#[derive(Default)]
pub struct Wash {
    visit: Option<Visit>,
    lean: u16,
    /// When somebody pulled each chain
    pub pulled: [Option<u64>; 2],
    /// When the shower was turned on, and when off again
    pub rain: Option<u64>,
    pub dry: Option<u64>,
    /// Since when Leonie has not moved below it
    rests: u64,
}

pub fn in_tray(p: Vec2) -> bool {
    (p - TRAY).abs().cmple(TRAY_HALF).all()
}

impl Journey {
    /// On the seat, at a basin, or on the way there and back
    pub fn staying(&self) -> Option<Stay> {
        self.wash.visit.map(|v| v.stay)
    }
    /// Whether the tub, a toilet or a basin moves her instead of her own feet
    pub fn occupied(&self) -> bool {
        self.bathing() || self.wash.visit.is_some()
    }
    pub fn seated(&self) -> bool {
        self.settled(0.) > 0. && matches!(self.staying(), Some(Stay::Loo(_)))
    }
    /// How far she has taken up the pose for it
    pub fn settled(&self, ahead: f32) -> f32 {
        let Some(v) = self.wash.visit else { return 0. };
        let gone = v.left.map_or(0., |(t, _)| {
            ease((self.tick - t) as f32 + ahead, 0., HOP as f32 * 0.5)
        });
        let hop = HOP as f32;
        ease((self.tick - v.start) as f32 + ahead, hop * 0.4, hop) * (1. - gone)
    }

    /// Everything in reach that can be used, the nearest thing first
    pub(crate) fn washing(&self) -> Option<Interaction> {
        if self.outside() || self.player.feet.y > STOOL + 0.05 || self.bricks.carried.is_some() {
            return None;
        }
        let here = self.player.feet.xz();
        let calm = !self.in_round();
        let mut near: Option<(f32, Interaction)> = None;
        let mut offer = |at: Vec2, reach: f32, action| {
            let far = here.distance(at);
            if far < reach && near.is_none_or(|n| far < n.0) {
                near = Some((far, action));
            }
        };
        for (i, loo) in LOOS.into_iter().enumerate() {
            if self.wash.pulled[i].is_some_and(|t| self.tick <= t + FLUSH) {
                continue; // The last water has to run off first.
            }
            offer(loo + vec2(-0.34, 0.72), 0.32, Interaction::Flush(i));
            if calm {
                offer(loo + vec2(0., 0.72), 0.32, Interaction::Sit(i));
            }
        }
        if calm && self.friends.held.is_none() {
            for (i, (at, reach)) in REACH.into_iter().enumerate() {
                offer(at, reach, Interaction::Hands(i));
            }
        }
        if let Some((_, action)) = near {
            return Some(action);
        }
        if self.at_tub() {
            return Some(Interaction::Tub);
        }
        (calm && in_tray(here)).then_some(Interaction::Shower)
    }
    /// In front of a toilet that is flushing. A second press must not shut the door.
    pub(crate) fn by_rushing_water(&self) -> bool {
        let near = |loo: Vec2| {
            [-0.34, 0.]
                .iter()
                .any(|x| self.player.feet.xz().distance(loo + vec2(*x, 0.72)) < 0.32)
        };
        (0..LOOS.len()).any(|i| self.rush(i, 0.).is_some() && near(LOOS[i]))
    }
    /// What the button does while she sits or washes
    pub(crate) fn getting_up(&self) -> Option<Interaction> {
        let v = self.wash.visit.filter(|v| v.left.is_none())?;
        Some(match v.stay {
            Stay::Loo(i) => Interaction::Flush(i),
            Stay::Basin(i) => Interaction::Hands(i),
        })
    }

    pub(crate) fn settle(&mut self, stay: Stay) {
        self.halt();
        self.wash.lean = 0;
        self.wash.visit = Some(Visit {
            stay,
            start: self.tick,
            from: self.player.feet,
            yaw: self.player.yaw,
            left: None,
        });
    }
    pub(crate) fn flush(&mut self, loo: usize) {
        self.wash.pulled[loo] = Some(self.tick);
        self.player.yaw = PI;
    }
    pub(crate) fn turn_shower(&mut self) {
        if self.wash.rain.is_some() {
            self.wash.rain = None;
            self.wash.dry = Some(self.tick);
        } else {
            self.wash.rain = Some(self.tick);
            self.wash.rests = self.tick;
        }
    }

    /// One tick on the seat or at the basin
    pub(crate) fn linger(&mut self, stick: Vec2, interact: bool, jump: bool) {
        let Some(mut v) = self.wash.visit else { return };
        self.player.speed = 0.;
        let spot = v.spot();
        let turn = |from: f32, to: f32, u: f32| {
            let way = to - from;
            from + way.sin().atan2(way.cos()) * u
        };
        let hop = |from: Vec3, to: Vec3, u: f32| {
            let top = from.y.max(to.y) + 0.14 - from.y.midpoint(to.y);
            from.lerp(to, ease(u, 0.05, 0.95)) + Vec3::Y * top * (PI * u).sin()
        };
        if let Some((t, pulls)) = v.left {
            let u = (self.tick - t) as f32 / HOP as f32;
            self.player.grounded = u >= 1.;
            if u < 1. {
                self.player.feet = hop(spot, v.from, u);
                if pulls {
                    self.player.yaw = turn(0., PI, ease(u, 0.3, 1.));
                }
                return;
            }
            self.player.feet = v.from;
            self.wash.visit = None;
            if let (true, Stay::Loo(i)) = (pulls, v.stay) {
                self.flush(i);
            }
            return;
        }
        let age = self.tick - v.start;
        let u = (age as f32 / HOP as f32).min(1.);
        self.player.grounded = u >= 1.;
        self.player.yaw = turn(v.yaw, v.facing(), ease(u, 0., 0.9));
        if u < 1. {
            self.player.feet = hop(v.from, spot, u);
            return;
        }
        self.player.feet = spot;
        // Whoever still holds the stick from walking here does not get up again at once.
        let leans = stick.length() > 0.5 && age > HOP + 20;
        self.wash.lean = if leans { self.wash.lean + 1 } else { 0 };
        let clean = matches!(v.stay, Stay::Basin(_)) && age >= HOP + WASH;
        if interact || jump || clean || self.wash.lean > LEAN {
            v.left = Some((self.tick, interact && matches!(v.stay, Stay::Loo(_))));
        }
        self.wash.visit = Some(v);
    }
    /// The shower turns itself off when nobody stands below it.
    pub(crate) fn tend_shower(&mut self) {
        if self.player.speed > 0.1 || !self.player.grounded {
            self.wash.rests = self.tick;
        }
        let gone = self.outside() || !in_tray(self.player.feet.xz()) || self.in_round();
        if self.wash.rain.is_some() && gone {
            self.turn_shower();
        }
    }

    /// The water after a pull at a chain, from 0 to 1. `None` while it is at rest
    pub fn rush(&self, loo: usize, ahead: f32) -> Option<f32> {
        let t = (self.tick - self.wash.pulled[loo]?) as f32 + ahead;
        (t < FLUSH as f32).then_some(t / FLUSH as f32)
    }
    /// Ticks since she has stood at this basin, until she leaves it
    fn scrubs(&self, basin: usize, ahead: f32) -> Option<f32> {
        let v = self.wash.visit.filter(|v| v.stay == Stay::Basin(basin))?;
        (v.left.is_none()).then(|| (self.tick - v.start) as f32 + ahead - HOP as f32)
    }
    /// How strong the water of a tap runs, from 0 to 1
    pub fn jet(&self, basin: usize, ahead: f32) -> f32 {
        let end = WASH as f32 - 62.;
        self.scrubs(basin, ahead)
            .map_or(0., |t| ease(t, 4., 18.) * (1. - ease(t, end, end + 12.)))
    }
    /// How much foam is on her hands
    pub fn lather(&self, basin: usize, ahead: f32) -> f32 {
        self.scrubs(basin, ahead)
            .map_or(0., |t| ease(t, 50., 90.) * (1. - ease(t, 215., 265.)))
    }
    /// The drops fly off at the end.
    pub fn shaken(&self, basin: usize, ahead: f32) -> Option<f32> {
        let from = WASH as f32 - 48.;
        self.scrubs(basin, ahead)
            .map(|t| (t - from) / 48.)
            .filter(|u| (0. ..1.).contains(u))
    }
    /// How strong it rains from the sunflower
    pub fn raining(&self, ahead: f32) -> f32 {
        let since = |t: u64| (self.tick - t) as f32 + ahead;
        match (self.wash.rain, self.wash.dry) {
            (Some(on), _) => ease(since(on), 8., 40.),
            (None, Some(off)) => 1. - ease(since(off), 0., 45.),
            _ => 0.,
        }
    }
    /// She stands still below the rain and stretches her arms out.
    pub fn enjoys(&self, ahead: f32) -> f32 {
        if self.wash.rain.is_none() || self.friends.held.is_some() || self.player.speed > 0.1 {
            return 0.;
        }
        ease((self.tick - self.wash.rests) as f32 + ahead, 26., 64.)
    }

    /// Joints on the seat, at the basin and below the shower, and how much they count
    pub fn wash_joint(&self, joint: &str, side: &str) -> Option<(Quat, f32)> {
        let s = if side == "R" { 1. } else { -1. };
        let t = self.tick as f32 * 0.01;
        let (share, x, z) = match self.staying() {
            Some(Stay::Loo(_)) => {
                let swing = (t * 3.4).sin() * s;
                let toy = self.friends.held.is_some();
                let (x, z) = match joint {
                    "Thigh" => (-1.50, s * 0.07),
                    "Shin" => (1.22 + 0.36 * swing, 0.),
                    "Spine" => (0.05, 0.03 * (t * 1.7).sin()),
                    "Head" => (0.02, 0.09 * (t * 1.7).sin()),
                    "Arm" if !toy => (-0.55, s * 0.10),
                    "Fore" if !toy => (-0.55, s * -0.18),
                    _ => return None,
                };
                (self.settled(0.), x, z)
            }
            Some(Stay::Basin(i)) => {
                let rub = (t * 15.).sin() * s * self.lather(i, 0.).max(0.35);
                let shake = self.shaken(i, 0.).map_or(0., |u| (u * PI).sin());
                let (x, z) = match joint {
                    "Spine" => (0.16 * (1. - shake), 0.),
                    "Head" => (0.20 * (1. - shake), 0.),
                    "Arm" => (-1.22 + 0.08 * rub, s * -0.13),
                    "Fore" => (
                        -0.42 + 0.14 * rub + 0.5 * shake * (t * 30.).sin(),
                        s * -0.50 * (1. - shake),
                    ),
                    _ => return None,
                };
                (self.settled(0.), x, z)
            }
            None => {
                let sway = (t * 2.6).sin();
                let (x, z) = match joint {
                    "Arm" => (-0.25, s * (2.05 + 0.16 * (t * 2.6 + s).sin())),
                    "Fore" => (0., s * 0.22),
                    "Spine" => (-0.06, 0.05 * sway),
                    "Head" => (-0.16, -0.08 * sway),
                    _ => return None,
                };
                (self.enjoys(0.), x, z)
            }
        };
        (share > 0.).then(|| (Quat::from_euler(EulerRot::ZYX, z, 0., x), share))
    }

    /// Ina's place while Leonie sits or washes, and where she looks. Beside the toilet
    /// she politely turns her back.
    pub(crate) fn ina_waits(&self) -> Option<(Vec2, Option<f32>)> {
        let v = self.wash.visit?;
        Some(match v.stay {
            Stay::Loo(i) => {
                let way = [vec2(-0.95, 0.85), vec2(0.88, 1.3)][i];
                (LOOS[i] + way, Some(way.x.atan2(way.y)))
            }
            Stay::Basin(0) => (vec2(-10.8, 17.35), None),
            Stay::Basin(1) => (vec2(4.42, 6.92), None),
            Stay::Basin(_) => (vec2(-9.72, 10.18), None),
        })
    }

    /// Puts Leonie onto a seat or to a basin for the gallery.
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage_stay(&mut self, stay: Stay) {
        let front = match stay {
            Stay::Loo(i) => LOOS[i] + vec2(0., 0.8),
            Stay::Basin(i) => BASINS[i].xz() - vec2([0.1, 0.45, 0.42][i], 0.),
        };
        self.player.feet = vec3(front.x, 0.01, front.y);
        self.settle(stay);
        self.tick += HOP;
        self.linger(Vec2::ZERO, false, false);
        self.player.previous = self.player.feet;
        let ina = self.ina_waits().unwrap_or_default().0;
        self.heart.companion = vec3(ina.x, 0.59, ina.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::{Door, Home, PIECES};

    fn at(x: f32, z: f32) -> Journey {
        let mut g = Journey {
            tick: 1000,
            ..default()
        };
        g.player.feet = vec3(x, 0.01, z);
        g.player.grounded = true;
        g
    }
    fn wait(g: &mut Journey, ticks: u64, stick: Vec2) {
        for _ in 0..ticks {
            g.tick += 1;
            g.linger(stick, false, false);
        }
    }
    fn press(g: &mut Journey) {
        let action = g.interaction().expect("nothing offered");
        g.tick += 1;
        if g.occupied() {
            g.linger(Vec2::ZERO, true, false);
        } else {
            g.interact(action);
        }
    }
    /// Places Leonie can stand at without touching any furniture
    fn free(p: Vec2) -> bool {
        Home::unlocked().contains(p)
            && PIECES
                .iter()
                .all(|q| ((p - q.at).abs() - q.size * 0.5).max_element() > 0.3)
    }

    #[test]
    fn everything_can_be_reached_and_the_doors_stay_usable() {
        use Interaction as I;
        for (x, z, action) in [
            (-10.35, 16.98, I::Sit(0)),
            (-10.70, 16.98, I::Flush(0)),
            (-10.02, 17.2, I::Hands(0)),
            (-11.9, 16.9, I::Door(Door::Guest)),
            (1.4, 5.78, I::Sit(1)),
            (1.05, 5.78, I::Flush(1)),
            (1.0, 6.2, I::Door(Door::Bath)),
            (1.4, 6.4, I::Door(Door::Bath)),
            (2.6, 6.1, I::Tub),
            (4.80, 6.75, I::Hands(1)),
            (-9.3, 10., I::Hands(2)),
            (5.5, 5.2, I::Shower),
        ] {
            let p = vec2(x, z);
            assert!(free(p), "{p} is blocked");
            assert_eq!(at(x, z).interaction(), Some(action), "{p}");
        }
    }

    #[test]
    fn leonie_sits_down_and_pulls_the_chain_afterwards() {
        for (i, loo) in LOOS.into_iter().enumerate() {
            let mut g = at(loo.x, loo.y + 0.78);
            let from = g.player.feet;
            press(&mut g);
            assert_eq!(g.staying(), Some(Stay::Loo(i)));
            for _ in 0..HOP {
                let was = g.player.feet;
                wait(&mut g, 1, Vec2::ZERO);
                assert!(
                    g.player.feet.distance(was) < 0.08,
                    "{was} {}",
                    g.player.feet
                );
            }
            assert!(g.player.grounded && g.settled(0.) == 1. && g.seated());
            assert!((g.player.feet.y - 0.462).abs() < 0.001 && g.player.yaw.abs() < 0.001);
            // She may stay as long as she likes.
            wait(&mut g, 3000, Vec2::ZERO);
            assert!(g.seated());
            assert_eq!(g.interaction(), Some(Interaction::Flush(i)));
            press(&mut g);
            wait(&mut g, HOP, Vec2::ZERO);
            assert!(g.staying().is_none() && g.player.feet == from && g.player.grounded);
            assert!(g.rush(i, 0.).is_some() && g.rush(1 - i, 0.).is_none());
            // The water runs off, then everything starts again. Whoever presses twice
            // must not shut the door meanwhile, but may wash her hands.
            let next = [None, Some(Interaction::Hands(0))];
            assert!(next.contains(&g.interaction()), "{:?}", g.interaction());
            g.tick += FLUSH + 1;
            assert_eq!(g.interaction(), Some(Interaction::Sit(i)));
        }
    }

    #[test]
    fn walking_on_gets_her_up_without_a_flush() {
        let mut g = at(LOOS[1].x, LOOS[1].y + 0.78);
        press(&mut g);
        // The stick is still held from the way here.
        wait(&mut g, HOP + 15, Vec2::Y);
        assert!(g.seated());
        wait(&mut g, 60 + HOP, Vec2::Y);
        assert!(g.staying().is_none() && g.rush(1, 0.).is_none());
    }

    #[test]
    fn hands_get_clean_by_themselves() {
        for (i, x, z) in [(0, -10.02, 17.2), (1, 4.8, 6.75), (2, -9.3, 10.)] {
            let mut g = at(x, z);
            press(&mut g);
            let (mut water, mut foam, mut drops) = (0, 0, 0);
            for _ in 0..HOP + WASH + HOP + 1 {
                wait(&mut g, 1, Vec2::ZERO);
                water += u32::from(g.jet(i, 0.) > 0.9);
                foam += u32::from(g.lather(i, 0.) > 0.9);
                drops += u32::from(g.shaken(i, 0.).is_some());
                assert!((0..BASINS.len()).all(|k| k == i || g.jet(k, 0.) == 0.));
            }
            assert!(g.staying().is_none() && g.player.feet == vec3(x, 0.01, z));
            assert!(water > 200 && foam > 100 && drops > 40);
            // She may also stop earlier.
            press(&mut g);
            wait(&mut g, 100, Vec2::ZERO);
            assert!(g.jet(i, 0.) == 1.);
            press(&mut g);
            assert!(g.jet(i, 0.) == 0.);
            wait(&mut g, HOP, Vec2::ZERO);
            assert!(g.staying().is_none());
        }
        // With a friend in her arms she has no hand free.
        let mut g = at(-10.02, 17.2);
        g.friends.held = Some(crate::play::Toy::Ina);
        assert!(!matches!(g.interaction(), Some(Interaction::Hands(_))));
    }

    #[test]
    fn it_rains_until_she_leaves_or_turns_it_off() {
        let mut g = at(5.5, 5.2);
        let run = |g: &mut Journey, ticks: u32| {
            for _ in 0..ticks {
                g.tick += 1;
                g.tend_shower();
            }
        };
        press(&mut g);
        run(&mut g, 80);
        assert!(g.raining(0.) == 1. && g.enjoys(0.) == 1.);
        press(&mut g);
        assert!(g.enjoys(0.) == 0.);
        run(&mut g, 50);
        assert!(g.raining(0.) == 0.);
        press(&mut g);
        run(&mut g, 80);
        g.player.feet.x = 4.8;
        run(&mut g, 1);
        assert!(g.wash.rain.is_none());
        run(&mut g, 60);
        assert!(g.raining(0.) == 0.);
    }

    #[test]
    fn ina_waits_where_there_is_room() {
        for stay in (0..LOOS.len())
            .map(Stay::Loo)
            .chain((0..BASINS.len()).map(Stay::Basin))
        {
            let mut g = at(0., 0.);
            g.stage_stay(stay);
            let p = g.ina_waits().unwrap().0;
            assert!(free(p), "{stay:?} {p}");
            assert!(p.distance(g.player.feet.xz()) > 0.7, "{stay:?} {p}");
        }
    }
}
