mod player;
use crate::bricks::Bricks;
use crate::play::{Friends, Toy, WoodCat};
use crate::{Actions, Menu, Profiles, controls::Page, jump::Jumps, settings::Aids};
use crate::{
    enchantment::{DOOR, Magic, Wonder},
    games::{Games, Sport},
    garden,
    playground::{self, Play, Playground},
    voice::Line,
    wash::Stay,
};
use avian3d::prelude::*;
use bevy::prelude::*;
use player::Player;

include!("generated/bedroom.rs");

const CENTER: Vec3 = Vec3::new(0., 0.625, 0.);
const RADIUS: f32 = 0.26;
pub(crate) const HUG_TICKS: u64 = 160;
const LAUNCH: f32 = 5.5;
const GRAVITY: f32 = 13.75;
// At 100 Hz this is the time to press again *after landing*, independent
// of the optional early press window. The top arc leaves room for the bow.
const REBOUND_TICKS: u64 = 75;
pub const MAX_BOUNCE: u8 = 5;

pub(crate) fn over_mattress(p: Vec3) -> bool {
    (-6.15..=-1.55).contains(&p.x) && (-4.2..=EDGE).contains(&p.z)
}

/// Leonie sits down on the slide after standing still for this long.
const SIT_TICKS: u8 = 12;
/// Ticks a ride over the whole slide takes after she sat down
const WHEE: f32 = 86.25;

/// Height of Leonie's feet where her round capsule rests on the slide
fn slide_floor(p: Vec3) -> Option<f32> {
    let z = p.z - EDGE;
    ((p.x - SLIDE).abs() <= 0.72 && (0. ..=RUN + 0.06).contains(&z)).then(|| {
        let slant = BED.hypot(RUN) / RUN;
        let surface = BED * 0.5 - 0.04 + 0.05 * slant - (z - RUN * 0.5) * BED / RUN;
        surface + RADIUS * (slant - 1.) + 0.01
    })
}

/// The path of a ride, `s` from the lip of the bed to the rug
fn slide_path(s: f32) -> Vec3 {
    Vec3::new(SLIDE, 0.02 + BED * (1. - s * 1.14).max(0.), EDGE + 3.92 * s)
}

/// Soft and sloped floors of the rooms. A contact of the collision alone comes
/// and goes, the feet have to stay down.
fn soft_floor(next: &mut Vec3, fall: f32) -> bool {
    if fall > 0. {
        return false;
    }
    let mut down = false;
    // The collision skin can leave the feet a few millimetres above
    // the mattress without a new contact on a horizontal step.
    if over_mattress(*next) && (BED - 0.01..=BED + 0.011).contains(&next.y) {
        next.y = BED + 0.01;
        down = true;
    }
    if crate::home::spring(*next).is_some() && (next.y - crate::home::SEAT).abs() <= 0.011 {
        next.y = crate::home::SEAT + 0.01;
        down = true;
    }
    if let Some(floor) = slide_floor(*next)
        && (floor - 0.03..=floor + 0.07).contains(&next.y)
    {
        next.y = floor;
        down = true;
    }
    if next.y <= 0.011 {
        next.y = 0.01;
        down = true;
    }
    down
}

#[derive(Default)]
pub struct Bounce {
    pub level: u8,
    pub contact: u64,
    pub origin: Vec3,
}

mod schedule;
pub(crate) use schedule::{Movement, Phase, Post};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Find,
    Carry,
    Hug,
    Follow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interaction {
    Up,
    Down,
    Slide,
    Pickup(Toy),
    /// Take something from the chest
    Chest,
    /// Put the part back into the chest
    Stow,
    /// Pick up a part of a building
    Lift(usize),
    /// Set the part where the light shows it
    Set,
    Hug,
    /// Play with Ina
    Invite(Sport),
    Leave,
    Return,
    Inspect,
    Investigate,
    BackGarden,
    /// Up to the gate with the warm wind
    Wind,
    Door(crate::home::Door),
    /// Into the foam of the tub, or out of it
    Tub,
    /// Onto one of the two toilets
    Sit(usize),
    /// Pull its chain, from the seat after getting up
    Flush(usize),
    /// Wash hands at a basin, or stop it
    Hands(usize),
    /// Turn the shower on or off
    Shower,
    /// Anything on the playground
    Play(Play),
}

const CLIMB_TICKS: u32 = 160;

#[derive(Clone, Copy)]
enum Ride {
    /// `from` is None on the bed, or the place on the slide where she sat down.
    Slide {
        start: Vec3,
        elapsed: u32,
        from: Option<f32>,
    },
    Ladder {
        bottom: Vec3,
        top: Vec3,
        progress: u32,
        up: bool,
        automatic: bool,
    },
    Play(playground::Ride),
}

#[derive(Resource)]
pub struct Journey {
    pub(crate) story: Option<crate::timeline::Run>,
    pub(crate) content: std::sync::Arc<crate::content::Book>,
    pub(crate) access: crate::props::Access,
    pub look: crate::look::Look,
    pub heart: crate::heart::Heart,
    pub player: Player,
    pub goal: Goal,
    pub friends: Friends,
    pub cat: WoodCat,
    pub bricks: Bricks,
    pub garden: garden::Garden,
    pub home: crate::home::Home,
    pub magic: Magic,
    pub passage: crate::portal::Passage,
    pub lumies: crate::lumies::Rescues,
    pub flock: crate::lumies::Flock,
    pub playground: Playground,
    pub games: Games,
    pub cuddles: crate::voice::Cuddles,
    pub climb: crate::climb::Climb,
    pub luna: crate::luna::Meeting,
    pub homes: crate::homes::Homes,
    pub bud: crate::gate::Bud,
    pub clearing: crate::glade::Clearing,
    pub owl: crate::owl::Owl,
    pub bath: crate::bath::Bath,
    pub wash: crate::wash::Wash,
    pub guide: Option<(u64, Vec3)>,
    pub sparks: [bool; 5],
    pub tick: u64,
    pub hug_start: u64,
    pub last_spark: Option<(u64, Vec3)>,
}
impl Default for Journey {
    fn default() -> Self {
        Self {
            story: None,
            content: crate::content::packaged()
                .expect("checked at startup")
                .clone(),
            access: default(),
            look: default(),
            heart: default(),
            player: default(),
            goal: Goal::Find,
            friends: default(),
            cat: default(),
            bricks: default(),
            garden: default(),
            home: default(),
            magic: default(),
            passage: default(),
            lumies: default(),
            flock: default(),
            playground: default(),
            games: default(),
            cuddles: default(),
            climb: default(),
            luna: default(),
            homes: default(),
            bud: default(),
            clearing: default(),
            owl: default(),
            bath: default(),
            wash: default(),
            guide: None,
            sparks: [false; 5],
            tick: 0,
            hug_start: 0,
            last_spark: None,
        }
    }
}
/// Below the loft bed and in its narrow entrance she crawls.
pub(crate) fn low_roof(p: Vec2) -> bool {
    let side = (p.x - DEN).abs();
    side < 0.73 && p.y < EDGE + 0.52 || side < 2.3 && p.y < EDGE - 0.1
}

