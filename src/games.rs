//! Hide and seek and tag with Ina. Both games take turns, nobody can lose and no
//! clock is shown. Every round ends with laughter and a hug.
//!
//! A round only leads Ina, the words and the camera. Leonie keeps her own controls,
//! except while she covers her eyes and for the few steps into the hug.
use crate::{
    Journey, garden,
    glide::noise,
    heart::ease,
    movement::{Goal, Interaction, low_roof},
    playground::{self, Play, TOWER},
    voice::Line,
};
use bevy::prelude::*;

pub mod path;
pub mod show;
pub mod spots;
#[cfg(test)]
mod tests;

use path::{Area, Ground};
use spots::Spot;

const DT: f32 = 0.01;
/// Ina's scarf, the point that moves her, above the ground
const SCARF: f32 = 0.58;
/// Leonie counts one number after the other.
const FIRST: u64 = 310;
const BEAT: u64 = 100;
/// Ina counts slowly and starts later, so there is time to look for a place.
const INA_FIRST: u64 = 570;
const INA_BEAT: u64 = 130;
/// Ina runs away when Leonie's hands are in front of her eyes.
const OFF: u64 = 110;
/// Seconds until Ina giggles, waves her scarf and shows the way
const GIGGLE: u64 = 1500;
const WAVE: u64 = 3000;
const TRAIL: u64 = 6000;
/// This close to a hiding place Leonie ducks down.
const NEST: f32 = 0.75;
/// Ina gets tired, and gives up as the catcher.
const TIRED: u64 = 1500;
const GIVE_UP: u64 = 3000;
/// Before the chase Ina hops on the spot and then runs ahead for a moment.
const HOPS: u64 = 70;
const OFF_SHE_RUNS: u64 = 190;
/// Leonie gets this much of a lead.
const LEAD: u64 = 300;
const REACH: f32 = 0.85;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sport {
    Hide,
    Tag,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Somebody counts, or the first steps away from the catcher
    Count,
    Hunt,
    /// Found or caught: laughing and then a hug
    End,
}

/// Something to hear from Ina's place
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Noise {
    Giggle,
    /// She looks behind something.
    Rustle,
    /// A hiding place suits.
    Nest,
    Found,
}

pub struct Round {
    pub sport: Sport,
    /// Leonie counts and looks for Ina or runs after her. Otherwise Ina does.
    pub leads: bool,
    pub area: Area,
    pub phase: Phase,
    pub since: u64,
    /// Ina's hiding place, or the one she looks into
    place: usize,
    /// Where Ina looks after that. The last one is right.
    route: Vec<usize>,
    /// Ina's way, and Leonie's way to the hug
    way: Vec<Vec2>,
    steps: Vec<Vec2>,
    replan: u64,
    turns: u32,
    /// Ina has arrived at a place and looks around.
    looks: Option<u64>,
    /// The place in which Leonie sits, and since when
    nest: Option<(usize, u64)>,
    teases: bool,
    gave_up: bool,
    warned: u64,
    /// Leonie is down on the ground, ready for the hug
    down: Option<u64>,
    /// Little hearts show the way to Ina.
    pub trail: Vec<Vec2>,
}

impl Round {
    fn sits_in(&self, place: usize) -> bool {
        self.nest.is_some_and(|n| n.0 == place)
    }
    fn turn_to(&mut self, phase: Phase, tick: u64) {
        self.phase = phase;
        self.since = tick;
        self.replan = 0;
        self.way.clear();
        self.looks = None;
    }
}

/// How Ina moves while a round goes on
#[derive(Default)]
pub struct Runner {
    pub was: Vec3,
    pub yaw: f32,
    velocity: Vec2,
}
impl Runner {
    pub fn speed(&self) -> f32 {
        self.velocity.length()
    }
}

#[derive(Default)]
pub struct Games {
    /// What Ina is asked for. None is a hug.
    pub choice: Option<Sport>,
    pub round: Option<Round>,
    pub ina: Runner,
    pub noise: Option<(u64, Noise)>,
    /// The same once more? 0 until the hug is over
    again: Option<u64>,
    played: [u32; 2],
    browsed: Option<u64>,
    still: u16,
    walked: u16,
    lines: Vec<(u64, Line)>,
    last: Option<usize>,
}

fn wrap(angle: f32) -> f32 {
    angle.sin().atan2(angle.cos())
}