impl Journey {
    pub fn slide_progress(&self) -> Option<f32> {
        match self.player.ride {
            Some(Ride::Slide {
                elapsed,
                from: Some(s),
                ..
            }) => {
                // Sit down quickly, then continue the pose of the whole ride.
                let sit = (elapsed as f32 / 22.).min(1.);
                let s = (s + (elapsed as f32 / WHEE).powi(2)).min(1.);
                Some(sit * (0.25 + 0.75 * s.sqrt()))
            }
            Some(Ride::Slide { elapsed, .. }) => Some(elapsed as f32 / 115.),
            _ => None,
        }
    }
    pub fn riding(&self) -> Option<Interaction> {
        self.player.ride.map(|r| match r {
            Ride::Slide { .. } => Interaction::Slide,
            Ride::Ladder { up: true, .. } => Interaction::Up,
            Ride::Ladder { up: false, .. } => Interaction::Down,
            Ride::Play(ride) => Interaction::Play(ride.kind),
        })
    }
    /// The toy of the playground that carries Leonie
    pub fn play_ride(&self) -> Option<playground::Ride> {
        match self.player.ride {
            Some(Ride::Play(ride)) => Some(ride),
            _ => None,
        }
    }
    /// Hands and feet on rungs, here or in the bedroom
    pub fn climbing(&self) -> bool {
        match self.riding() {
            Some(Interaction::Up | Interaction::Down) => true,
            Some(Interaction::Play(toy)) => toy.climbs(),
            _ => false,
        }
    }
    /// Off a toy and through the air. The speed stays until she lands.
    pub fn leap(&mut self, velocity: Vec3) {
        self.player.leap(velocity);
        self.playground.fling = velocity.xz();
        self.heart.air_used = false;
    }
    /// Something else moves her from here on.
    pub(crate) fn halt(&mut self) {
        self.player.halt();
        self.magic.slamming = false;
    }
    /// She sinks no faster than this.
    pub(crate) fn brake(&mut self, fastest: f32) {
        self.player.velocity.y = self.player.velocity.y.max(-fastest);
    }
    /// Really in the air, not just a moment between two contacts at an edge
    pub fn airborne(&self) -> bool {
        !self.player.grounded && (self.player.air > 6 || self.player.velocity.y > 1.)
    }
    pub fn outside(&self) -> bool {
        !matches!(
            self.location().place,
            crate::location::Place::Room | crate::location::Place::Home
        )
    }
    pub fn crawling(&self) -> bool {
        !self.outside()
            && self.player.feet.y < 0.25
            && self.player.ride.is_none()
            && low_roof(self.player.feet.xz())
    }
    /// Whether she carries a friend or a building brick, in the den on her back
    pub fn loaded(&self) -> bool {
        self.friends.held.is_some() || self.bricks.carried.is_some()
    }
    pub fn inside(&self) -> bool {
        self.player.feet.xz().distance(TENT.xz()) < 1.78
    }
    pub fn on_bed(&self) -> bool {
        self.player.feet.y > BED - 0.1 && over_mattress(self.player.feet)
    }
    pub fn interaction(&self) -> Option<Interaction> {
        self.usual_interaction().filter(|a| self.allowed(*a))
    }
    fn usual_interaction(&self) -> Option<Interaction> {
        if self.on_stage()
            || self.player.ride.is_some()
            || !self.player.grounded
            || self.goal == Goal::Hug
        {
            return None;
        }
        if self.passage.start().is_some() {
            return None;
        }
        if self.in_foam() {
            return Some(Interaction::Tub);
        }
        if self.staying().is_some() {
            return self.getting_up();
        }
        let low = self.player.feet.y < 0.2;
        if self.passage.island() && low && self.nearby(crate::portal::BACK, 1.14) {
            return (!self.access.garden_blocked).then_some(Interaction::BackGarden);
        }
        // Right at a basin, a toilet, the shower or the tub they come before a game that
        // was chosen on the way, and the door is farther away than they are.
        let washing = self.washing();
        if self.wants_to_play() && (washing.is_none() || self.asked_again()) {
            return Some(self.invitation());
        }
        if self.in_the_wind() {
            return Some(Interaction::Wind);
        }
        if washing.is_none()
            && !self.by_rushing_water()
            && let Some(d) = self.home_door()
        {
            return Some(Interaction::Door(d));
        }
        if self.bricks.carried.is_some() {
            return if self.at_chest() {
                Some(Interaction::Stow)
            } else {
                self.bricks.preview.map(|_| Interaction::Set)
            };
        }
        if self.outside() {
            if self.player.feet.xz().distance(garden::GATE.xz()) < 1.22 {
                return Some(Interaction::Return);
            }
            if self.awake() && self.friends.held.is_none() {
                if self.magic.acting(self.tick) {
                    return None;
                }
                if self.nearby(DOOR, 1.82) && self.friends.choice(self.player.feet).is_none() {
                    return Some(Interaction::Investigate);
                }
            }
            if !self.awake()
                && self.garden.complete(self.tick)
                && self.player.feet.xz().distance(garden::STONE.xz()) < 1.6
            {
                return Some(Interaction::Inspect);
            }
        }
        if self.guide.is_some() && self.player.feet.xz().distance(EXIT.xz()) < 1.38 {
            return Some(Interaction::Leave);
        }
        // A friend placed at the top of the ladder must still be retrievable. In
        // the sandbox the marked spot decides.
        if !self.in_round()
            && let Some(toy) = self.friends.target(self.player.feet, self.sand_marker(), 0)
        {
            return Some(Interaction::Pickup(toy));
        }
        if self.crawling() {
            return None;
        }
        if let Some(toy) = self.play_choice() {
            return Some(Interaction::Play(toy));
        }
        if washing.is_some() {
            return washing;
        }
        self.traversal()
            .or_else(|| self.friends.held.map(|_| Interaction::Hug))
            .or_else(|| self.at_chest().then_some(Interaction::Chest))
            .or_else(|| {
                (!self.outside())
                    .then(|| self.bricks.within_reach(&self.around()))
                    .flatten()
                    .map(Interaction::Lift)
            })
            .or_else(|| {
                (self.awake() && self.player.feet.distance(self.heart.companion) < 1.9)
                    .then(|| self.invitation())
            })
    }
    fn traversal(&self) -> Option<Interaction> {
        if self.scene().is_some()
            || self.player.ride.is_some()
            || !self.player.grounded
            || self.goal == Goal::Hug
        {
            return None;
        }
        if self.crawling() {
            return None;
        }
        let near = |x, z| self.player.feet.xz().distance(Vec2::new(x, z));
        let aligned = (self.player.feet.x - LADDER).abs() <= 0.72;
        if self.on_bed() {
            if near(SLIDE, EDGE - 0.3) < 1.32 {
                return Some(Interaction::Slide);
            }
            if aligned && near(LADDER, EDGE - 0.3) < 1.32 {
                return Some(Interaction::Down);
            }
        }
        if aligned && self.player.feet.z <= EDGE + 1.0 && near(LADDER, EDGE + 0.52) < 1.0 {
            return Some(Interaction::Up);
        }
        None
    }
    fn free_goal(&self) -> Goal {
        if self.guide.is_some() {
            Goal::Follow
        } else if self.friends.held.is_some() {
            Goal::Carry
        } else {
            Goal::Find
        }
    }
    fn finish_hug(&mut self) {
        if self.friends.held == Some(Toy::Ina) && self.guide.is_none() {
            self.guide = Some((self.tick, self.player.feet));
        }
        self.goal = self.free_goal();
    }
    fn place_toy(&mut self) {
        self.friends.put_down(
            self.player.feet,
            self.player.yaw,
            self.cat.position,
            &self.bricks,
        );
        self.bricks.dirty = true;
        self.goal = self.free_goal();
    }
    fn cross_door(&mut self, outside: bool) {
        if !self.awake() && self.friends.held != Some(Toy::Ina) {
            self.place_toy();
            self.friends.pickup(Toy::Ina);
        }
        self.magic.press = None;
        self.look = default();
        self.player.feet = if outside {
            garden::GATE - Vec3::Z * 1.65
        } else {
            EXIT + Vec3::Z * 1.7
        } + Vec3::Y * 0.01;
        self.player.previous = self.player.feet;
        self.player.speed = 0.;
        self.player.yaw = if outside { std::f32::consts::PI } else { 0. };
        // In a round Ina has a way of her own.
        if self.awake() && !self.in_round() {
            self.heart.companion = self.player.feet + vec3(0.78, 0.58, 0.);
        }
        self.goal = Goal::Follow;
        self.guide = Some((self.tick, self.player.feet));
    }
    pub(crate) fn interact(&mut self, action: Interaction) {
        self.player.velocity = Vec3::ZERO;
        self.player.jumps.clear();
        self.player.bounce = default();
        match action {
            Interaction::Chest => self.bricks.fetch(),
            Interaction::Lift(i) => self.bricks.take(i),
            Interaction::Stow => self.bricks.stow(self.carried_brick(), self.tick),
            Interaction::Set => {
                self.bricks.set(self.carried_brick(), self.tick);
            }
            Interaction::Pickup(toy) => {
                self.friends.pickup(toy);
                self.bricks.dirty = true;
                self.goal = self.free_goal();
                self.player.yaw = 0.;
            }
            Interaction::Hug => {
                self.goal = Goal::Hug;
                self.hug_start = self.tick;
                // The first words belong to the story.
                let first = match self.friends.held {
                    _ if self.awake() => None,
                    Some(Toy::Ina) | None => Some(Line::Love),
                    _ => Some(Line::Missed),
                };
                self.cuddles.next(first, self.tick);
                self.magic.cuddle = self.awake() && self.friends.held.is_none();
                self.magic.press = None;
                self.player.yaw = self.look.bearing();
            }
            Interaction::Invite(sport) => self.begin_round(sport),
            Interaction::Door(d) => self.home.toggle(d),
            Interaction::Tub if self.in_foam() => self.hop_out(Vec2::ZERO),
            Interaction::Tub => self.hop_in(),
            Interaction::Sit(i) => self.settle(Stay::Loo(i)),
            Interaction::Flush(i) => self.flush(i),
            Interaction::Hands(i) => self.settle(Stay::Basin(i)),
            Interaction::Shower => self.turn_shower(),
            Interaction::BackGarden => self.return_to_garden(),
            Interaction::Wind => self.take_the_wind(),
            Interaction::Leave => self.cross_door(true),
            Interaction::Return => self.cross_door(false),
            Interaction::Inspect => self.start_scene(),
            Interaction::Investigate => self.discover(Wonder::Door),
            Interaction::Slide => {
                self.player.ride = Some(Ride::Slide {
                    start: self.player.feet,
                    elapsed: 0,
                    from: None,
                })
            }
            Interaction::Up | Interaction::Down => self.mount(action, true),
            Interaction::Play(toy) => self.play(toy, true),
        }
    }

    fn play(&mut self, toy: Play, automatic: bool) {
        self.player.velocity = Vec3::ZERO;
        self.player.jumps.clear();
        self.player.bounce = default();
        self.player.ride = Some(Ride::Play(self.play_start(toy, automatic)));
    }

    fn mount(&mut self, action: Interaction, automatic: bool) {
        let up = action == Interaction::Up;
        self.player.velocity = Vec3::ZERO;
        self.player.speed = 0.;
        self.player.jumps.clear();
        self.player.bounce = default();
        // Keep the exact entry point so reversing the first step never teleports Leonie.
        self.player.ride = Some(Ride::Ladder {
            bottom: if up {
                self.player.feet
            } else {
                Vec3::new(LADDER, 0.01, EDGE + 0.73)
            },
            top: if up {
                Vec3::new(LADDER, BED + 0.01, EDGE - 0.45)
            } else {
                self.player.feet
            },
            progress: if up { 0 } else { CLIMB_TICKS },
            up,
            automatic,
        });
        self.player.yaw = std::f32::consts::PI;
    }

    fn approach_ladder(&mut self, direction: Vec2) -> bool {
        if direction.y.abs() < 0.35 || direction.x.abs() > direction.y.abs() {
            return false;
        }
        let action = if direction.y < 0. {
            Interaction::Up
        } else {
            Interaction::Down
        };
        if self.traversal() != Some(action) {
            return false;
        }
        self.mount(action, false);
        true
    }

    /// Without the stick Leonie sits down on the slide and slides off. She can
    /// run up as long as the player wants her to.
    fn settle_on_slide(&mut self, direction: Vec2) -> bool {
        let on = self.player.grounded
            && !self.outside()
            && (0.12..3.2).contains(&(self.player.feet.z - EDGE))
            && slide_floor(self.player.feet).is_some_and(|y| (self.player.feet.y - y).abs() < 0.08);
        if !on || direction.length() > 0.2 {
            self.player.still = 0;
            return false;
        }
        self.player.still += 1;
        if self.player.still < SIT_TICKS {
            return false;
        }
        self.player.still = 0;
        self.player.velocity = Vec3::ZERO;
        self.player.jumps.clear();
        self.player.bounce = default();
        self.player.ride = Some(Ride::Slide {
            start: self.player.feet,
            elapsed: 0,
            from: Some((self.player.feet.z - EDGE) / 3.92),
        });
        true
    }