impl Journey {
    /// What Ina would like to do here
    pub fn pastimes(&self) -> &'static [Option<Sport>] {
        let ground = self.feet.y < 0.3 && !self.crawling();
        match Area::of(self) {
            Some(Area::Garden) if ground => &[None, Some(Sport::Hide), Some(Sport::Tag)],
            Some(_) if ground => &[None, Some(Sport::Hide)],
            _ => &[None],
        }
    }
    /// The hug or the game that the button starts beside Ina
    pub fn invitation(&self) -> Interaction {
        match self.games.choice {
            Some(sport) if self.pastimes().contains(&Some(sport)) => Interaction::Invite(sport),
            _ => Interaction::Hug,
        }
    }
    /// A game is chosen. It comes before doors and ladders until Leonie walks on.
    pub(crate) fn wants_to_play(&self) -> bool {
        self.games.choice.is_some()
            && self.awake()
            && self.friends.held.is_none()
            && self.bricks.carried.is_none()
            && !self.magic.acting(self.tick)
            && self.feet.distance(self.heart.companion) < 1.9
            && self.pastimes().contains(&self.games.choice)
    }
    fn beside_ina(&self) -> bool {
        self.awake()
            && self.friends.held.is_none()
            && matches!(
                self.interaction(),
                Some(Interaction::Hug | Interaction::Invite(_))
            )
    }
    /// The pictures to choose from, and which one is chosen
    pub fn picks(&self) -> Option<(&'static [Option<Sport>], usize)> {
        let games = &self.games;
        let recent = games.browsed.is_some_and(|t| self.tick < t + 150);
        let calm = games.still >= 40 || recent || games.choice.is_some();
        let all = self.pastimes();
        (calm && all.len() > 1 && self.beside_ina()).then(|| {
            let chosen = all.iter().position(|s| *s == games.choice);
            (all, chosen.unwrap_or(0))
        })
    }
    /// L1 and R1 beside Ina
    pub fn browse_games(&mut self, step: i32) -> bool {
        let all = self.pastimes();
        if all.len() < 2 || !self.beside_ina() {
            return false;
        }
        let now = all.iter().position(|s| *s == self.games.choice);
        let next = (now.unwrap_or(0) as i32 + step).rem_euclid(all.len() as i32);
        self.games.choice = all[next as usize];
        self.games.browsed = Some(self.tick);
        true
    }

    pub fn in_round(&self) -> bool {
        self.games.round.is_some()
    }
    /// What is left of the usual interactions during a round
    pub(crate) fn allowed(&self, action: Interaction) -> bool {
        use Interaction as I;
        !self.in_round()
            || self.led().is_none()
                && matches!(
                    action,
                    I::Up | I::Down | I::Slide | I::Door(_) | I::Leave | I::Return | I::Play(_)
                )
    }

    pub fn begin_round(&mut self, sport: Sport) {
        let Some(area) = Area::of(self) else { return };
        let turn = &mut self.games.played[sport as usize];
        let leads = turn.is_multiple_of(2);
        *turn += 1;
        self.goal = Goal::Follow;
        self.speed = 0.;
        self.magic.press = None;
        self.playground.fun = None;
        let ina = self.heart.companion;
        let games = &mut self.games;
        games.again = None;
        games.lines.clear();
        games.ina = Runner {
            was: ina,
            yaw: games.ina.yaw,
            velocity: Vec2::ZERO,
        };
        games.round = Some(Round {
            sport,
            leads,
            area,
            phase: Phase::Count,
            since: self.tick,
            place: 0,
            route: vec![],
            way: vec![],
            steps: vec![],
            replan: 0,
            turns: 0,
            looks: None,
            nest: None,
            teases: false,
            gave_up: false,
            warned: 0,
            down: None,
            trail: vec![],
        });
        if sport == Sport::Hide && leads {
            let place = self.ina_hides(area);
            self.games.last = Some(place);
            self.games.round.as_mut().unwrap().place = place;
        }
    }

    /// Sets up a moment of a round for the gallery and the play routes.
    #[cfg(feature = "playtest")]
    pub fn stage_round(&mut self, sport: Sport, leads: bool, place: usize, ticks: u64) {
        self.games.played[sport as usize] = u32::from(!leads);
        self.begin_round(sport);
        let round = self.games.round.as_mut().unwrap();
        round.place = place;
        let at = spots::all(round.area)[place].at;
        for _ in 0..ticks {
            self.tick += 1;
            if sport == Sport::Hide && !leads {
                self.feet = at + Vec3::Y * 0.01;
            }
            self.previous = self.feet;
            if sport == Sport::Tag && leads && ticks > 200 {
                // Close behind her, as in the middle of a chase
                let way = (self.heart.companion - self.feet).with_y(0.);
                self.speed = if way.length() > 1.3 { 4.6 } else { 3. };
                self.feet += way.normalize_or_zero() * self.speed * DT;
                self.step += self.speed * DT * 3.4;
                self.yaw = way.x.atan2(way.z);
            }
            self.play_round();
            self.flutter();
        }
    }

    /// Ends a round without any words. Leonie has found something else to do.
    pub fn quit_round(&mut self) {
        self.games.round = None;
        self.games.choice = None;
        self.games.again = None;
        self.games.lines.clear();
    }

    /// A place that is free, not too close and not the last one again
    fn ina_hides(&self, area: Area) -> usize {
        let ground = Ground::new(area, self);
        let here = self.feet.xz();
        let all = spots::all(area);
        let good = |far: f32| -> Vec<usize> {
            (0..all.len())
                .filter(|&i| {
                    let p = all[i].at.xz();
                    p.distance(here) > far && ground.free(p) && self.games.last != Some(i)
                })
                .collect()
        };
        let mut open = good(3.2);
        if open.is_empty() {
            open = good(0.);
        }
        let pick = noise(self.tick as u32 ^ 911) * open.len() as f32;
        open.get(pick as usize).copied().unwrap_or(0)
    }

    fn say(&mut self, delay: u64, line: Line) {
        self.games.lines.push((self.tick + delay, line));
    }
    fn sound(&mut self, noise: Noise) {
        self.games.noise = Some((self.tick, noise));
    }

    /// The number that is counted right now, 0 to 4, and since when
    pub fn number(&self) -> Option<(usize, u64)> {
        let round = self.games.round.as_ref()?;
        if round.sport != Sport::Hide || round.phase != Phase::Count {
            return None;
        }
        let (first, beat) = if round.leads {
            (FIRST, BEAT)
        } else {
            (INA_FIRST, INA_BEAT)
        };
        let t = (self.tick - round.since).checked_sub(first)?;
        let n = (t / beat) as usize;
        (n < 5).then_some((n, t % beat))
    }

    /// What somebody says at this moment of a game
    pub fn game_line(&self) -> Option<Line> {
        if self.goal == Goal::Hug {
            return None;
        }
        if let Some((n, _)) = self.number() {
            return Some(if self.games.round.as_ref()?.leads {
                [Line::One, Line::Two, Line::Three, Line::Four, Line::Five][n]
            } else {
                [
                    Line::InaOne,
                    Line::InaTwo,
                    Line::InaThree,
                    Line::InaFour,
                    Line::InaFive,
                ][n]
            });
        }
        self.games
            .lines
            .iter()
            .rev()
            .find(|(start, line)| (*start..start + line.lasts()).contains(&self.tick))
            .map(|l| l.1)
    }
    /// What has to be done as long as nobody speaks
    pub fn task_line(&self) -> Option<Line> {
        let round = self.games.round.as_ref()?;
        Some(match (round.sport, round.leads) {
            (Sport::Hide, true) => Line::SeekIna,
            (Sport::Hide, false) => Line::HidePlace,
            (Sport::Tag, true) => Line::CatchIna,
            (Sport::Tag, false) => Line::RunAway,
        })
    }

    /// Whether the player steers. Otherwise this is Leonie's way.
    pub fn led(&self) -> Option<Vec2> {
        if self.meeting().is_some() {
            return Some(Vec2::ZERO); // She has her place in the scene.
        }
        let round = self.games.round.as_ref()?;
        match (round.sport, round.phase) {
            // Eyes shut, or: she lets Ina have a head start.
            (_, Phase::Count) if round.leads => Some(Vec2::ZERO),
            (_, Phase::End) if round.down.is_some() => {
                let at = self.feet.xz();
                let way = round.steps.first().map_or(Vec2::ZERO, |p| *p - at);
                let fast = if round.steps.len() > 1 { 0.8 } else { 0.55 };
                Some((way * 4.).clamp_length_max(fast))
            }
            _ => None,
        }
    }

    /// 1 while Leonie holds her hands in front of her eyes
    pub fn leonie_peeks_not(&self, ahead: f32) -> f32 {
        let Some(round) = &self.games.round else {
            return 0.;
        };
        if round.sport != Sport::Hide || !round.leads {
            return 0.;
        }
        let t = (self.tick - round.since) as f32 + ahead;
        match round.phase {
            Phase::Count => ease(t, 30., 85.),
            Phase::Hunt => 1. - ease(t, 0., 45.),
            Phase::End => 0.,
        }
    }
    /// 1 while Ina holds her paws in front of her eyes
    pub fn ina_peeks_not(&self, ahead: f32) -> f32 {
        let Some(round) = &self.games.round else {
            return 0.;
        };
        if round.sport != Sport::Hide || round.leads {
            return 0.;
        }
        let t = (self.tick - round.since) as f32 + ahead;
        match round.phase {
            Phase::Count => ease(t, 60., 115.),
            Phase::Hunt => 1. - ease(t, 0., 45.),
            Phase::End => 0.,
        }
    }
    /// How far Leonie has ducked down in her hiding place
    pub fn ducked(&self, ahead: f32) -> f32 {
        let Some(round) = &self.games.round else {
            return 0.;
        };
        if round.phase == Phase::End || self.speed > 0.1 || self.crawling() {
            return 0.;
        }
        round
            .nest
            .map_or(0., |n| ease((self.tick - n.1) as f32 + ahead, 0., 32.))
    }
    /// How far Ina has ducked down in hers
    pub fn ina_ducked(&self) -> f32 {
        let Some(round) = &self.games.round else {
            return 0.;
        };
        let hides = round.sport == Sport::Hide && round.leads;
        let t = (self.tick - round.since) as f32;
        match round.phase {
            Phase::Hunt if hides => 1.,
            Phase::End if hides => 1. - ease(t, 0., 30.),
            _ => 0.,
        }
    }
    /// Ina laughs, teases or waves for attention: hops above the ground
    pub fn ina_hop(&self, ahead: f32) -> f32 {
        let Some(round) = &self.games.round else {
            return 0.;
        };
        let glad = match round.phase {
            Phase::Count => round.sport == Sport::Tag, // until she runs
            Phase::Hunt => round.teases,
            Phase::End => !round.gave_up || self.tick > round.since + 200,
        };
        if !glad || self.games.ina.speed() > 0.6 {
            return 0.;
        }
        let t = (self.tick as f32 + ahead) * 0.074;
        0.13 * t.sin().abs()
    }
    /// How tired Ina is, 0 to 1
    pub fn ina_tired(&self) -> f32 {
        let Some(round) = &self.games.round else {
            return 0.;
        };
        let t = (self.tick - round.since) as f32;
        match (round.sport, round.phase) {
            (Sport::Tag, Phase::Hunt) if round.leads => ease(t, 1300., 2000.),
            (Sport::Tag, Phase::Hunt) => ease(t, 2000., 2900.),
            (_, Phase::End) if round.gave_up => 1. - ease(t, 170., 230.),
            _ => 0.,
        }
    }
    /// Every hiding place that glows for Leonie, and how much
    pub fn glowing(&self) -> impl Iterator<Item = (&'static Spot, f32)> {
        let round = self
            .games
            .round
            .as_ref()
            .filter(|r| r.sport == Sport::Hide && !r.leads && r.phase == Phase::Count);
        let mine = round.and_then(|r| r.nest).map(|n| n.0);
        let on = round.map_or(0., |r| ease((self.tick - r.since) as f32, 40., 120.));
        let all = round.map_or(&[][..], |r| spots::all(r.area));
        all.iter().enumerate().map(move |(i, s)| {
            let share = match mine {
                Some(m) if m == i => 1.,
                Some(_) => 0.35,
                None => 0.8,
            };
            (s, on * share)
        })
    }
    /// The middle between both while they laugh about the end of a round
    pub fn laughing(&self) -> Option<Vec3> {
        let round = self.games.round.as_ref()?;
        let ina = self.heart.companion - Vec3::Y * SCARF;
        (round.phase == Phase::End).then(|| self.feet.midpoint(ina))
    }
    /// Little hearts on the way to Ina. They keep their places while Leonie follows
    /// them, because they are counted from Ina.
    pub fn crumbs(&self) -> Vec<Vec3> {
        let Some(round) = &self.games.round else {
            return vec![];
        };
        let here = self.feet.xz();
        let mut all = vec![];
        let (mut far, mut next) = (0., 0.8);
        for pair in round.trail.windows(2).rev() {
            let long = pair[0].distance(pair[1]);
            while next < far + long {
                let q = pair[1].lerp(pair[0], (next - far) / long.max(0.01));
                if q.distance(here) > 0.55 {
                    let floor = if round.area == Area::Garden {
                        garden::floor(q.extend(0.).xzy())
                    } else {
                        0.
                    };
                    all.push(vec3(q.x, floor, q.y));
                }
                next += 0.62;
            }
            far += long;
        }
        // The hearts at her feet come first.
        all.reverse();
        all
    }
    /// Where the scarf waves, and how far it has come out
    pub fn scarf(&self, ahead: f32) -> Option<(Vec3, f32)> {
        let round = self.games.round.as_ref()?;
        let t = (self.tick - round.since) as f32 + ahead;
        (round.sport == Sport::Hide && round.leads && round.phase == Phase::Hunt)
            .then(|| (spots::all(round.area)[round.place].flag, t - WAVE as f32))
            .filter(|(_, t)| *t > 0.)
            .map(|(p, t)| (p, ease(t, 0., 60.)))
    }

    /// One tick of the fixed clock
    pub(crate) fn play_round(&mut self) {
        self.tend_choice();
        self.games.ina.was = self.heart.companion;
        let Some(mut round) = self.games.round.take() else {
            return;
        };
        let busy = match self.riding() {
            Some(Interaction::Play(toy)) => matches!(toy, Play::Swing(_)) || toy.digs(),
            _ => false,
        };
        if busy || Area::of(self) != Some(round.area) || self.magic.acting(self.tick) {
            self.quit_round();
            return;
        }
        let over = match (round.phase, round.sport, round.leads) {
            (Phase::End, ..) => self.laugh(&mut round),
            (_, Sport::Hide, true) => self.leonie_seeks(&mut round),
            (_, Sport::Hide, false) => self.ina_seeks(&mut round),
            (_, Sport::Tag, true) => self.leonie_chases(&mut round),
            (_, Sport::Tag, false) => self.ina_chases(&mut round),
        };
        if over {
            self.games.lines.clear();
            self.games.choice = Some(round.sport);
            self.games.again = Some(0);
            self.interact(Interaction::Hug, &mut default());
        } else {
            self.games.round = Some(round);
        }
    }

    fn tend_choice(&mut self) {
        let hugging = self.goal == Goal::Hug;
        if self.games.again == Some(0) && !hugging {
            self.games.again = Some(self.tick);
            let turn = self.games.played.iter().sum::<u32>();
            self.say(
                20,
                if turn.is_multiple_of(2) {
                    Line::AgainToo
                } else {
                    Line::Again
                },
            );
        }
        let moves = self.speed > 0.1 || !self.grounded;
        let games = &mut self.games;
        games.still = if moves {
            0
        } else {
            games.still.saturating_add(1)
        };
        games.walked = if self.speed > 0.1 {
            games.walked + 1
        } else {
            0
        };
        // Whoever walks on wants something else.
        if games.round.is_none() && games.walked > 150 {
            games.choice = None;
            games.again = None;
            games.walked = 0;
        }
    }

    // ---- Hide and seek -----------------------------------------------------

    fn leonie_seeks(&mut self, round: &mut Round) -> bool {
        let t = self.tick - round.since;
        let spot = &spots::all(round.area)[round.place];
        let ina = self.heart.companion.xz();
        if round.phase == Phase::Count {
            // She turns to the camera to count.
            self.yaw -= wrap(self.yaw) * 0.12;
            let end = FIRST + 5 * BEAT;
            match t {
                1 => self.say(0, Line::HideInvite),
                OFF => {
                    round.way = Ground::new(round.area, self)
                        .way(ina, spot.at.xz())
                        .unwrap_or_default();
                }
                _ => {}
            }
            let mut left = 0.;
            let mut from = ina;
            for p in &round.way {
                left += from.distance(*p);
                from = *p;
            }
            let time = (end.saturating_sub(t + 40)) as f32 * DT;
            let pace = (left / time.max(0.2)).clamp(2.8, 6.6);
            let want = self.along(&mut round.way, pace);
            self.move_ina(round.area, want, self.feet.xz());
            if t >= end {
                // Nobody has seen how she got there.
                self.heart.companion = spot.at + Vec3::Y * SCARF;
                self.games.ina.was = self.heart.companion;
                self.games.ina.velocity = Vec2::ZERO;
                round.turn_to(Phase::Hunt, self.tick);
                self.say(0, Line::Coming);
            }
            return false;
        }
        // She looks at the camera from her hiding place.
        self.move_ina(round.area, Vec2::ZERO, ina + Vec2::Y);
        self.heart.companion = spot.at + Vec3::Y * SCARF;
        let gap = ina.distance(self.feet.xz());
        let ground = Ground::new(round.area, self);
        if self.feet.y < 0.9
            && t > 60
            && (gap < 0.8 || gap < 1.45 && ground.clear(self.feet.xz(), ina))
        {
            round.turn_to(Phase::End, self.tick);
            self.sound(Noise::Found);
            let first = self.games.played[0] % 4 < 2;
            self.say(
                0,
                if first {
                    Line::FoundIna
                } else {
                    Line::FoundInaToo
                },
            );
            let reply = if first {
                Line::InaFound
            } else {
                Line::InaFoundToo
            };
            self.say(if first { 150 } else { 225 }, reply);
            return false;
        }
        if t >= TRAIL && t.is_multiple_of(40) {
            round.trail = ground.way(self.feet.xz(), ina).map_or(vec![], |mut way| {
                way.insert(0, self.feet.xz());
                way
            });
        }
        if t >= GIGGLE && (t - GIGGLE).is_multiple_of(520) {
            self.sound(Noise::Giggle);
            if t == GIGGLE {
                self.say(0, Line::Giggle);
            }
        }
        false
    }

    fn ina_seeks(&mut self, round: &mut Round) -> bool {
        let t = self.tick - round.since;
        let all = spots::all(round.area);
        let here = self.feet.xz();
        let ina = self.heart.companion.xz();
        // Which place Leonie sits in
        let nest = (self.feet.y < 0.5 && self.grounded && self.riding().is_none())
            .then(|| {
                (0..all.len())
                    .filter(|i| all[*i].at.xz().distance(here) < NEST)
                    .min_by(|a, b| {
                        let gap = |i: usize| all[i].at.xz().distance(here);
                        gap(*a).total_cmp(&gap(*b))
                    })
            })
            .flatten();
        round.nest = match (nest, round.nest) {
            (Some(i), Some((j, since))) if i == j && self.speed < 0.1 => Some((i, since)),
            (Some(i), _) => Some((i, self.tick)),
            _ => None,
        };
        let hidden = round
            .nest
            .filter(|n| self.speed < 0.1 && self.tick > n.1 + 25);
        if let Some(n) = round.nest
            && self.speed < 0.1
            && self.tick == n.1 + 12
            && round.phase == Phase::Count
        {
            self.sound(Noise::Nest);
        }
        if round.phase == Phase::Count {
            if t == 1 {
                self.say(0, Line::CountInvite);
            }
            // She turns away and does not cheat.
            self.move_ina(round.area, Vec2::ZERO, ina + Vec2::Y);
            if t > INA_FIRST + 5 * INA_BEAT
                && let Some((place, _)) = hidden
            {
                round.route = self.search_plan(round.area, place);
                round.place = round.route.remove(0);
                round.turn_to(Phase::Hunt, self.tick);
                self.say(0, Line::InaComing);
            }
            return false;
        }
        let gap = ina.distance(here);
        let last = round.route.is_empty();
        let out = round.nest.is_none() && t > 30;
        let close = gap < 1.25 || last && round.looks.is_some();
        if out || last && close && t > 60 {
            round.turn_to(Phase::End, self.tick);
            self.sound(Noise::Found);
            self.say(
                0,
                if self.games.played[0] % 4 < 3 {
                    Line::HereYouAre
                } else {
                    Line::HereYouAreToo
                },
            );
            return false;
        }
        if t < 90 {
            self.move_ina(round.area, Vec2::ZERO, all[round.place].at.xz());
            return false;
        }
        if let Some(start) = round.looks {
            // Nobody there. She turns to all sides.
            let a = (self.tick - start) as f32 * 0.035;
            let side = all[round.place].at.xz() - ina;
            let look = ina + Vec2::from_angle(1.1 * a.sin()).rotate(side.normalize_or(Vec2::Y));
            self.move_ina(round.area, Vec2::ZERO, look);
            if self.tick == start + 25 {
                self.sound(Noise::Rustle);
                let line = [Line::NotHere, Line::WhereIs][round.turns as usize % 2];
                self.say(20, line);
            }
            if self.tick > start + 270 {
                round.looks = None;
                round.turns += 1;
                round.way.clear();
                round.replan = 0;
                round.place = round.route.remove(0);
            }
            return false;
        }
        let goal = all[round.place].at.xz();
        if round.replan == 0 {
            round.way = Ground::new(round.area, self)
                .way(ina, goal)
                .unwrap_or_default();
            // She never searches for ever, whatever is in the way.
            round.replan = self.tick + 1300;
        }
        let want = self.along(&mut round.way, 3.1);
        self.move_ina(round.area, want, goal);
        let stop = if last { 0.9 } else { 0.7 };
        if ina.distance(goal) < stop || round.way.is_empty() || self.tick > round.replan {
            round.looks = Some(self.tick);
        }
        false
    }

    /// Two wrong places on the way and then the right one
    fn search_plan(&self, area: Area, right: usize) -> Vec<usize> {
        let all = spots::all(area);
        let at = |i: usize| all[i].at.xz();
        let ina = self.heart.companion.xz();
        let ground = Ground::new(area, self);
        let wrong: Vec<_> = (0..all.len())
            .filter(|&i| i != right && at(i).distance(at(right)) > 1.6 && ground.free(at(i)))
            .collect();
        let mut plans: Vec<_> = wrong
            .iter()
            .flat_map(|&a| wrong.iter().map(move |&b| (a, b)))
            .filter(|(a, b)| a != b)
            .map(|(a, b)| {
                let far = ina.distance(at(a)) + at(a).distance(at(b)) + at(b).distance(at(right));
                (far, a, b)
            })
            .collect();
        plans.sort_by(|a, b| a.0.total_cmp(&b.0));
        // One of the shorter ways, but not always the same
        let few = plans.len().min(5);
        let pick = (noise(self.tick as u32 ^ 313) * few as f32) as usize;
        let mut plan = plans.get(pick).map_or(vec![], |p| vec![p.1, p.2]);
        plan.push(right);
        plan
    }

    // ---- Tag ---------------------------------------------------------------

    fn leonie_chases(&mut self, round: &mut Round) -> bool {
        let mut t = self.tick - round.since;
        let (here, ina) = (self.feet.xz(), self.heart.companion.xz());
        if round.phase == Phase::Count {
            if t == 1 {
                self.say(0, Line::CatchMe);
            }
            if t < HOPS {
                self.move_ina(round.area, Vec2::ZERO, here);
                return false;
            }
            if t > OFF_SHE_RUNS {
                round.turn_to(Phase::Hunt, self.tick);
            }
            t = 0;
        }
        let gap = here.distance(ina);
        let level = self.feet.y - (self.heart.companion.y - SCARF);
        if t > 50 && gap < REACH && level.abs() < 0.95 {
            round.turn_to(Phase::End, self.tick);
            self.sound(Noise::Found);
            self.say(0, Line::GotIna);
            self.say(80, Line::InaCaught);
            return false;
        }
        if t == TIRED {
            self.say(0, Line::Tired);
        }
        let tired = self.ina_tired_after(t);
        // Far away she waits, hops and calls.
        let far = 5.4 - 1.6 * tired;
        round.teases = gap > if round.teases { far - 1.8 } else { far };
        if round.teases {
            if self.tick > round.warned + 700 && t < TIRED && t > 200 {
                round.warned = self.tick;
                self.say(0, Line::CatchMeToo);
            }
            self.move_ina(round.area, Vec2::ZERO, here);
            round.replan = 0;
            return false;
        }
        let ground = Ground::new(round.area, self);
        if self.tick >= round.replan || round.way.is_empty() {
            // With Leonie right behind her she decides anew all the time.
            let wait = if gap < 1.6 { 20. } else { 60. };
            round.replan = self.tick + (wait * (1. + 0.6 * noise(self.tick as u32 ^ 77))) as u64;
            let goal = ground
                .refuge(ina, here)
                .or_else(|| escape(&ground, ina, here));
            round.way = goal
                .and_then(|goal| ground.way(ina, goal))
                .unwrap_or_default();
        }
        // At first she slips away with a dash whenever Leonie gets close.
        let dash = if gap < 2.1 { 1.5 } else { 0.4 };
        let fresh = 1. - ease(t as f32, 700., 1300.);
        // In the end she only trots, so that small children catch her as well.
        let spent = ease(t as f32, 2300., 3300.);
        let pace = 5.3 - 2.7 * tired - 1.3 * spent + dash * fresh;
        let run = self.along(&mut round.way, pace);
        // Zigzag, wide turns far away and small ones with Leonie at her heels
        let bend = 0.55 * ((gap - 1.) / 2.).clamp(0.2, 1.) * (t as f32 * 0.062).sin();
        let want = Vec2::from_angle(bend).rotate(run);
        self.move_ina(round.area, want, here);
        false
    }
    fn ina_tired_after(&self, t: u64) -> f32 {
        ease(t as f32, TIRED as f32, TIRED as f32 + 500.)
    }

    /// The tower is home. Up there and on everything that hangs on it nobody is
    /// caught.
    pub fn at_haus(&self) -> bool {
        if !self.at_playground() {
            return false;
        }
        let toy = matches!(self.riding(), Some(Interaction::Play(_)));
        let up = self.feet.y > 0.9 && self.nearby(TOWER, 3.2) && self.grounded;
        toy || up || playground::on_deck(self.feet)
    }

    fn ina_chases(&mut self, round: &mut Round) -> bool {
        let t = self.tick - round.since;
        let (here, ina) = (self.feet.xz(), self.heart.companion.xz());
        if round.phase == Phase::Count {
            if t == 1 {
                self.say(0, Line::InaRuns);
            }
            self.move_ina(round.area, Vec2::ZERO, here);
            if t > LEAD {
                round.turn_to(Phase::Hunt, self.tick);
            }
            return false;
        }
        let gap = here.distance(ina);
        let safe = self.at_haus();
        let high = self.feet.y - garden::floor(self.feet.with_y(0.));
        if !safe && gap < REACH - 0.1 && high < 0.6 {
            round.turn_to(Phase::End, self.tick);
            self.sound(Noise::Found);
            self.say(0, Line::GotLeonie);
            return false;
        }
        if t > GIVE_UP {
            round.turn_to(Phase::End, self.tick);
            round.gave_up = true;
            self.say(20, Line::TooFast);
            return false;
        }
        round.teases = safe && gap < 2.6;
        if self.tick > round.warned + 900 {
            let line = if round.teases {
                Some(Line::Safe)
            } else if !safe && gap < 1.7 && t > 150 {
                Some(Line::Nearly)
            } else {
                None
            };
            if let Some(line) = line {
                round.warned = self.tick;
                self.say(0, line);
            }
        }
        if self.tick >= round.replan {
            round.replan = self.tick + 22;
            let ground = Ground::new(round.area, self);
            round.way = ground.way(ina, here).unwrap_or_default();
        }
        // Slower than Leonie, and slower still after a while
        let pace = 4.2 - 1.2 * ease(t as f32, 1800., 2800.);
        let want = if round.teases {
            Vec2::ZERO
        } else {
            self.along(&mut round.way, pace)
        };
        self.move_ina(round.area, want, here);
        false
    }

    // ---- The end -----------------------------------------------------------

    /// Both laugh and come together where nothing hides them. True when the hug
    /// can begin.
    fn laugh(&mut self, round: &mut Round) -> bool {
        let t = self.tick - round.since;
        let (here, ina) = (self.feet.xz(), self.heart.companion.xz());
        // Up on the tower and in the air she first comes down by herself.
        let low = self.grounded && self.riding().is_none() && self.feet.y < 0.9;
        if round.down.is_none() && low {
            round.down = Some(self.tick);
            let ground = Ground::new(round.area, self);
            // Never right at the den, where she would have to crawl
            let den = |p: Vec2| {
                let near = [-0.3, 0., 0.3].map(|x| p + vec2(x, -0.3));
                round.area == Area::Room && near.into_iter().any(low_roof)
            };
            let room = |p: Vec2| {
                let friend = p + Vec2::X * 0.86;
                !den(p) && ground.flat(p) && ground.flat(friend) && ground.in_view(p)
            };
            // A few steps further there may be a better view.
            let good = ground
                .find(here, |p| !den(p) && ground.stage(p))
                .filter(|p| p.distance(here) < 5.);
            if let Some(p) = good.or_else(|| ground.find(here, room)) {
                round.steps = ground.way(here, p).unwrap_or_default();
                round.way = ground.way(ina, p + Vec2::X * 0.86).unwrap_or_default();
            }
        }
        let Some(down) = round.down else {
            self.move_ina(round.area, Vec2::ZERO, here);
            return false;
        };
        while round.steps.first().is_some_and(|p| p.distance(here) < 0.09) {
            round.steps.remove(0);
        }
        let start = if round.gave_up { 200 } else { 45 };
        let want = if t < start {
            Vec2::ZERO
        } else {
            self.along(&mut round.way, 3.4)
        };
        self.move_ina(round.area, want, here);
        if round.steps.is_empty() && self.speed < 0.3 {
            // They look at each other.
            let to = self.heart.companion.xz() - here;
            self.yaw += wrap(to.x.atan2(to.y) - self.yaw) * 0.12;
        }
        let words = self
            .games
            .lines
            .iter()
            .map(|(start, line)| start + line.lasts())
            .max()
            .unwrap_or(0);
        let met = round.steps.is_empty() && round.way.is_empty() && t > 150;
        met && self.tick >= words || self.tick > down + 700
    }

    // ---- Ina's feet --------------------------------------------------------

    /// The next steps of a way
    fn along(&self, way: &mut Vec<Vec2>, pace: f32) -> Vec2 {
        let at = self.heart.companion.xz();
        while way
            .first()
            .is_some_and(|p| p.distance(at) < if way.len() > 1 { 0.24 } else { 0.10 })
        {
            way.remove(0);
        }
        let Some(p) = way.first() else {
            return Vec2::ZERO;
        };
        let to = *p - at;
        let slow = if way.len() == 1 {
            (to.length() * 5.).min(pace)
        } else {
            pace
        };
        to.normalize_or_zero() * slow
    }

    fn move_ina(&mut self, area: Area, want: Vec2, face: Vec2) {
        let was = self.heart.companion;
        let at = was.xz();
        let mut v = self.games.ina.velocity;
        v += (want - v) * 0.13;
        let mut next = at + v * DT;
        let ground = Ground::new(area, self);
        if !ground.free(next) {
            // Along the edge, never into the furniture. Out of it is always allowed.
            next = [vec2(next.x, at.y), vec2(at.x, next.y)]
                .into_iter()
                .find(|p| ground.free(*p))
                .unwrap_or(if ground.free(at) { at } else { next });
            v = (next - at) / DT;
        }
        let height = if area == Area::Garden {
            garden::floor(vec3(next.x, was.y - SCARF, next.y))
        } else {
            0.
        } + SCARF;
        let y = was.y + (height - was.y).clamp(-0.05, 0.05);
        self.heart.companion = vec3(next.x, y, next.y);
        self.heart.step += next.distance(at) * 4.6;
        let ina = &mut self.games.ina;
        ina.velocity = v;
        let goal = if v.length() > 0.4 { v } else { face - next };
        if goal.length() > 0.05 {
            ina.yaw += wrap(goal.x.atan2(goal.y) - ina.yaw) * 0.14;
        }
    }
}

/// When every place is closer to Leonie: the direction with the most room, never
/// straight into her arms.
fn escape(ground: &Ground, ina: Vec2, leonie: Vec2) -> Option<Vec2> {
    if !ground.free(ina) {
        return ground.nearest(ina); // First out of the flowerbed
    }
    let away = (ina - leonie).normalize_or(Vec2::Y);
    (0..16)
        .filter_map(|k| {
            let d = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.);
            let far = [3.2, 2.2, 1.3]
                .into_iter()
                .find(|r| ground.clear(ina, ina + d * r))?;
            let along = (leonie - ina).dot(d).clamp(0., far);
            let nearest = (ina + d * along).distance(leonie);
            let goal = ina + d * far;
            let score =
                d.dot(away) + 1.8 * ground.open(goal) + 0.5 * far - 2. * (1.2 - nearest).max(0.);
            Some((score, goal))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|p| p.1)
}