    /// Puts Leonie on a toy for the gallery and lets `ticks` pass.
    #[cfg(any(test, feature = "playtest"))]
    pub fn stage(&mut self, toy: Play, ticks: u32, stick: Vec2) {
        self.player.grounded = true;
        self.playground.sand.spot = Some(vec2(0.35, 0.2));
        self.play(toy, true);
        for _ in 0..ticks {
            self.tick += 1;
            self.player.previous = self.player.feet;
            if let Some(Ride::Play(ride)) = self.player.ride {
                self.player.ride = self.play_on(ride, stick, false, false).map(Ride::Play);
            }
            self.play_along();
            self.follow();
        }
    }
    fn traverse(&mut self, ride: Ride, input_y: f32, interact: bool) {
        match ride {
            Ride::Play(_) => unreachable!("moved by the playground"),
            Ride::Slide {
                start,
                elapsed,
                from: Some(from),
            } => {
                let elapsed = elapsed + 1;
                let s = (from + (elapsed as f32 / WHEE).powi(2)).min(1.);
                // From wherever she stood into the middle of the slide
                let rest = (1. - elapsed as f32 / 22.).max(0.);
                let shift = start - slide_path(from);
                self.player.feet = slide_path(s) + shift * rest * rest * (3. - 2. * rest);
                self.player.yaw -= self.player.yaw.sin().atan2(self.player.yaw.cos()) * 0.2;
                self.player.speed = 0.;
                self.player.ride = (s < 1.).then_some(Ride::Slide {
                    start,
                    elapsed,
                    from: Some(from),
                });
                if s >= 1. {
                    self.player.yaw = 0.;
                }
            }
            Ride::Slide { start, elapsed, .. } => {
                let elapsed = elapsed + 1;
                let t = (elapsed as f32 / 115.).min(1.);
                let lip = Vec3::new(SLIDE, BED + 0.04, EDGE);
                self.player.feet = if t < 0.25 {
                    start.lerp(lip, t * 4.)
                } else {
                    slide_path(((t - 0.25) / 0.75).powi(2))
                };
                self.player.yaw = 0.;
                self.player.speed = 0.;
                self.player.ride = (t < 1.).then_some(Ride::Slide {
                    start,
                    elapsed,
                    from: None,
                });
            }
            Ride::Ladder {
                bottom,
                top,
                mut progress,
                mut up,
                mut automatic,
            } => {
                if input_y.abs() >= 0.25 {
                    let heading_up = input_y < 0.;
                    if heading_up != up {
                        automatic = false;
                    }
                    up = heading_up;
                } else if !automatic && !interact {
                    return;
                }
                automatic |= interact;
                progress = if up {
                    (progress + 1).min(CLIMB_TICKS)
                } else {
                    progress.saturating_sub(1)
                };
                let foot = Vec3::new(LADDER, 0.02, EDGE + 0.42);
                let lip = Vec3::new(LADDER, BED + 0.03, EDGE + 0.42);
                let t = progress as f32 / CLIMB_TICKS as f32;
                self.player.feet = if t < 0.15 {
                    bottom.lerp(foot, t / 0.15)
                } else if t <= 0.8 {
                    foot.lerp(lip, (t - 0.15) / 0.65)
                } else {
                    lip.lerp(top, (t - 0.8) / 0.2)
                };
                self.player.step = self.player.feet.y / 0.37 * std::f32::consts::PI;
                self.player.ride =
                    (progress > 0 && progress < CLIMB_TICKS).then_some(Ride::Ladder {
                        bottom,
                        top,
                        progress,
                        up,
                        automatic,
                    });
            }
        }
    }

    fn on_cushion(&self) -> bool {
        self.player.grounded
            && ((over_mattress(self.player.feet) && (self.player.feet.y - BED).abs() < 0.04)
                || (crate::home::spring(self.player.feet).is_some()
                    && (self.player.feet.y - crate::home::SEAT).abs() < 0.04))
    }

    fn launch(&mut self) {
        if self.enchanted() && self.player.grounded {
            self.magic.spring = garden::cap(self.player.feet);
        }
        self.player.velocity.y =
            if self.enchanted() && self.player.grounded && self.magic.spring.is_some() {
                (2. * GRAVITY * 1.72).sqrt()
            } else if self.on_cushion() {
                let level = (self.player.bounce.level + 1).min(MAX_BOUNCE);
                self.player.bounce = Bounce {
                    level,
                    contact: self.tick,
                    origin: self.player.feet,
                };
                let height = 1.0 + 0.25 * f32::from(level);
                (2. * GRAVITY * height).sqrt()
            } else if self.player.grounded && self.on_blossom() {
                (2. * GRAVITY * crate::climb::SPRING).sqrt()
            } else {
                // A late jump off the edge is still an ordinary jump.
                self.player.bounce = default();
                LAUNCH
            };
        self.player.grounded = false;
    }

    #[cfg(test)]
    pub fn ride_for_test(&mut self, ride: Option<playground::Ride>) {
        self.player.ride = ride.map(Ride::Play);
    }
    #[cfg(test)]
    pub fn advance_for_test(&mut self, dir: Vec2, sweep: impl FnOnce(Vec3, Vec3) -> (Vec3, bool)) {
        self.advance(dir, None, Aids::default(), 0.01, sweep);
    }

    pub(crate) fn advance(
        &mut self,
        dir: Vec2,
        pressed: Option<u64>,
        aids: Aids,
        dt: f32,
        sweep: impl FnOnce(Vec3, Vec3) -> (Vec3, bool),
    ) {
        if self.player.grounded && self.tick - self.player.bounce.contact > REBOUND_TICKS {
            self.player.bounce = default();
        }
        let crawl = self.crawling();
        // The curtain panels are out of frame inside the den. Slide along them
        // towards the gap while the player holds 'out', without taking over steering.
        let mut dir = dir;
        let towards_gap = DEN - self.player.feet.x;
        if crawl
            && self.player.feet.z > EDGE - 0.64
            && dir.y > 0.25
            && dir.x.abs() < 0.24
            && towards_gap.abs() > 0.34
        {
            dir = Vec2::new(towards_gap.signum(), 0.45) * dir.y * 0.9;
        }
        let mut v = Vec3::new(dir.x, 0., dir.y) * if crawl { 2.1 } else { 5. };
        // A leap from the swing carries on while she steers.
        let fling = &mut self.playground.fling;
        if self.player.grounded {
            *fling = Vec2::ZERO;
        }
        *fling *= 1. - 0.45 * dt;
        v = (v + vec3(fling.x, 0., fling.y)).clamp_length_max(7.5);
        if crawl {
            self.player.jumps.clear();
        }
        self.player.velocity.x = v.x;
        self.player.velocity.z = v.z;
        let air_available = self.awake() && !self.heart.air_used;
        if !crawl
            && !self.magic.slamming
            && let Some(press_tick) = pressed
            && let Some(takeoff) =
                self.player
                    .jumps
                    .press(press_tick, self.player.grounded, air_available, aids)
        {
            if takeoff == crate::jump::Takeoff::Air {
                self.heart.air_used = true;
                if let Some(i) = self.magic.spring {
                    self.magic.sprung_from = i;
                    self.discover(Wonder::Spring);
                }
            }
            self.launch();
        }
        if self.magic.slamming {
            self.player.velocity.y = -11.;
        } else if self.wears_hat() && self.heart.glide && !self.player.grounded {
            if self.player.velocity.y < -0.5 && self.enchanted() && self.nearby(garden::POND, 2.4) {
                self.discover(Wonder::Bubbles);
            }
            self.player.velocity.y = self.player.velocity.y.max(-1.5);
        }
        let was_grounded = self.player.grounded;
        self.player.velocity.y -= GRAVITY * dt * 0.5;
        let previous_height = self.player.feet.y;
        let (feet, land) = sweep(self.player.feet, self.player.velocity);
        let was_inside = self.inside();
        self.player.feet = feet;
        if !was_inside && self.inside() {
            self.friends.enter_tent();
        }
        self.player.velocity.y -= GRAVITY * dt * 0.5;
        self.player.grounded = land && self.player.velocity.y <= 0.;
        self.player.air = if self.player.grounded {
            0
        } else {
            self.player.air.saturating_add(1)
        };
        if self.outside() && !self.at_tree() && !self.passage.glade() {
            // The soft cap lifts a walker up. Only a descent from above its
            // surface counts, even if a floor contact flickered on the way.
            let landed = self.player.grounded
                && !was_grounded
                && previous_height > garden::floor(self.player.feet) + 0.01;
            self.garden.visit(self.player.feet, self.tick, landed);
        }
        if self.player.bounce.level > 0 {
            if !(over_mattress(self.player.feet) || crate::home::spring(self.player.feet).is_some())
                || (self.player.grounded && !self.on_cushion())
            {
                self.player.bounce = default();
            } else if self.player.grounded && !was_grounded {
                self.player.bounce.contact = self.tick;
            }
        }
        if self.player.grounded {
            if self.magic.slamming {
                self.magic.slamming = false;
                self.magic.impact = Some((self.tick, self.player.feet));
                if self.nearby(garden::CARROT, 1.85) {
                    self.discover(Wonder::Roots);
                }
                self.knock_down(crate::bricks::STOMP);
                self.sand_flatten();
            }
            self.magic.spring = None;
            self.player.velocity.y = 0.;
            self.heart.air_used = false;
            if !was_grounded && !self.crawling() && self.player.jumps.land(self.tick, aids) {
                self.launch();
            }
        } else if was_grounded {
            self.player.jumps.left_edge(self.tick, aids);
        }
        self.player.speed = v.length();
        if self.player.speed > 0.1 {
            let angle = v.x.atan2(v.z) - self.player.yaw;
            self.player.yaw += angle.sin().atan2(angle.cos()) * 0.23;
            self.player.step += self.player.speed * dt * 3.2;
        }
        for (i, p) in SPARKS.iter().enumerate() {
            if !self.sparks[i] && (self.player.feet + Vec3::Y * 0.4).distance(*p) < 0.77 {
                self.sparks[i] = true;
                self.last_spark = Some((self.tick, *p));
            }
        }
    }
}

/// One synchronous action. Forced scenes, riding and interactions can consume
/// the tick before walking. The adapter supplies the physical sweep, in metres.
impl Journey {
    // Reuse every actor path and marker. The fixed schedule owns audio and
    // persistence, so walking the remaining ticks cannot issue skipped cues.
    pub(crate) fn story_tick(&mut self) {
        debug_assert!(self.story.is_some());
        step(self, &Actions::default(), Aids::default(), 0.01, |_, _| {
            unreachable!("no physics during a scene")
        });
        self.finish_tick(&crate::intent::Intent::Automatic, false);
    }
    fn finish_tick(&mut self, ina: &crate::intent::Intent, charge: bool) {
        self.play_along();
        self.play_round();
        self.follow_with(ina);
        self.flutter();
        self.live_owl();
        self.build(charge);
    }
}

fn step(
    game: &mut Journey,
    input: &Actions,
    aids: Aids,
    dt: f32,
    sweep: impl FnOnce(Vec3, Vec3) -> (Vec3, bool),
) {
    let direction = game.steer(input.direction, input.look, input.center, dt);
    let Actions {
        jump,
        mut interact,
        mut slam,
        mut place,
        mut cycle,
        ..
    } = *input;
    let (mut direction, mut jump) = (direction, jump);
    // She keeps her eyes shut or walks into Ina's arms.
    if let Some(way) = game.led() {
        direction = way;
        jump = None;
        (interact, slam, place, cycle) = default();
    }
    game.player.previous = game.player.feet;
    game.cat.previous = game.cat.position;
    game.tick += 1;
    let position = game.player.feet.xz();
    game.home.step(position);
    game.tend_shower();
    if let Some(run) = game.story {
        game.direct(game.tick - run.start);
        return;
    }
    if let Some(t) = game.travel_time() {
        game.player.velocity = Vec3::ZERO;
        game.travel_step(t, input.direction);
        return;
    }
    if game.climb.lifted() {
        game.drift_back();
        return;
    }
    if game.rising() {
        game.rise();
        return;
    }
    direction = game.try_blossom(direction);
    if game.passing().is_some() {
        game.pass();
        return;
    }
    game.try_hill();
    if game.story.is_none() {
        game.try_meeting();
    }
    if game.story.is_none() {
        game.try_moving();
    }
    if game.story.is_some() {
        game.direct(0);
        return;
    }
    if game.owl_scene().is_some() {
        game.watch_owl();
        return;
    }
    game.visit_luna();
    game.heart.glide = input.glide;
    if slam && game.can_stomp() {
        game.magic.slamming = true;
        game.player.jumps.clear();
    }
    use crate::actions::Secondary;
    let secondary = game.secondary();
    let free = secondary == Some(Secondary::Cast);
    if place && free {
        game.magic.press = Some(game.tick);
        game.wave(false);
    }
    if !free || !input.charge {
        game.magic.press = None;
    }
    if game
        .magic
        .press
        .is_some_and(|start| game.content.stone.charged_at(game.tick - start))
    {
        game.wave(true);
        // A tap only shines. The big wave takes some time, so nobody loses a
        // tower by accident.
        let blast = game.content.stone.blast;
        game.knock_down(blast);
    }
    if game.bathing() {
        game.bathe(direction, interact || jump.is_some());
        return;
    }
    if game.staying().is_some() {
        game.linger(direction, interact, jump.is_some());
        return;
    }
    if let Some(Ride::Play(ride)) = game.player.ride {
        let next = game.play_on(ride, input.direction, interact, jump.is_some());
        game.player.ride = next.map(Ride::Play);
        return;
    }
    if let Some(ride) = game.player.ride {
        game.traverse(ride, input.direction.y, interact);
        return;
    }
    if game.goal == Goal::Hug {
        game.player.speed = 0.;
        game.magic.cuddle &= input.embrace;
        if game.magic.cuddle && game.content.stone.charged_at(game.tick - game.hug_start) {
            game.wave(true);
            if game.nearby(garden::PICNIC, 1.88) {
                game.discover(Wonder::Picnic);
            }
        }
        if game.tick - game.hug_start >= HUG_TICKS {
            game.finish_hug();
        }
        game.try_gate();
        return;
    }
    if place {
        match secondary {
            Some(Secondary::Set) => {
                game.interact(Interaction::Set);
                return;
            }
            Some(Secondary::PutDown) => {
                game.place_toy();
                return;
            }
            _ => {}
        }
    }
    if cycle != 0
        && let Some(target) = game.available().cycle
    {
        game.cycle_target(target, cycle);
    }
    if interact && let Some(action) = game.available().primary {
        game.interact(action);
        return;
    }
    if jump.is_none() && game.bricks.carried.is_none() && game.approach_ladder(direction) {
        return;
    }
    if jump.is_none() && game.settle_on_slide(direction) {
        return;
    }
    if jump.is_none() {
        if let Some(toy) = game.play_approach(direction) {
            game.play(toy, false);
            return;
        }
        if game.play_sit(direction) {
            game.play(Play::Chute, true);
            return;
        }
    }
    let direction = if jump.is_none() {
        game.lean_on_bricks(direction, dt)
    } else {
        direction
    };
    if game.passage.island() {
        game.walk_island(direction, jump, aids, dt);
        return;
    }
    if game.passage.glade() {
        game.walk_glade(direction, jump, aids, dt);
        return;
    }
    let was_outside = game.outside();
    let stood = game.player.grounded;
    let home = game.walkable_home();
    game.advance(direction, jump, aids, dt, |feet, v| {
        let (mut next, mut grounded) = sweep(feet, v);
        next = home.constrain(feet, next);
        if garden::outdoors(next) {
            // Soft caps: walk on from any side and jump in place, or land from a distance.
            // On the slopes of the playground the feet stay down.
            let floor = garden::floor(next) + 0.01;
            let slack = if stood && playground::area(next) {
                0.09
            } else {
                0.001
            };
            if next.y <= floor + slack && v.y <= 0. {
                next.y = floor;
                grounded = true;
            }
            return (next, grounded);
        }
        grounded |= soft_floor(&mut next, v.y);
        (next, grounded)
    });
    game.sink_in();
    if was_outside != game.outside() {
        if game.outside() && !game.awake() && game.friends.held != Some(Toy::Ina) {
            game.place_toy();
            game.friends.pickup(Toy::Ina);
        }
        game.guide = Some((game.tick, game.player.feet));
        game.goal = Goal::Follow;
        game.magic.press = None;
    }
    if game.may_travel() {
        game.try_portal(direction);
    }
    if game.player.grounded {
        game.cat.push(
            game.player.previous,
            game.player.feet,
            game.tick,
            &game.friends,
            &game.bricks,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_soft_step_up_is_not_a_puzzle_landing() {
        let mut j = Journey {
            player: Player {
                feet: garden::CAPS[0].with_y(0.01),
                grounded: false,
                ..default()
            },
            ..default()
        };
        let land = |_: Vec3, _: Vec3| (garden::CAPS[0] + Vec3::Y * 0.01, true);
        j.advance(Vec2::ZERO, None, default(), 0.01, land);
        assert!(j.player.grounded && j.garden.lit[0].is_none());
        j.player.feet.y += 0.03;
        j.player.grounded = false;
        j.advance(Vec2::ZERO, None, default(), 0.01, land);
        assert!(j.garden.lit[0].is_some());
    }

    #[test]
    fn sofa_and_big_bed_have_their_own_springs_and_accept_a_toy() {
        use crate::home::{BIG_BED, SEAT, SOFA, Spring, spring};
        for (at, soft) in [(SOFA, Spring::Sofa), (BIG_BED, Spring::BigBed)] {
            let mut j = Journey {
                player: Player {
                    feet: vec3(at.x, SEAT + 0.01, at.y),
                    ..default()
                },
                ..default()
            };
            assert_eq!(spring(j.player.feet), Some(soft));
            j.friends.pickup(Toy::Cat);
            j.place_toy();
            assert_eq!(j.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            j.launch();
            assert_eq!(j.player.bounce.level, 1);
            assert!(!j.on_bed());
        }
    }

    #[test]
    fn a_toy_sits_on_the_pillow_and_is_out_of_sight_with_the_room() {
        use crate::home::{BIG_BED, Home, SEAT};
        let mut j = Journey {
            player: Player {
                feet: vec3(BIG_BED.x, SEAT + 0.01, BIG_BED.y - 0.45),
                yaw: std::f32::consts::PI,
                ..default()
            },
            home: Home::unlocked(),
            ..default()
        };
        j.friends.pickup(Toy::Cat);
        j.place_toy();
        let spot = j.friends.placed[Toy::Cat as usize].unwrap();
        assert!((spot.y - SEAT - 0.16).abs() < 0.001, "{spot}");
        assert!(crate::home::building_ground(spot.xz()).is_none());
        assert_eq!(j.interaction(), Some(Interaction::Pickup(Toy::Cat)));
        assert!(!j.stowed(spot.xz()));
        j.player.feet = vec3(-1.9, 0.01, 6.);
        assert!(!j.stowed(spot.xz()));
        j.home = Home::default();
        assert!(j.stowed(spot.xz()) && !j.stowed(j.player.feet.xz()));
        j.player.feet = vec3(-9.6, 0.01, 9.6);
        j.home = Home::unlocked();
        assert!(j.stowed(spot.xz()));
    }

    #[test]
    fn both_paths_end_on_rug_and_ladder_returns_to_bed() {
        for action in [Interaction::Slide, Interaction::Down] {
            let mut j = Journey::default();
            j.interact(action);
            while let Some(r) = j.player.ride {
                j.traverse(r, 0., false);
            }
            assert!(j.player.feet.y < 0.04);
            if action == Interaction::Down {
                assert_eq!(j.interaction(), Some(Interaction::Up));
                j.interact(Interaction::Up);
                while let Some(r) = j.player.ride {
                    j.traverse(r, 0., false);
                }
                assert!(j.on_bed());
            }
        }
    }
    #[test]
    fn climb_stops_reverses_and_dismounts_at_both_ends() {
        let mut j = Journey {
            player: Player {
                feet: Vec3::new(LADDER, 0.01, EDGE + 0.8),
                ..default()
            },
            ..default()
        };
        assert!(!j.approach_ladder(Vec2::Y));
        assert!(j.approach_ladder(Vec2::NEG_Y));
        for _ in 0..80 {
            j.traverse(j.player.ride.unwrap(), -1., false);
        }
        let mid = j.player.feet;
        assert!((mid.y - BED * 0.5).abs() < 0.15);
        for _ in 0..70 {
            j.traverse(j.player.ride.unwrap(), 0., false);
        }
        assert_eq!(j.player.feet, mid);
        j.traverse(j.player.ride.unwrap(), 1., false);
        assert!(j.player.feet.y < mid.y);
        j.traverse(j.player.ride.unwrap(), -1., false);
        assert_eq!(j.player.feet, mid);
        for _ in 0..80 {
            j.traverse(j.player.ride.unwrap(), -1., false);
        }
        assert!(j.on_bed() && j.riding().is_none());
        assert!(j.approach_ladder(Vec2::Y));
        for _ in 0..CLIMB_TICKS {
            j.traverse(j.player.ride.unwrap(), 1., false);
        }
        assert_eq!(j.interaction(), Some(Interaction::Up));
        assert!(j.player.feet.y < 0.04);
    }

    #[test]
    fn carrying_ina_keeps_ladder_available() {
        let mut j = Journey {
            player: Player {
                feet: Vec3::new(LADDER, 0.01, EDGE + 0.75),

                ..default()
            },
            goal: Goal::Carry,
            ..default()
        };
        j.friends.pickup(Toy::Ina);
        assert_eq!(j.interaction(), Some(Interaction::Up));
        assert!(j.approach_ladder(Vec2::NEG_Y));
        for _ in 0..CLIMB_TICKS {
            j.traverse(j.player.ride.unwrap(), -1., false);
        }
        assert_eq!(j.interaction(), Some(Interaction::Down));
        assert_eq!(j.goal, Goal::Carry);
        j.player.feet.x = SPAWN.x;
        assert_eq!(j.interaction(), Some(Interaction::Hug));
    }
    #[test]
    fn tent_visits_start_one_forward_press_before_ina() {
        let mut j = Journey::default();
        let walk_to = |j: &mut Journey, feet| {
            j.advance(Vec2::ZERO, None, Aids::default(), 0.01, |_, _| (feet, true));
        };
        walk_to(&mut j, TENT + Vec3::Z);
        assert_eq!(j.interaction(), Some(Interaction::Pickup(Toy::Cat)));
        j.friends.cycle(j.player.feet, 1);
        walk_to(&mut j, TENT);
        assert_eq!(j.interaction(), Some(Interaction::Pickup(Toy::Ina)));
        walk_to(&mut j, TENT + 2. * Vec3::Z);
        walk_to(&mut j, TENT);
        assert_eq!(j.interaction(), Some(Interaction::Pickup(Toy::Cat)));
        j.friends.cycle(j.player.feet, 1);
        assert_eq!(j.interaction(), Some(Interaction::Pickup(Toy::Ina)));
    }

    #[test]
    fn moved_toys_are_skipped_when_learning_to_select_ina() {
        let mut friends = Friends::default();
        friends.placed[Toy::Cat as usize] = Some(Vec3::ZERO);
        assert_eq!(friends.choice(TENT), Some(Toy::Chick));
        assert_eq!(friends.next_choice(TENT, 1), Some(Toy::Ina));
        friends.placed[Toy::Ina as usize] = Some(Vec3::Z);
        assert_eq!(friends.next_choice(TENT, 1), Some(Toy::Bird));
    }

    #[test]
    fn every_friend_can_be_chosen_hugged_placed_and_retrieved() {
        let tent = TENT + Vec3::Z;
        let mut order = Toy::ALL;
        order.rotate_right(1); // The cat precedes Ina.
        for (steps, toy) in order.into_iter().enumerate() {
            let mut j = Journey {
                player: Player {
                    feet: tent,
                    ..default()
                },
                ..default()
            };
            for _ in 0..steps {
                j.friends.cycle(tent, 1);
            }
            let pickup = Interaction::Pickup(toy);
            assert_eq!(j.interaction(), Some(pickup));
            j.interact(pickup);
            assert_eq!(j.friends.held, Some(toy));
            assert_eq!(j.interaction(), Some(Interaction::Hug));
            j.interact(Interaction::Hug);
            j.finish_hug();
            assert_eq!(j.guide.is_some(), toy == Toy::Ina);
            for spot in [Vec3::Z, Vec3::new(LADDER, BED, EDGE - 0.65), tent] {
                j.player.feet = spot;
                j.place_toy();
                assert!(j.friends.held.is_none());
                assert_eq!(j.friends.placed[toy as usize].is_none(), spot == tent);
                assert_eq!(j.interaction(), Some(pickup));
                j.interact(pickup);
                assert!(j.friends.placed.iter().all(Option::is_none));
            }
        }
    }

    #[test]
    fn ina_rejoins_at_door_after_other_cuddles() {
        let mut j = Journey {
            player: Player {
                feet: TENT + Vec3::Z,
                ..default()
            },
            ..default()
        };
        for toy in [Toy::Ina, Toy::Cub] {
            j.interact(Interaction::Pickup(toy));
            j.interact(Interaction::Hug);
            j.finish_hug();
            if toy == Toy::Ina {
                j.place_toy();
            }
            j.tick += 500;
        }
        assert_eq!(j.guide.unwrap().0, 0);
        j.player.feet = EXIT + Vec3::Z;
        assert_eq!(j.interaction(), Some(Interaction::Leave));
        j.interact(Interaction::Leave);
        assert!(j.outside());
        j.garden.lit[0] = Some(1);
        j.player.feet = garden::GATE;
        j.place_toy();
        assert_eq!(j.interaction(), Some(Interaction::Return));
        j.interact(Interaction::Return);
        assert!(!j.outside());
        assert_eq!(j.player.previous, j.player.feet);
        j.interact(Interaction::Leave);
        assert_eq!(j.garden.lit[0], Some(1));
        assert_eq!(j.friends.held, Some(Toy::Ina));
        assert!(j.friends.placed[Toy::Cub as usize].is_some());
    }

    #[test]
    fn a_toy_can_be_set_down_and_retrieved_inside_the_den() {
        let mut j = Journey {
            player: Player {
                feet: Vec3::new(DEN, 0.01, -3.1),
                ..default()
            },
            ..default()
        };
        j.friends.pickup(Toy::Ina);
        assert!(j.crawling());
        assert_eq!(j.interaction(), None);
        j.place_toy();
        assert_eq!(j.interaction(), Some(Interaction::Pickup(Toy::Ina)));
        j.interact(Interaction::Pickup(Toy::Ina));
        assert!(j.crawling());
        j.player.feet.z = 0.;
        assert!(!j.crawling());
        assert_eq!(j.interaction(), Some(Interaction::Hug));
    }
    fn bed_step(j: &mut Journey, press: bool, aids: Aids) {
        j.tick += 1;
        j.advance(Vec2::ZERO, press.then_some(j.tick), aids, 0.01, |p, v| {
            let mut next = p + v * 0.01;
            next.y = next.y.max(BED);
            (next, next.y == BED)
        });
    }

    #[test]
    fn one_air_jump_per_landing_and_glide_only_with_the_witch_hat() {
        for awake in [false, true] {
            let mut j = Journey::checkpoint(awake);
            let step = |j: &mut Journey, press: bool| {
                j.tick += 1;
                j.advance(
                    Vec2::ZERO,
                    press.then_some(j.tick),
                    default(),
                    0.01,
                    |p, v| {
                        let mut next = p + v * 0.01;
                        next.y = next.y.max(0.01);
                        (next, next.y == 0.01)
                    },
                );
            };
            for _ in 0..2 {
                step(&mut j, true);
                for _ in 0..30 {
                    step(&mut j, false);
                }
                let before = j.player.velocity.y;
                step(&mut j, true);
                assert_eq!(j.player.velocity.y > before, awake);
                let after = j.player.velocity.y;
                step(&mut j, true);
                assert!(j.player.velocity.y < after);
                j.heart.glide = true;
                let mut fastest = 0_f32;
                for _ in 0..300 {
                    step(&mut j, false);
                    fastest = fastest.min(j.player.velocity.y);
                    if j.player.grounded {
                        break;
                    }
                }
                assert_eq!(j.wears_hat(), awake);
                assert_eq!(fastest > -1.7, j.wears_hat());
                assert!(j.player.grounded && !j.heart.air_used);
            }
        }
    }

    #[test]
    fn awake_ina_returns_to_room_without_replacing_a_carried_friend() {
        let mut j = Journey::checkpoint(true);
        j.friends.pickup(Toy::Cat);
        for outside in [false, true, false] {
            j.cross_door(outside);
            j.follow();
            assert!(j.heart.companion.distance(j.player.feet) < 1.6);
            assert_eq!(j.friends.held, Some(Toy::Cat));
            assert_eq!(j.outside(), outside);
        }
        j.place_toy();
        j.player.feet = Vec3::new(1.0, 0.01, 1.0);
        for _ in 0..120 {
            j.follow();
        }
        assert_eq!(j.interaction(), Some(Interaction::Hug));
        j.interact(Interaction::Hug);
        for _ in 0..30 {
            j.follow();
        }
        assert!(j.heart.companion.xz().distance(j.player.feet.xz()) < 0.5);
        j.finish_hug();
        assert!(j.awake() && j.friends.held.is_none());
    }

    #[test]
    fn bounce_window_starts_on_landing_and_caps_height() {
        for delay in [1, REBOUND_TICKS, REBOUND_TICKS + 1] {
            let mut j = Journey::default();
            j.player.feet.y = BED;
            for n in 1..=7 {
                let level = if delay > REBOUND_TICKS {
                    1
                } else {
                    n.min(MAX_BOUNCE)
                };
                bed_step(&mut j, true, Aids::default());
                assert_eq!(j.player.bounce.level, level);
                let mut peak = j.player.feet.y;
                for _ in 0..140 {
                    bed_step(&mut j, false, Aids::default());
                    peak = peak.max(j.player.feet.y);
                    if j.player.grounded {
                        break;
                    }
                }
                assert!(j.player.grounded);
                assert!((peak - BED - (1. + f32::from(level) * 0.25)).abs() < 0.001);
                for _ in 1..delay {
                    bed_step(&mut j, false, Aids::default());
                }
            }
        }
    }

    #[test]
    fn only_a_buffered_press_rebounds_on_landing() {
        for late in [false, true] {
            for early in [false, true] {
                let aids = Aids { late, early };
                let mut j = Journey::default();
                bed_step(&mut j, true, aids);
                for _ in 0..78 {
                    bed_step(&mut j, false, aids);
                }
                assert!(!j.player.grounded);
                bed_step(&mut j, true, aids);
                for _ in 0..12 {
                    bed_step(&mut j, false, aids);
                }
                assert_eq!(j.player.bounce.level, if early { 2 } else { 1 });
                assert_eq!(j.player.grounded, !early);
                for _ in 0..120 {
                    bed_step(&mut j, false, aids);
                }
                assert!(j.player.grounded);
            }
        }
    }

    #[test]
    fn leaving_the_bed_clears_the_boost_even_for_late_jumps() {
        let mut j = Journey::default();
        j.player.bounce.level = MAX_BOUNCE;
        j.player.feet.z = EDGE;
        j.advance(Vec2::Y, None, Aids::default(), 0.01, |p, v| {
            (p + v * 0.01, false)
        });
        assert_eq!(j.player.bounce.level, 0);
        j.advance(Vec2::ZERO, Some(1), Aids::default(), 0.01, |p, v| {
            (p + v * 0.01, false)
        });
        assert!((j.player.velocity.y - (LAUNCH - GRAVITY * 0.01)).abs() < 0.001);
        assert_eq!(j.player.bounce.level, 0);
        for action in [Interaction::Slide, Interaction::Down] {
            let mut j = Journey::default();
            j.player.bounce.level = MAX_BOUNCE;
            j.interact(action);
            assert_eq!(j.player.bounce.level, 0);
        }
    }

    #[test]
    fn fixed_steps_match_across_render_rates() {
        for fps in [30, 60, 90, 120, 144] {
            let mut j = Journey {
                player: Player {
                    feet: Vec3::ZERO,
                    ..default()
                },
                ..default()
            };
            let mut peak = 0.0_f32;
            let mut jump = Some(0);
            for frame in 1..=fps {
                while j.tick < frame * 100 / fps {
                    j.tick += 1;
                    j.advance(
                        Vec2::ZERO,
                        std::mem::take(&mut jump),
                        Aids::default(),
                        0.01,
                        |p, v| {
                            let next = p + v * 0.01;
                            (next.max(Vec3::ZERO), next.y <= 0.)
                        },
                    );
                    peak = peak.max(j.player.feet.y);
                }
            }
            assert!((peak - 1.1).abs() < 0.001);
            assert!(j.player.grounded);
        }
    }

    #[derive(Resource, Default)]
    struct Trial {
        ticks: u32,
        report: Vec<String>,
        runs: usize,
    }

    /// Leonie on the real colliders of bed and slide, everywhere on the slope
    fn on_the_slide(mover: MoveAndSlide, mut trial: ResMut<Trial>) {
        trial.ticks += 1;
        if trial.ticks != 20 {
            return;
        }
        let capsule = Collider::capsule(RADIUS, 0.73);
        let step = |j: &mut Journey, dir: Vec2| {
            j.tick += 1;
            if let Some(ride) = j.player.ride {
                j.traverse(ride, dir.y, false);
                return;
            }
            if j.settle_on_slide(dir) {
                return;
            }
            j.advance(dir, None, default(), 0.01, |feet, v| {
                let mut grounded = false;
                let moved = mover.move_and_slide(
                    &capsule,
                    feet + CENTER,
                    Quat::IDENTITY,
                    v,
                    std::time::Duration::from_millis(10),
                    &MoveAndSlideConfig::default(),
                    &SpatialQueryFilter::default(),
                    |hit| {
                        grounded |= hit.normal.y > 0.7;
                        MoveAndSlideHitResponse::Accept
                    },
                );
                let mut next = moved.position - CENTER;
                grounded |= soft_floor(&mut next, v.y);
                (next, grounded)
            });
        };
        // Dropped anywhere on the slope she lands once, sits down and ends on the rug.
        for x in -7..=7 {
            for z in 2..=30 {
                let start = vec3(SLIDE + x as f32 * 0.1, 0., EDGE + z as f32 * 0.1);
                let mut j = Journey {
                    player: Player {
                        feet: start.with_y(slide_floor(start).unwrap() + 0.12),
                        grounded: false,
                        ..default()
                    },
                    ..default()
                };
                let (mut poses, mut last, mut rode) = (0, j.airborne(), false);
                for _ in 0..260 {
                    let before = j.player.feet;
                    step(&mut j, Vec2::ZERO);
                    poses += usize::from(j.airborne() != last);
                    last = j.airborne();
                    rode |= j.slide_progress().is_some();
                    if before.distance(j.player.feet) > 0.12 {
                        trial
                            .report
                            .push(format!("{x} {z}: jump at {}", j.player.feet));
                    }
                }
                trial.runs += 1;
                if poses > 2 || !rode || j.player.feet.y > 0.03 || j.player.ride.is_some() {
                    trial.report.push(format!(
                        "{x} {z}: {poses} poses, rode {rode}, {}",
                        j.player.feet
                    ));
                }
            }
        }
        // At the rims, the lip of the bed and the lower end her pose settles as well.
        for x in -10..=10 {
            for z in -4..=40 {
                let mut j = Journey {
                    player: Player {
                        feet: vec3(SLIDE + x as f32 * 0.1, BED + 0.3, EDGE + z as f32 * 0.1),
                        grounded: false,
                        ..default()
                    },
                    ..default()
                };
                let (mut poses, mut last) = (0, j.airborne());
                for _ in 0..400 {
                    step(&mut j, Vec2::ZERO);
                    poses += usize::from(j.airborne() != last);
                    last = j.airborne();
                }
                // Four when she brushes an edge first and lands a second time below it.
                if poses > 4 || j.airborne() {
                    trial
                        .report
                        .push(format!("rim {x} {z}: {poses} poses at {}", j.player.feet));
                }
            }
        }
        // Up and down with the stick she keeps her feet on the slope.
        for (from, dir) in [(3.3, Vec2::NEG_Y), (0.3, Vec2::Y)] {
            let start = vec3(SLIDE + 0.2, 0., EDGE + from);
            let mut j = Journey {
                player: Player {
                    feet: start.with_y(slide_floor(start).unwrap()),
                    ..default()
                },
                ..default()
            };
            for _ in 0..58 {
                step(&mut j, dir);
                if !j.player.grounded || j.player.ride.is_some() {
                    trial
                        .report
                        .push(format!("run {dir}: lost at {}", j.player.feet));
                }
            }
            if (j.player.feet.z - start.z).abs() < 2. {
                trial
                    .report
                    .push(format!("run {dir}: stuck at {}", j.player.feet));
            }
        }
    }

    #[test]
    fn slide_holds_her_feet_and_takes_her_down() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            PhysicsPlugins::default(),
        ))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Trial>()
        .add_systems(FixedUpdate, on_the_slide)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(20),
        ));
        for (at, size, turn) in crate::room::loft().into_iter().chain([(
            Vec3::NEG_Y * 0.5,
            vec3(40., 1., 40.),
            Quat::IDENTITY,
        )]) {
            app.world_mut().spawn((
                RigidBody::Static,
                Collider::cuboid(size.x, size.y, size.z),
                Transform::from_translation(at).with_rotation(turn),
            ));
        }
        app.finish();
        app.cleanup();
        for _ in 0..40 {
            app.update();
        }
        let trial = app.world().resource::<Trial>();
        assert_eq!(trial.runs, 15 * 29);
        assert!(trial.report.is_empty(), "{:#?}", trial.report);
    }
}
