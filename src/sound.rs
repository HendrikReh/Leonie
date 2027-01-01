//! Music, sounds and ambience. `Ear` compares the journey with the previous tick of
//! the fixed game clock and names what became audible. Voices always come first:
//! while somebody speaks, everything here steps back.
use crate::{
    Journey, Menu, Profiles,
    bricks::{COUNT, Choice, Kind, Landing, SET},
    controls::{OPTION_MUSIC, Page},
    enchantment::{self, Wonder},
    games::Noise,
    garden, gate, glade,
    glide::{floating, noise},
    home::{self, Door},
    homes,
    location::Place,
    lumies::{Lumie, TRIO},
    luna,
    movement::{Goal, Interaction, MAX_BOUNCE},
    owl::Heard,
    play::Toy,
    playground::{self, Fun, Pendulum, Play},
    voice::Line,
    wash::BASINS,
};
use bevy::{audio::Volume, prelude::*};

// tools/make_sounds.py computes these files. A missing one fails the build.
macro_rules! clips {
    (@files $id:ident) => {
        &[include_bytes!(concat!("../assets/sounds/", stringify!($id), ".ogg")) as &[u8]]
    };
    (@files $id:ident $($take:literal)+) => {
        &[$(include_bytes!(concat!("../assets/sounds/", stringify!($id), $take, ".ogg")) as &[u8],)+]
    };
    ($($id:ident $($take:literal)*;)+) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Clip { $($id,)+ }
        impl Clip {
            const ALL: &[Self] = &[$(Self::$id,)+];
            fn files(self) -> &'static [&'static [u8]] {
                match self { $(Self::$id => clips!(@files $id $($take)*),)+ }
            }
        }
    };
}

clips! {
    StepWood 1 2 3 4 5; StepRug 1 2 3 4 5; StepGrass 1 2 3 4 5;
    StepTile 1 2 3 4; StepStone 1 2 3 4; StepSoft 1 2 3; Rung 1 2 3 4;
    Jump 1 2 3; AirJump; Land 1 2 3; Bounce; Cap; Slide;
    StepSand 1 2 3 4; Swing 1 2; Creak 1 2;
    Dig 1 2; Pat 1 2; Cake; Treasure; Crumble;
    BlockUp 1 2; BlockDown 1 2; Stack; Push 1 2 3 4;
    Clack 1 2 3 4; Turn 1 2; ChestOpen; ChestClose; Card; Built;
    ToyUp 1 2 3; ToyDown 1 2; Hug;
    DoorOpen; DoorClose; GlassDoor;
    Star; Bud; Wave 1 2; BigWave; Charge; Slam;
    Flowers; Bubbles; Roots; Hats; Cups; Lumie; Finale;
    Portal; Dust; Bloom;
    Petal 1 2 3; PetalLand 1 2; Unfold; Glimmer; GateOpen; Through; Updraft;
    FusselPeek; FusselHappy; FusselFright; Patter 1 2 3; Pluck; Wool;
    BreathIn; BreathOut; Sigh; LeavesFly;
    PaperStir; Wing 1 2 3; Hoot 1 2;
    Frog 1 2; Purr; InaSniff 1 2 3; InaHappy 1 2 3;
    Rustle 1 2; Caught;
    Tick 1 2; Cuckoo; Lid 1 2;
    Foam 1 2 3; Pop 1 2 3; Flush; Faucet 1 2; Clean;
    MenuMove; MenuOk; MenuBack;
    RoomAir; HomeAir; GardenAir; PondAir; IslandAir; GlideAir; WoodAir; WindAir;
    TapAir; ShowerAir;
}

/// Seamless loops, present as long as Leonie is near enough
const AIRS: [Clip; 10] = [
    Clip::RoomAir,
    Clip::HomeAir,
    Clip::GardenAir,
    Clip::PondAir,
    Clip::IslandAir,
    Clip::GlideAir,
    Clip::WoodAir,
    Clip::WindAir,
    Clip::TapAir,
    Clip::ShowerAir,
];

/// Two takes of the same theme for every place, see tools/make_music.py
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Tune {
    Title,
    Room,
    Home,
    Garden,
    Island,
}

impl Tune {
    const ALL: [Self; 5] = [
        Self::Title,
        Self::Room,
        Self::Home,
        Self::Garden,
        Self::Island,
    ];
    fn takes(self) -> [&'static [u8]; 2] {
        macro_rules! takes {
            ($name:literal) => {
                [
                    include_bytes!(concat!("../assets/music/", $name, "1.ogg")),
                    include_bytes!(concat!("../assets/music/", $name, "2.ogg")),
                ]
            };
        }
        match self {
            Self::Title => takes!("Title"),
            Self::Room => takes!("Room"),
            Self::Home => takes!("Home"),
            Self::Garden => takes!("Garden"),
            Self::Island => takes!("Island"),
        }
    }
}

const CLOCK: Vec2 = vec2(-7.7, 3.62);
const POT: Vec2 = vec2(-11.6, 10.57);
/// The first notes of the theme in semitones. The five stars of the bedroom play them.
const THEME: [i32; 5] = [0, 5, 7, 9, 12];
/// Steps for everything that grows: storeys, jumps, stars
const SCALE: [i32; 8] = [0, 2, 4, 7, 9, 12, 14, 16];

/// The scene falls silent before the sneeze. Afterwards the theme returns.
const HUSH: std::ops::Range<u64> = 1210..2420;
/// The theme plays on in the garden once Ina is awake.
const AFTERGLOW: u64 = 3000;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Cue {
    clip: Clip,
    gain: f32,
    speed: f32,
}

impl Cue {
    fn new(clip: Clip) -> Self {
        Self {
            clip,
            gain: 1.,
            speed: 1.,
        }
    }
    fn gain(mut self, gain: f32) -> Self {
        self.gain *= gain;
        self
    }
    fn tone(mut self, semitones: i32) -> Self {
        self.speed *= 2_f32.powf(semitones as f32 / 12.);
        self
    }
}

fn scale(i: usize) -> i32 {
    SCALE[i.min(SCALE.len() - 1)]
}

/// Loudness of something at a fixed place, 1 right beside it
fn near(game: &Journey, p: Vec2, reach: f32) -> f32 {
    1. / (1. + (game.player.feet.xz().distance(p) / reach).powi(2))
}

/// What Leonie's shoes touch. The rugs and tiles follow the scripts in art/.
fn ground(game: &Journey) -> Clip {
    let p = game.player.feet.xz();
    let within = |p: Vec2, c: Vec2, half: Vec2| (p - c).abs().cmple(half).all();
    match Place::of(game) {
        Place::Island if game.climb.on.is_some() => Clip::StepSoft,
        Place::Tunnel | Place::Island | Place::Glade => Clip::StepGrass,
        Place::Garden => {
            let q = p - vec2(garden::X, garden::Z);
            let slab = |x: f32, z: f32, r: f32| q.distance(vec2(x, z)) < r;
            if garden::cap(game.player.feet).is_some() {
                Clip::StepSoft
            } else if playground::area(game.player.feet) {
                if playground::in_sand(game.player.feet) {
                    Clip::StepSand
                } else if game.player.feet.y > 0.15 {
                    Clip::StepWood
                } else {
                    Clip::StepGrass
                }
            } else if within(q, vec2(6.95, 6.38), vec2(2.25, 1.25)) {
                Clip::StepWood
            } else if (0..8).any(|i| slab(0., 4.76 - 0.94 * i as f32, 0.45))
                || (0..9).any(|i| slab(-8.3, 2.77 - 0.63 * i as f32, 0.28))
            {
                Clip::StepStone
            } else {
                Clip::StepGrass
            }
        }
        Place::Home => {
            if game.in_foam() {
                Clip::Foam
            } else if home::spring(game.player.feet).is_some() && game.player.feet.y > 0.4 {
                Clip::StepSoft
            } else if game.player.feet.y > 0.3 {
                Clip::StepWood
            } else if ((p - vec2(3.15, 6.42)) / vec2(0.86, 0.46)).length() < 1.
                || ((p - vec2(-10.35, 17.06)) / vec2(0.62, 0.40)).length() < 1.
            {
                Clip::StepRug // The mats in front of the tub and the toilet
            } else if p.x < home::EAST && (7.5..home::KITCHEN).contains(&p.y)
                || home::bathroom(p)
                || home::closet(p)
            {
                Clip::StepTile
            } else if within(p, vec2(-11., 0.35), vec2(2.31, 2.13))
                || p.distance(vec2(-2.45, 11.1)) < 1.5
            {
                Clip::StepRug
            } else {
                Clip::StepWood
            }
        }
        Place::Room => {
            if game.on_bed() {
                Clip::StepSoft
            } else if game.crawling()
                || game.inside()
                || game.player.feet.y < 0.2 && within(p, vec2(0., 1.25), vec2(4.64, 2.43))
            {
                Clip::StepRug
            } else {
                Clip::StepWood
            }
        }
    }
}

/// Everything that can be heard when it changes
struct Seen {
    tick: u64,
    feet: Vec3,
    stride: i32,
    fall: f32,
    grounded: bool,
    airborne: bool,
    air_used: bool,
    level: u8,
    slid: bool,
    carried: Option<usize>,
    turn: u8,
    choice: Choice,
    card: Option<usize>,
    chest: bool,
    party: Option<u64>,
    push: Option<u64>,
    shove: Option<(u64, usize)>,
    snap: Option<(u64, usize)>,
    held: Option<Toy>,
    awake: bool,
    hug: bool,
    doors: [bool; Door::ALL.len()],
    outside: bool,
    stars: usize,
    buds: usize,
    frog: Option<u64>,
    picnic: Option<u64>,
    luna: bool,
    pulse: Option<u64>,
    impact: Option<u64>,
    travel: bool,
    landed: Option<u64>,
    bloom: Option<u64>,
    /// How brightly the bud glows, and whether the wind carries her up
    glimmer: f32,
    rising: bool,
    lifted: bool,
    /// The blossom below her feet, and how many grew to help her
    step: Option<usize>,
    helpers: usize,
    island: bool,
    glade: bool,
    swings: [Pendulum; 2],
    fun: Option<Fun>,
    cakes: Option<u64>,
    crumbs: usize,
    treasure: Option<u64>,
    hidden: Option<u64>,
    /// Ina's own steps during a game, and what is heard from her
    patter: Option<i32>,
    noise: Option<(u64, Noise)>,
    choice_of_games: Option<crate::games::Sport>,
    /// On the way over the edge of the tub, in the foam and at the chain
    hops: bool,
    splash: Option<(u64, bool)>,
    pulled: [Option<u64>; 2],
    /// Where she sits or washes, whether she is there already, and her clean hands
    stay: Option<crate::wash::Stay>,
    settled: bool,
    taps: [bool; BASINS.len()],
    clean: bool,
    rain: Option<u64>,
}

impl Seen {
    fn of(game: &Journey) -> Self {
        Self {
            tick: game.tick,
            feet: game.player.feet,
            stride: (game.player.step / std::f32::consts::PI).floor() as i32,
            fall: game.player.vertical_speed(),
            grounded: game.player.grounded,
            airborne: game.airborne(),
            air_used: game.heart.air_used,
            level: game.player.bounce.level,
            slid: game.slide_progress().is_some_and(|s| s > 0.25),
            carried: game.bricks.carried,
            turn: game.bricks.turn,
            choice: game.bricks.choice,
            card: game.bricks.card,
            chest: game.bricks.lid > 0.,
            party: game.bricks.party.as_ref().map(|p| p.tick),
            push: game.cat.last_push.map(|p| p.0),
            shove: game.bricks.shoved.map(|s| (s.tick, s.part)),
            snap: game.bricks.snapped,
            held: game.friends.held,
            awake: game.awake(),
            hug: game.goal == Goal::Hug,
            doors: Door::ALL.map(|d| game.home.open(d)),
            outside: game.outside(),
            stars: game.sparks.iter().filter(|s| **s).count(),
            buds: game.garden.lit.iter().flatten().count(),
            frog: game.garden.frog_start,
            picnic: game.garden.picnic_start,
            luna: game.luna_says().is_some()
                || !game.passage.luna && game.nearby(garden::LUNA, 2.4),
            pulse: game.heart.pulse.map(|p| p.start),
            impact: game.magic.impact.map(|p| p.0),
            travel: game.passage.start().is_some(),
            landed: game.passage.landed,
            bloom: game.passage.bloom_tick,
            glimmer: game.glimmer(0.),
            rising: game.rising(),
            lifted: game.climb.lifted(),
            step: game.climb.step().filter(|_| game.passage.island()),
            helpers: game.climb.helpers(),
            island: game.passage.island(),
            glade: game.passage.glade(),
            swings: game.playground.swings,
            fun: game.playground.fun.map(|f| f.0),
            cakes: game.playground.sand.cakes.last().map(|c| c.born),
            crumbs: game.playground.sand.crumbs.len(),
            treasure: game.playground.sand.treasure.map(|t| t.1),
            hidden: game.playground.sand.hidden_at,
            patter: (game.in_round() && game.games.ina.speed() > 1.)
                .then(|| (game.heart.step / std::f32::consts::PI).floor() as i32),
            noise: game.games.noise,
            choice_of_games: game.games.choice,
            hops: game.bathing() && !game.in_foam(),
            splash: game.bath.splash,
            pulled: game.wash.pulled,
            stay: game.staying(),
            settled: game.settled(0.) == 1.,
            taps: std::array::from_fn(|i| game.jet(i, 0.) > 0.),
            clean: (0..BASINS.len()).any(|i| game.shaken(i, 0.).is_some()),
            rain: game.wash.rain,
        }
    }
}

#[derive(Resource, Default)]
struct Ear {
    cut: bool,
    seen: Option<Seen>,
    /// Sounds that start a little later
    waiting: Vec<(u64, Cue)>,
    pushed: u64,
    purred: Option<u64>,
    sniff: u64,
    heard: Vec<Cue>,
}

impl Ear {
    fn play(&mut self, cue: Cue) {
        self.heard.push(cue);
    }
    fn later(&mut self, game: &Journey, ticks: u64, cue: Cue) {
        self.waiting.push((game.tick + ticks, cue));
    }

    fn listen(&mut self, game: &Journey, speaking: bool) {
        let now = Seen::of(game);
        let Some(was) = self.seen.take() else {
            return self.settle(now);
        };
        if now.tick == was.tick {
            self.seen = Some(was);
            return;
        }
        // A new game or a loaded profile starts silently.
        if now.tick != was.tick + 1 {
            return self.settle(now);
        }
        let tick = now.tick;
        for (_, cue) in self.waiting.extract_if(.., |(due, _)| *due <= tick) {
            self.heard.push(cue);
        }
        if let Some(t) = game.scene() {
            self.scene(game, t);
        } else {
            self.moves(game, &was, &now);
            self.things(game, &was, &now);
            self.magic(game, &was, &now);
            self.playground(game, &was, &now);
            self.games(game, &was, &now);
            self.creatures(game, &was, &now, speaking);
            if let Some(run) = game.story {
                use crate::timeline::Scene;
                let t = game.tick - run.start;
                match run.scene {
                    Scene::Luna => self.meeting(game, t),
                    Scene::MoveIn => self.house(game, t),
                    Scene::Gate => self.gate(game, t),
                    Scene::Bear | Scene::Awakening => {} // handled by the wood and paired rig
                }
            }
            self.wood(game);
            self.owl(game);
        }
        self.seen = Some(now);
    }

    fn take_cut(&mut self, game: &Journey) -> bool {
        // A skip in PreUpdate can resume playback on a frame without a
        // fixed tick. Discard old sounds before unpausing any sink.
        if self
            .seen
            .as_ref()
            .is_some_and(|seen| seen.tick != game.tick)
        {
            self.settle(Seen::of(game));
        }
        std::mem::take(&mut self.cut)
    }

    fn settle(&mut self, now: Seen) {
        self.cut = true;
        self.waiting.clear();
        self.heard.clear();
        self.pushed = 0;
        self.purred = None;
        self.sniff = now.tick + 900;
        self.seen = Some(now);
    }

    fn scene(&mut self, game: &Journey, t: u64) {
        match t {
            0 => self.play(Cue::new(Clip::Bloom).gain(0.7)),
            1250 => self.play(Cue::new(Clip::InaSniff).gain(0.8)),
            3650 => self.play(Cue::new(Clip::Hug)),
            _ => {}
        }
        self.sniff = game.tick + 900;
    }

    /// Fussel speaks no words, he squeaks. Luna purrs when she has settled down.
    fn meeting(&mut self, game: &Journey, t: u64) {
        match t {
            95 | 1005 => self.play(Cue::new(Clip::Rustle).gain(0.5)),
            226 => self.play(Cue::new(Clip::Rustle).gain(0.35)),
            118 => self.play(Cue::new(Clip::FusselPeek)),
            250 => self.play(Cue::new(Clip::FusselPeek).tone(2).gain(0.8)),
            // Quick little feet on the way out and back
            295..=380 if t.is_multiple_of(9) => self.play(Cue::new(Clip::Patter)),
            725..=800 if t.is_multiple_of(7) => self.play(Cue::new(Clip::Patter).tone(2)),
            412 => self.play(Cue::new(Clip::Petal).tone(7).gain(0.4)),
            luna::PLUCK => self.play(Cue::new(Clip::Pluck)),
            505 => self.play(Cue::new(Clip::FusselHappy)),
            640 => self.play(Cue::new(Clip::Patter).tone(-4)),
            660 => self.play(Cue::new(Clip::FusselFright)),
            luna::ROLL => self.play(Cue::new(Clip::Wool)),
            2250 => self.play(Cue::new(Clip::Purr).gain(0.8)),
            1100..=1190 if t.is_multiple_of(22) => {
                self.play(Cue::new(Clip::StepGrass).tone(3).gain(0.7));
            }
            1282 => self.play(Cue::new(Clip::Turn).tone(6).gain(0.5)),
            luna::CALL => {
                for i in 0..=crate::climb::TOP {
                    let cue = Cue::new(Clip::Unfold).tone(scale(i)).gain(0.7);
                    self.later(game, 22 * i as u64 + 8, cue);
                }
            }
            _ => {}
        }
        self.sniff = game.tick + 900;
    }

    /// Fips finds his house.
    fn house(&mut self, game: &Journey, t: u64) {
        let chirp = |tone| Cue::new(Clip::Lumie).tone(tone);
        match t {
            homes::OFF => self.play(chirp(4).gain(0.8)),
            300 => self.play(chirp(7).gain(0.5)),
            homes::IN => {
                self.play(Cue::new(Clip::BlockDown).tone(7).gain(0.5));
                for (i, tone) in [0, 4, 7].into_iter().enumerate() {
                    self.later(game, 18 + 16 * i as u64, chirp(tone).gain(0.7));
                }
            }
            _ => {}
        }
        self.sniff = game.tick + 900;
    }
    /// The way through the blossoms, the giant flowers and the sleeping bear
    fn wood(&mut self, game: &Journey) {
        if game.passing() == Some(20) {
            self.play(Cue::new(Clip::Through));
        }
        if !game.passage.glade() {
            return;
        }
        for i in 0..glade::FLOWERS {
            if game.rings(i) {
                self.play(Cue::new(Clip::Bud).tone(scale(i)).gain(0.8));
            }
        }
        // All of them sing the scale once more.
        if game.chorus(0.) == Some(90.) {
            for i in 0..glade::FLOWERS {
                let cue = Cue::new(Clip::Bud).tone(scale(i)).gain(0.6);
                self.later(game, 26 * i as u64, cue);
            }
            self.later(game, 26 * 8 + 10, Cue::new(Clip::InaHappy).gain(0.8));
        }
        let scene = game.listening();
        if let Some(lungs) = game.lungs() {
            let clip = match lungs {
                glade::Lungs::In => Clip::BreathIn,
                glade::Lungs::Out => Clip::BreathOut,
                glade::Lungs::Sigh => Clip::Sigh,
            };
            // In the scene the camera is beside him.
            let loud = if scene.is_some() {
                1.
            } else {
                near(game, glade::HILL.xz(), 4.5)
            };
            self.play(Cue::new(clip).gain(loud));
        }
        if let Some(t) = scene {
            if t == glade::BARE + 6 {
                self.play(Cue::new(Clip::LeavesFly));
            }
            self.sniff = game.tick + 900;
        }
    }
    /// The bud feels the hug and opens.
    fn gate(&mut self, game: &Journey, t: u64) {
        match t {
            20 => self.play(Cue::new(Clip::Glimmer).gain(0.8)),
            gate::OPEN => self.play(Cue::new(Clip::GateOpen)),
            480 => self.play(Cue::new(Clip::InaHappy)),
            _ => {}
        }
        self.sniff = game.tick + 900;
    }

    /// The owl from the picture. It is never loud, not even close by.
    fn owl(&mut self, game: &Journey) {
        let Some(noise) = game.owl_noise() else {
            return;
        };
        let gain = near(game, noise.1.xz(), 6.5);
        match noise.0 {
            Heard::Paper => {
                self.play(Cue::new(Clip::PaperStir));
                self.sniff = self.sniff.max(game.tick + 900);
            }
            Heard::Wing => self.play(Cue::new(Clip::Wing).gain(gain)),
            Heard::Feet => self.play(Cue::new(Clip::Patter).tone(-7).gain(gain)),
            Heard::Hoot => {
                self.play(Cue::new(Clip::Hoot).gain(gain.sqrt()));
                self.sniff = self.sniff.max(game.tick + 300);
            }
        }
    }

    fn moves(&mut self, game: &Journey, was: &Seen, now: &Seen) {
        let hangs = matches!(game.riding(), Some(Interaction::Play(Play::Rails { .. })));
        let climbing = game.climbing() || hangs;
        if now.stride != was.stride && climbing {
            self.play(Cue::new(Clip::Rung).tone(((now.feet.y * 2.) as i32).min(3)));
        } else if now.stride != was.stride && now.grounded && game.riding().is_none() {
            // Left and right shoe never sound quite the same.
            let foot = 0.96 + 0.05 * (now.stride & 1) as f32 + 0.05 * noise(now.stride as u32);
            let mut cue = Cue::new(ground(game)).gain((0.45 + 0.11 * game.player.speed).min(1.));
            cue.speed = foot * if game.crawling() { 0.84 } else { 1. };
            self.play(cue);
        }
        if now.slid && !was.slid {
            self.play(Cue::new(Clip::Slide));
        }
        if now.fall > 3. && now.fall > was.fall + 2. {
            self.play(if now.level > 0 {
                Cue::new(Clip::Bounce).tone(scale(now.level as usize - 1))
            } else if now.air_used && !was.air_used {
                Cue::new(Clip::AirJump)
            } else if let Some(step) = was.step.filter(|_| was.grounded) {
                // Higher and higher around the tree
                Cue::new(Clip::Petal).tone(scale(step / 2))
            } else if game.magic.spring.is_some() && was.grounded {
                Cue::new(Clip::Cap)
            } else {
                Cue::new(Clip::Jump)
            });
            if now.level == MAX_BOUNCE && was.level < MAX_BOUNCE && now.awake {
                self.later(game, 35, Cue::new(Clip::InaHappy));
            }
        }
        if now.impact != was.impact {
            self.play(Cue::new(Clip::Slam));
        } else if was.airborne && now.grounded && !was.travel && !game.in_foam() {
            let hard = (-was.fall / 6.5).clamp(0.3, 1.);
            self.play(match (now.step, ground(game)) {
                (Some(step), _) if step < crate::climb::TOP => {
                    Cue::new(Clip::PetalLand).tone(scale(step / 2)).gain(hard)
                }
                (_, Clip::StepSoft) => Cue::new(Clip::StepSoft).gain(hard),
                _ => Cue::new(Clip::Land).gain(hard),
            });
        }
        if now.helpers > was.helpers {
            self.play(Cue::new(Clip::Unfold));
        }
        if now.lifted && !was.lifted {
            self.play(Cue::new(Clip::Updraft).tone(5).gain(0.6));
        }
    }

    fn building(&mut self, game: &Journey, was: &Seen, now: &Seen) {
        let bricks = &game.bricks;
        if now.carried.is_some() && was.carried.is_none() {
            self.play(Cue::new(Clip::BlockUp));
        } else if now.carried.is_some() && now.turn != was.turn {
            self.play(Cue::new(Clip::Turn));
        } else if now.carried.is_none() && now.choice != was.choice && now.chest {
            self.play(Cue::new(Clip::Turn).tone(5));
        }
        let mut loud = 0;
        for i in 0..COUNT {
            let Some((tick, landing)) = bricks.landing(i) else {
                continue;
            };
            if tick != now.tick || loud == 3 {
                continue;
            }
            loud += 1;
            let tone = scale(i % 8);
            self.play(match (landing, bricks.storey(i)) {
                (Landing::Set, 0) => Cue::new(Clip::BlockDown),
                (Landing::Set, n) => Cue::new(Clip::Stack).tone(scale(n - 1)),
                (Landing::Fall, _) => Cue::new(Clip::Clack).tone(tone - 7),
                (Landing::Home, _) => Cue::new(Clip::BlockDown).tone(tone).gain(0.7),
            });
        }
        if now.chest != was.chest {
            self.play(Cue::new(if now.chest {
                Clip::ChestOpen
            } else {
                Clip::ChestClose
            }));
        }
        if now.party.is_some() && now.party != was.party {
            self.later(game, 34, Cue::new(Clip::Built));
            if now.awake {
                self.later(game, 130, Cue::new(Clip::InaHappy));
            }
        } else if now.card != was.card && now.party == was.party {
            self.play(Cue::new(Clip::Card));
        }
    }

    /// Foam, soap bubbles and the water behind the chain
    fn washing(&mut self, game: &Journey, was: &Seen, now: &Seen) {
        if now.hops && !was.hops && was.grounded {
            self.play(Cue::new(Clip::Jump));
        }
        if now.splash != was.splash && now.splash.is_some_and(|s| s.1) {
            self.play(Cue::new(Clip::Foam).gain(1.5));
            self.later(game, 40, Cue::new(Clip::Bubbles).gain(0.7));
            if now.awake && !game.in_round() {
                self.later(game, 130, Cue::new(Clip::InaHappy).gain(0.8));
            }
        } else if now.splash != was.splash {
            self.play(Cue::new(Clip::Foam));
        }
        // Now and then a bubble bursts under the ceiling.
        if game.tick.is_multiple_of(29) && game.frothy(game.tick as f32 - 200.) {
            let dice = noise((game.tick / 29) as u32);
            if dice > 0.35 {
                let far = near(game, crate::bath::TUB, 3.5);
                let tone = scale((dice * 40.) as usize % 5);
                self.play(Cue::new(Clip::Pop).tone(tone).gain(far * dice));
            }
        }
        if now.pulled != was.pulled {
            self.play(Cue::new(Clip::Flush));
        }
        // Up onto the seat or to the basin, water on and off, foam between the hands
        if now.stay.is_some() && was.stay.is_none() {
            self.play(Cue::new(Clip::Jump));
        }
        if now.settled && !was.settled {
            let soft = matches!(now.stay, Some(crate::wash::Stay::Loo(_)));
            self.play(Cue::new(if soft { Clip::Lid } else { ground(game) }).gain(0.7));
        }
        if now.taps != was.taps {
            self.play(Cue::new(Clip::Faucet));
        }
        let rubs = (0..BASINS.len()).any(|i| game.lather(i, 0.) > 0.5);
        if rubs && game.tick.is_multiple_of(42) {
            self.play(Cue::new(Clip::Foam).gain(0.55));
        }
        if now.clean && !was.clean {
            self.play(Cue::new(Clip::Clean));
        }
        if now.rain != was.rain {
            self.play(Cue::new(Clip::Faucet).tone(-3));
            if now.rain.is_some() && now.awake {
                self.later(game, 150, Cue::new(Clip::InaHappy).gain(0.7));
            }
        }
    }

    fn things(&mut self, game: &Journey, was: &Seen, now: &Seen) {
        self.building(game, was, now);
        self.washing(game, was, now);
        if now.push != was.push && now.push.is_some() && now.tick >= self.pushed + 19 {
            self.pushed = now.tick;
            self.play(Cue::new(Clip::Push));
        }
        // Long parts scrape deeper than a cube.
        if now.shove != was.shove
            && let Some((_, i)) = now.shove
            && now.tick >= self.pushed + 17
        {
            self.pushed = now.tick;
            let heavy = SET[i].wide() + i32::from(SET[i] == Kind::Pillar);
            self.play(Cue::new(Clip::Push).tone(1 - 2 * heavy).gain(1.25));
        }
        if now.snap != was.snap && now.snap.is_some() {
            self.play(Cue::new(Clip::BlockDown).gain(0.55));
        }
        if now.held != was.held && now.awake == was.awake {
            self.play(Cue::new(if now.held.is_some() {
                Clip::ToyUp
            } else {
                Clip::ToyDown
            }));
        }
        if now.hug && !was.hug {
            self.play(Cue::new(Clip::Hug));
            if now.awake && now.held.is_none() {
                self.later(game, 55, Cue::new(Clip::InaHappy));
            }
        }
        for (i, door) in Door::ALL.into_iter().enumerate() {
            if now.doors[i] != was.doors[i] {
                let clip = match (door, now.doors[i]) {
                    (Door::Glass, _) => Clip::GlassDoor,
                    (_, true) => Clip::DoorOpen,
                    (_, false) => Clip::DoorClose,
                };
                // Whoever hides listens for Ina's way through the house.
                let reach = if game.in_round() { 9. } else { 5. };
                self.play(Cue::new(clip).gain(near(game, door.center(), reach)));
            }
        }
        // Through the heart door she steps directly into the other place.
        if now.outside != was.outside && now.feet.distance(was.feet) > 1. {
            self.play(Cue::new(Clip::DoorClose));
        }
        if now.stars > was.stars {
            let note = THEME[(now.stars - 1).min(THEME.len() - 1)];
            self.play(Cue::new(Clip::Star).tone(note));
        }
        if now.buds > was.buds {
            self.play(Cue::new(Clip::Bud).tone(scale(now.buds - 1)));
        }
        if now.picnic.is_some() && now.picnic != was.picnic {
            self.play(Cue::new(Clip::Cups).gain(0.7));
        }
    }

    fn playground(&mut self, game: &Journey, was: &Seen, now: &Seen) {
        if !game.at_playground() {
            return;
        }
        for i in 0..2 {
            let (a, b) = (was.swings[i], now.swings[i]);
            let own = matches!(
                game.riding(),
                Some(Interaction::Play(Play::Swing(k))) if k == i
            );
            let loud = b.power().min(1.).sqrt() * if own { 1. } else { 0.4 };
            let mut cue = None;
            if a.angle * b.angle < 0. && loud > 0.12 {
                cue = Some(Cue::new(Clip::Swing).gain(loud * loud));
            } else if a.rate * b.rate < 0. && loud > 0.2 {
                cue = Some(Cue::new(Clip::Creak).gain(loud));
            }
            if let Some(mut cue) = cue {
                // Faster past the lowest point sounds brighter.
                cue.speed = 0.86 + 0.24 * loud + 0.04 * (b.rate > 0.) as i32 as f32;
                self.play(cue);
            }
        }
        let awake = now.awake;
        if let Some(ride) = game.play_ride() {
            match (ride.kind, ride.age) {
                (Play::Chute, 16) => self.play(Cue::new(Clip::Slide)),
                (Play::Pole, 24) => self.play(Cue::new(Clip::Slide).gain(0.6).tone(5)),
                (Play::Dig, 12 | 37 | 62) => self.play(Cue::new(Clip::Dig)),
                (Play::Bake, 46 | 60) => self.play(Cue::new(Clip::Pat)),
                (Play::Bake, 6) => self.play(Cue::new(Clip::Dig).gain(0.6).tone(4)),
                (Play::Adorn, 16) => {
                    let deco = game
                        .playground
                        .sand
                        .cake()
                        .map_or(0, |i| game.playground.sand.cakes[i].deco);
                    self.play(Cue::new(Clip::Bud).tone(scale(deco as usize)));
                }
                _ => {}
            }
        }
        if now.cakes > was.cakes {
            let place = game.playground.sand.cakes.last().unwrap().place();
            self.play(Cue::new(Clip::Cake).gain(near(game, place.xz(), 5.)));
            if game.play_ride().is_none() && awake {
                self.later(game, 40, Cue::new(Clip::InaHappy));
            }
        }
        if now.crumbs > was.crumbs {
            self.play(Cue::new(Clip::Crumble));
        }
        if now.treasure.is_some() && now.treasure != was.treasure {
            self.play(Cue::new(Clip::Treasure));
            if awake {
                self.later(game, 120, Cue::new(Clip::InaHappy));
            }
        }
        if now.hidden != was.hidden {
            self.play(Cue::new(Clip::Hats).gain(0.6));
        }
        if now.fun != was.fun && awake {
            let delay = match now.fun {
                Some(Fun::Swing(_)) => 170,
                Some(Fun::Chute) => 95,
                _ => return,
            };
            self.later(game, delay, Cue::new(Clip::InaHappy).gain(0.8));
        }
    }

    /// Ina is heard from where she is, so ears can find her as well.
    fn games(&mut self, game: &Journey, was: &Seen, now: &Seen) {
        let at = game.heart.companion.xz();
        if let Some(n) = now.patter
            && now.patter != was.patter
            && n % 2 == 0
        {
            let step = if garden::outdoors(at.extend(0.).xzy()) {
                Clip::StepGrass
            } else {
                Clip::StepRug
            };
            let foot = 5 + (n / 2).rem_euclid(2);
            let reach = if game.is_hiding() { 7. } else { 3.5 };
            self.play(Cue::new(step).tone(foot).gain(0.55 * near(game, at, reach)));
        }
        if now.noise != was.noise
            && let Some((_, noise)) = now.noise
        {
            match noise {
                // Clearly louder the closer she gets, but never lost
                Noise::Giggle => {
                    let loud = 0.25 + 1.05 * near(game, at, 3.);
                    self.play(Cue::new(Clip::InaHappy).gain(loud));
                }
                Noise::Rustle => {
                    self.play(Cue::new(Clip::Rustle).gain(0.4 + 0.6 * near(game, at, 5.)))
                }
                Noise::Slip => {
                    self.play(Cue::new(Clip::DoorClose).gain(0.7 * near(game, at, 9.)));
                }
                Noise::Nest => self.play(Cue::new(Clip::Star).tone(7).gain(0.7)),
                Noise::Found => {
                    self.play(Cue::new(Clip::Caught));
                    self.later(game, 95, Cue::new(Clip::InaHappy).gain(0.7));
                }
            }
        }
        if now.choice_of_games != was.choice_of_games && !now.hug && !was.hug && !game.in_round() {
            self.play(Cue::new(Clip::Turn).tone(5).gain(0.7));
        }
    }

    fn magic(&mut self, game: &Journey, was: &Seen, now: &Seen) {
        let tick = now.tick;
        if now.pulse != was.pulse
            && let Some(wave) = game.heart.pulse
        {
            use crate::content::Sound;
            self.play(Cue::new(match wave.mode.sound {
                Sound::Wave => Clip::Wave,
                Sound::BigWave => Clip::BigWave,
            }));
        }
        // The sound swells until the big wave leaves her hands.
        let start = game
            .content
            .stone
            .charge_ticks
            .saturating_sub(game.content.stone.charge_lead)
            .max(1);
        if game.magic.press.is_some_and(|p| tick == p + start) {
            self.play(Cue::new(Clip::Charge));
        }
        for wonder in enchantment::ALL {
            if game.magic.age(wonder, tick) != Some(0) {
                continue;
            }
            let (delay, clip) = match wonder {
                Wonder::Flowers => (5, Clip::Flowers),
                Wonder::Spring => (30, Clip::InaHappy),
                Wonder::Bubbles => (0, Clip::Bubbles),
                Wonder::Door => (95, Clip::DoorOpen),
                Wonder::Hats => (10, Clip::Hats),
                Wonder::Roots => (4, Clip::Roots),
                Wonder::Picnic => (0, Clip::Cups),
            };
            let tone = if wonder == Wonder::Door { 9 } else { 0 };
            self.later(game, delay, Cue::new(clip).tone(tone));
        }
        if game.magic.finale(tick) == Some(90) {
            self.play(Cue::new(Clip::Finale));
        }
        for who in TRIO {
            if game.lumies.age(who, tick) == Some(0) {
                self.later(game, 12, Cue::new(Clip::Lumie).tone(2 * who as i32));
            }
        }
        if game.lumies.celebration(tick) == Some(0) {
            for i in 0..3 {
                self.later(game, 28 * i, Cue::new(Clip::Lumie).tone(scale(i as usize)));
            }
        }
        // The gate in the apple tree opens.
        if game.lumies.age(Lumie::Fips, tick) == Some(345) && game.enchanted() {
            self.play(Cue::new(Clip::Portal).gain(0.8));
        }
        if now.travel && !was.travel || was.island && !now.island && !now.glade {
            self.play(Cue::new(Clip::Portal));
        }
        if now.landed.is_some() && now.landed != was.landed {
            self.play(Cue::new(Clip::Land));
        }
        let nest = game.climb.on == Some(crate::climb::TOP) && !game.passage.gate;
        if nest && now.glimmer > 0. && was.glimmer <= 0. {
            self.play(Cue::new(Clip::Glimmer));
        }
        if now.rising && !was.rising {
            self.play(Cue::new(Clip::Updraft));
        } else if was.rising && !now.rising {
            self.play(Cue::new(Clip::StepSoft));
        }
        if now.bloom.is_some() && now.bloom != was.bloom {
            let first = game.passage.first_bloom == now.bloom;
            self.play(Cue::new(Clip::Bloom).gain(if first { 1. } else { 0.6 }));
        }
    }

    fn creatures(&mut self, game: &Journey, was: &Seen, now: &Seen, speaking: bool) {
        let tick = now.tick;
        match Place::of(game) {
            Place::Home => {
                // In step with the pendulum, the bird and the lid in room/home.rs
                let clock = near(game, CLOCK, 2.6);
                if tick.is_multiple_of(100) {
                    self.play(Cue::new(Clip::Tick).gain(clock));
                }
                if matches!(tick % 2000, 35 | 155 | 275) {
                    self.play(Cue::new(Clip::Cuckoo).gain(clock.sqrt()));
                }
                if tick.is_multiple_of(280) {
                    self.play(Cue::new(Clip::Lid).gain(near(game, POT, 2.4)));
                }
            }
            Place::Garden
                if now.frog.is_some() && now.frog != was.frog || tick.is_multiple_of(1300) =>
            {
                self.play(Cue::new(Clip::Frog).gain(near(game, garden::POND.xz(), 3.5)));
            }
            _ => {}
        }
        // Luna, first in the garden and later beside the Heart Tree
        if now.luna
            && !was.luna
            && !now.travel
            && matches!(Place::of(game), Place::Garden | Place::Island)
            && self.purred.is_none_or(|t| tick > t + 900)
        {
            self.purred = Some(tick);
            self.play(Cue::new(Clip::Purr));
        }
        // Ina sniffs at the world now and then, but never into a sentence.
        let free = now.awake && !now.travel && !now.hug && !speaking;
        if tick >= self.sniff {
            if free {
                self.play(Cue::new(Clip::InaSniff));
                self.sniff = tick + 1900 + (noise(tick as u32) * 2400.) as u64;
            } else {
                self.sniff = tick + 150;
            }
        }
    }
}

/// 0 on the grass of the island, 1 in the nest
fn high(game: &Journey) -> f32 {
    ((game.player.feet.y - 2.) / 4.).clamp(0., 1.)
}

/// How loud a loop should be here and now
fn air(clip: Clip, game: &Journey) -> f32 {
    let place = Place::of(game);
    let calm = if game.scene().is_some_and(|t| HUSH.contains(&t)) {
        0.
    } else {
        1.
    };
    calm * match (clip, place) {
        (Clip::RoomAir, Place::Room) | (Clip::HomeAir, Place::Home) => 1.,
        (Clip::GardenAir, Place::Garden) => 1.,
        // The birds come in through the open glass front.
        (Clip::GardenAir, Place::Home) => {
            let door = near(game, Door::Glass.center(), 4.5);
            door * (0.12 + 0.6 * game.home.amount(Door::Glass))
        }
        (Clip::PondAir, Place::Garden) => near(game, garden::POND.xz(), 2.8).powi(2),
        (Clip::IslandAir, Place::Island) => 1.,
        (Clip::IslandAir, Place::Tunnel) => 0.6,
        (Clip::WoodAir, Place::Glade) => 1.,
        // It can already be heard through the open gate.
        (Clip::WoodAir, Place::Island) if game.passage.gate => {
            0.7 * near(game, gate::GATE.xz(), 1.6).powi(2) * game.wood(0.) * high(game)
        }
        (Clip::WindAir, Place::Island) if game.rising() => 0.8,
        (Clip::WindAir, Place::Island) if game.passage.gate => {
            near(game, gate::WIND.xz(), 1.9).powi(2) * (1. - high(game))
        }
        (Clip::GlideAir, _) if floating(game) => 1.,
        (Clip::TapAir, Place::Home) => (0..BASINS.len())
            .map(|i| game.jet(i, 0.))
            .fold(0., f32::max),
        (Clip::ShowerAir, Place::Home) => game.raining(0.) * near(game, crate::wash::TRAY, 3.),
        _ => 0.,
    }
}

/// The tune that belongs here. None is an intended silence.
fn tune(menu: &Menu, game: &Journey) -> Option<Tune> {
    if menu.at_title() {
        return Some(Tune::Title);
    }
    if let Some(t) = game.scene() {
        return if t < HUSH.start {
            Some(Tune::Garden)
        } else if t < HUSH.end {
            None
        } else {
            Some(Tune::Title)
        };
    }
    Some(match Place::of(game) {
        Place::Room => Tune::Room,
        Place::Home => Tune::Home,
        Place::Garden => {
            let glows = |start: u64| game.tick < start + AFTERGLOW;
            if game.heart.release.is_some_and(glows) {
                Tune::Title
            } else {
                Tune::Garden
            }
        }
        Place::Tunnel | Place::Island | Place::Glade => Tune::Island,
    })
}

/// The music files are as loud as the voices. This makes them a background.
const MUSIC: f32 = 0.30;

/// Moves `x` towards `goal`, `seconds` for the whole way from silence
fn fade(x: f32, goal: f32, seconds: f32, dt: f32) -> f32 {
    x + (goal - x).clamp(-dt / seconds, dt / seconds)
}

/// The decoded recordings share their bytes. A handle can be played many times.
#[derive(Resource)]
struct Bank {
    clips: Vec<Vec<Handle<AudioSource>>>,
    tunes: Vec<[Handle<AudioSource>; 2]>,
    turn: usize,
}

impl FromWorld for Bank {
    fn from_world(world: &mut World) -> Self {
        let mut sources = world.resource_mut::<Assets<AudioSource>>();
        let mut add = |bytes: &[u8]| {
            sources.add(AudioSource {
                bytes: bytes.into(),
            })
        };
        Self {
            clips: Clip::ALL
                .iter()
                .map(|c| c.files().iter().map(|b| add(b)).collect())
                .collect(),
            tunes: Tune::ALL.map(|t| t.takes().map(&mut add)).into(),
            turn: 0,
        }
    }
}

impl Bank {
    /// Takes turns, so the same recording never sounds twice in a row
    fn next(&mut self, clip: Clip) -> Handle<AudioSource> {
        self.turn += 1;
        let takes = &self.clips[clip as usize];
        takes[self.turn % takes.len()].clone()
    }
}

/// 1, or less while somebody speaks
#[derive(Resource)]
struct Duck {
    music: f32,
    sounds: f32,
    /// Bevy only applies the global volume when a sound starts.
    master: f32,
}
impl Default for Duck {
    fn default() -> Self {
        Self {
            music: 1.,
            sounds: 1.,
            master: 1.,
        }
    }
}
impl Duck {
    fn set(&self, sink: &mut AudioSink, volume: f32) {
        sink.set_volume(Volume::Linear(volume * self.master));
    }
}

#[derive(Component)]
struct Effect(Cue);
/// Clicks of the menu can also be heard in the pause.
#[derive(Component)]
struct Click;
#[derive(Component)]
struct Air(Clip, f32);
/// Current fade of a tune
#[derive(Component)]
struct Fade(f32);

pub struct Sounds;
impl Plugin for Sounds {
    fn build(&self, app: &mut App) {
        app.add_plugins(Listening)
            .init_resource::<Duck>()
            .init_resource::<Bank>()
            .add_systems(Update, (duck, effects, clicks, airs, music).chain());
    }
}

/// Fixed-tick cue decisions. Playback and device access live in Sounds.
pub(crate) struct Listening;
impl Plugin for Listening {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ear>()
            .add_systems(FixedPostUpdate, hear.in_set(crate::movement::Post::Observe));
    }
}

#[cfg(test)]
pub(crate) fn take_dust_cues(world: &mut World) -> usize {
    world
        .resource_mut::<Ear>()
        .heard
        .drain(..)
        .filter(|cue| cue.clip == Clip::Dust)
        .count()
}

fn hear(
    game: Res<Journey>,
    menu: Res<Menu>,
    mut ear: ResMut<Ear>,
    lines: Query<&Line>,
    mut rewards: MessageReader<crate::portal::DustCollected>,
) {
    if menu.page == Page::Playing {
        ear.listen(&game, !lines.is_empty());
        for reward in rewards.read() {
            ear.play(Cue::new(Clip::Dust).tone(scale(reward.total as usize - 1)));
        }
    }
}

fn duck(
    mut duck: ResMut<Duck>,
    lines: Query<&Line>,
    time: Res<Time<Real>>,
    global: Res<GlobalVolume>,
) {
    duck.master = global.volume.to_linear();
    let dt = time.delta_secs();
    let (music, sounds, seconds) = if lines.is_empty() {
        (1., 1., 1.4)
    } else {
        (0.40, 0.60, 0.25)
    };
    duck.music = fade(duck.music, music, seconds, dt);
    duck.sounds = fade(duck.sounds, sounds, seconds, dt);
}

#[allow(clippy::too_many_arguments)]
fn effects(
    mut commands: Commands,
    menu: Res<Menu>,
    game: Res<Journey>,
    profiles: Res<Profiles>,
    duck: Res<Duck>,
    time: Res<Time<Real>>,
    mut bank: ResMut<Bank>,
    mut ear: ResMut<Ear>,
    mut playing: Query<(Entity, &mut Effect, Option<&mut AudioSink>)>,
) {
    let level = profiles.prefs().sounds.gain() * duck.sounds;
    let paused = menu.paused();
    let cut = ear.take_cut(&game);
    for (entity, mut effect, sink) in &mut playing {
        if cut || (!paused && menu.page != Page::Playing) || level == 0. {
            commands.entity(entity).despawn();
            continue;
        }
        // Letting go of the button ends the charge.
        if effect.0.clip == Clip::Charge && game.magic.press.is_none() && !paused {
            effect.0.gain = fade(effect.0.gain, 0., 0.15, time.delta_secs());
        }
        if let Some(mut sink) = sink {
            if paused {
                sink.pause();
            } else {
                sink.play();
                duck.set(&mut sink, level * effect.0.gain);
            }
        }
    }
    for cue in std::mem::take(&mut ear.heard) {
        #[cfg(feature = "playtest")]
        println!(
            "Sound {}: {:?} {:.2} {:.2}",
            game.tick, cue.clip, cue.gain, cue.speed
        );
        if level * cue.gain < 0.02 {
            continue;
        }
        commands.spawn((
            Effect(cue),
            AudioPlayer::new(bank.next(cue.clip)),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(level * cue.gain))
                .with_speed(cue.speed),
        ));
    }
}

#[derive(Clone, Copy, PartialEq)]
enum MenuValue {
    Profile(usize),
    Settings(crate::settings::Aids, crate::settings::Preferences),
    None,
}

#[derive(Clone, Copy)]
struct MenuState {
    page: Page,
    cursor: usize,
    value: MenuValue,
}

impl MenuState {
    fn read(menu: &Menu, profiles: &Profiles) -> Self {
        let value = match menu.page {
            Page::Title => MenuValue::Profile(profiles.active),
            Page::Options => MenuValue::Settings(profiles.aids(), profiles.prefs()),
            _ => MenuValue::None,
        };
        Self {
            page: menu.page,
            cursor: menu.cursor,
            value,
        }
    }

    /// The displayed strings and their translation never participate in feedback.
    fn change(self, was: Self) -> Option<Clip> {
        let depth = |page: Page| match page {
            Page::Playing => 0,
            Page::Title | Page::Pause => 1,
            Page::Options => 2,
        };
        if self.page != was.page {
            return Some(
                if depth(self.page) > depth(was.page) || was.page == Page::Title {
                    Clip::MenuOk
                } else {
                    Clip::MenuBack
                },
            );
        }
        if self.page == Page::Playing {
            return None;
        }
        if self.value != was.value {
            return Some(Clip::MenuOk);
        }
        (self.cursor != was.cursor).then_some(Clip::MenuMove)
    }
}

fn clicks(
    mut commands: Commands,
    menu: Res<Menu>,
    profiles: Res<Profiles>,
    time: Res<Time<Real>>,
    mut bank: ResMut<Bank>,
    mut last: Local<Option<MenuState>>,
    mut quiet: Local<f32>,
) {
    *quiet -= time.delta_secs();
    let now = MenuState::read(&menu, &profiles);
    let Some(clip) = last.replace(now).and_then(|was| now.change(was)) else {
        return;
    };
    if clip == Clip::MenuMove && *quiet > 0. {
        return;
    }
    *quiet = 0.07;
    let level = profiles.prefs().sounds.gain();
    if level > 0. {
        commands.spawn((
            Click,
            AudioPlayer::new(bank.next(clip)),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(level)),
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn airs(
    mut commands: Commands,
    menu: Res<Menu>,
    game: Res<Journey>,
    profiles: Res<Profiles>,
    duck: Res<Duck>,
    time: Res<Time<Real>>,
    mut bank: ResMut<Bank>,
    mut playing: Query<(Entity, &mut Air, Option<&mut AudioSink>)>,
) {
    let level = profiles.prefs().sounds.gain();
    let goal = |clip: Clip| match menu.page {
        Page::Playing if level > 0. => air(clip, &game),
        _ => 0.,
    };
    let mut present = [false; AIRS.len()];
    for (entity, mut air, sink) in &mut playing {
        if let Some(i) = AIRS.iter().position(|c| *c == air.0) {
            present[i] = true;
        }
        let goal = goal(air.0);
        let seconds = match air.0 {
            Clip::GlideAir | Clip::TapAir | Clip::ShowerAir => 0.35,
            _ => 1.,
        };
        air.1 = fade(air.1, goal, seconds, time.delta_secs());
        if goal == 0. && air.1 == 0. {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            duck.set(&mut sink, air.1 * level * duck.sounds);
        }
    }
    for (clip, _) in AIRS.into_iter().zip(present).filter(|(_, p)| !p) {
        if goal(clip) > 0.01 {
            commands.spawn((
                Air(clip, 0.),
                AudioPlayer::new(bank.next(clip)),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
            ));
        }
    }
}

/// Which tune is due, how long the pause after a piece still lasts and whose turn it is
#[derive(Default)]
struct Band {
    now: Option<Tune>,
    next: Option<Tune>,
    since: f32,
    rest: [f32; Tune::ALL.len()],
    take: [usize; Tune::ALL.len()],
    started: [bool; Tune::ALL.len()],
}

impl Band {
    /// A step over the threshold and back again does not change the music.
    fn follow(&mut self, wish: Option<Tune>, dt: f32) {
        if wish == self.now {
            self.since = 0.;
        } else {
            if wish != self.next {
                self.since = 0.;
            }
            self.since += dt;
            let settle = match (self.now, wish) {
                (Some(Tune::Room | Tune::Home | Tune::Garden), Some(w)) if w != Tune::Title => 1.5,
                _ => 0.,
            };
            if self.since >= settle {
                self.now = wish;
                self.since = 0.;
            }
        }
        self.next = wish;
    }
}

#[allow(clippy::too_many_arguments)]
fn music(
    mut commands: Commands,
    menu: Res<Menu>,
    game: Res<Journey>,
    profiles: Res<Profiles>,
    duck: Res<Duck>,
    time: Res<Time<Real>>,
    bank: Res<Bank>,
    mut band: Local<Band>,
    mut playing: Query<(Entity, &Tune, &mut Fade, Option<&mut AudioSink>)>,
) {
    let dt = time.delta_secs().min(0.1);
    let level = profiles.prefs().music.gain();
    // In the pause it can only be heard while its loudness is being chosen.
    let trying = menu.page == Page::Options && menu.editor.is_none() && menu.cursor == OPTION_MUSIC;
    let on = level > 0. && (!menu.paused() || trying);
    if !menu.paused() {
        band.follow(tune(&menu, &game), dt);
    }
    if band.now.is_none() {
        // The theme starts afresh after the silence of the scene.
        band.started = default();
        band.rest = default();
    }
    let mut alone = true;
    let mut present = [false; Tune::ALL.len()];
    for (entity, tune, mut gain, sink) in &mut playing {
        let mine = band.now == Some(*tune);
        present[*tune as usize] = true;
        let goal = if mine && on { 1. } else { 0. };
        let seconds = if menu.paused() { 0.25 } else { 1.6 };
        gain.0 = fade(gain.0, goal, seconds, dt);
        alone &= mine || gain.0 < 0.1;
        if band.now.is_none() && gain.0 == 0. {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            duck.set(&mut sink, MUSIC * level * duck.music * gain.0);
            // A tune of another place waits where it was left.
            if goal == 0. && gain.0 == 0. {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
    let Some(tune) = band.now.filter(|_| on && alone) else {
        return;
    };
    let i = tune as usize;
    if present[i] {
        return;
    }
    if band.started[i] {
        // The piece is over. Let the place speak for a while.
        band.started[i] = false;
        band.rest[i] = 20. + 20. * noise(band.take[i] as u32 + i as u32 * 31);
    }
    band.rest[i] -= dt;
    if band.rest[i] <= 0. || trying {
        band.started[i] = true;
        let take = band.take[i] % 2;
        band.take[i] += 1;
        #[cfg(feature = "playtest")]
        println!("Music {}: {tune:?} {}", game.tick, take + 1);
        commands.spawn((
            tune,
            Fade(0.),
            AudioPlayer::new(bank.tunes[i][take].clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::Decodable;

    fn names(ear: &mut Ear) -> Vec<Clip> {
        std::mem::take(&mut ear.heard)
            .iter()
            .map(|c| c.clip)
            .collect()
    }

    /// One tick later
    fn pass(ear: &mut Ear, game: &mut Journey) -> Vec<Clip> {
        game.tick += 1;
        ear.listen(game, true);
        names(ear)
    }

    fn attentive(game: &Journey) -> Ear {
        let mut ear = Ear::default();
        ear.listen(game, true);
        assert!(names(&mut ear).is_empty());
        ear
    }

    #[test]
    fn all_sounds_and_tunes_are_decodable_and_never_overdriven() {
        let check = |what: String, bytes: &'static [u8], seconds: std::ops::Range<f32>| {
            let source = AudioSource {
                bytes: bytes.into(),
            };
            let samples: Vec<f32> = source.decoder().collect();
            let peak = samples.iter().fold(0_f32, |p, x| p.max(x.abs()));
            let length = samples.len() as f32 / 96_000.;
            assert!(seconds.contains(&length), "{what}: {length} s");
            assert!((0.01..0.98).contains(&peak), "{what}: {peak}");
        };
        for clip in Clip::ALL {
            for (i, bytes) in clip.files().iter().enumerate() {
                let range = if AIRS.contains(clip) {
                    7. ..40.
                } else {
                    0.1..7.
                };
                check(format!("{clip:?} {i}"), bytes, range);
            }
        }
        for tune in Tune::ALL {
            for (i, bytes) in tune.takes().into_iter().enumerate() {
                check(format!("{tune:?} {i}"), bytes, 25. ..90.);
            }
        }
    }

    #[test]
    fn only_semantic_menu_changes_click() {
        let mut menu = Menu::default();
        let mut p = Profiles::default();
        let title = MenuState::read(&menu, &p);
        // A different "continue" label alone must stay silent.
        let labels = menu.entries(&p);
        p.progress[0] = crate::settings::Progress::Stone;
        assert_ne!(menu.entries(&p), labels);
        assert_eq!(MenuState::read(&menu, &p).change(title), None);
        p.active = 1;
        let switched = MenuState::read(&menu, &p);
        assert_eq!(switched.change(title), Some(Clip::MenuOk));
        menu.open(Page::Options);
        let options = MenuState::read(&menu, &p);
        assert_eq!(options.change(switched), Some(Clip::MenuOk));
        menu.cursor = 1;
        let moved = MenuState::read(&menu, &p);
        assert_eq!(moved.change(options), Some(Clip::MenuMove));
        p.slots[1].early = false;
        let adjusted = MenuState::read(&menu, &p);
        assert_eq!(adjusted.change(moved), Some(Clip::MenuOk));
        p.preferences[1].invert_y = true;
        assert_eq!(
            MenuState::read(&menu, &p).change(adjusted),
            Some(Clip::MenuOk)
        );
        assert_eq!(title.change(adjusted), Some(Clip::MenuBack));
    }

    #[test]
    fn a_new_or_loaded_game_starts_without_a_burst() {
        let mut game = Journey::default();
        let mut ear = attentive(&game);
        assert!(pass(&mut ear, &mut game).is_empty());
        // Everything that was already found stays quiet.
        game = Journey::checkpoint(true);
        game.lumies.saved = 7;
        game.magic.hearts = 0x7f;
        game.passage.dust = 0xff;
        game.passage.bloomed = true;
        for _ in 0..600 {
            assert_eq!(pass(&mut ear, &mut game), []);
        }
        game = Journey::default();
        assert!(pass(&mut ear, &mut game).is_empty());
    }

    #[test]
    fn foam_and_chain_are_heard_once() {
        let mut game = Journey {
            tick: 1000,
            ..default()
        };
        game.player.grounded = true;
        game.player.feet = vec3(3.1, 0.01, 6.1);
        let mut ear = attentive(&game);
        game.hop_in();
        let mut heard = vec![];
        for _ in 0..300 {
            game.bathe(Vec2::ZERO, false);
            heard.extend(pass(&mut ear, &mut game));
        }
        let count = |heard: &[Clip], clip| heard.iter().filter(|c| **c == clip).count();
        assert_eq!(heard[0], Clip::Jump);
        for clip in [Clip::Foam, Clip::Bubbles] {
            assert_eq!(count(&heard, clip), 1, "{clip:?} in {heard:?}");
        }
        assert!(count(&heard, Clip::Pop) > 0 && count(&heard, Clip::Land) == 0);
        game.hop_out(Vec2::ZERO);
        assert!(pass(&mut ear, &mut game).contains(&Clip::Foam));
        // The chain in the guest toilet
        let mut game = Journey {
            tick: 1000,
            ..default()
        };
        game.player.feet = vec3(-10.35, 0.01, 17.);
        let mut ear = attentive(&game);
        game.flush(0);
        let heard: Vec<_> = (0..500).flat_map(|_| pass(&mut ear, &mut game)).collect();
        assert_eq!(count(&heard, Clip::Flush), 1, "{heard:?}");
    }

    #[test]
    fn washing_hands_and_the_shower_sound_from_start_to_end() {
        let count = |heard: &[Clip], clip| heard.iter().filter(|c| **c == clip).count();
        let mut game = Journey {
            tick: 1000,
            ..default()
        };
        game.player.grounded = true;
        game.player.feet = vec3(4.8, 0.01, 6.75);
        let mut ear = attentive(&game);
        game.settle(crate::wash::Stay::Basin(1));
        let (mut heard, mut loud) = (vec![], 0);
        for _ in 0..450 {
            game.linger(Vec2::ZERO, false, false);
            loud += u32::from(air(Clip::TapAir, &game) == 1.);
            heard.extend(pass(&mut ear, &mut game));
        }
        assert_eq!(count(&heard, Clip::Faucet), 2, "{heard:?}");
        assert_eq!(count(&heard, Clip::Clean), 1, "{heard:?}");
        assert!(count(&heard, Clip::Foam) > 2 && loud > 200);
        assert_eq!(air(Clip::TapAir, &game), 0.);
        game.player.feet = crate::wash::TRAY.extend(0.01).xzy();
        game.turn_shower();
        assert!(pass(&mut ear, &mut game).contains(&Clip::Faucet));
        (0..60).for_each(|_| _ = pass(&mut ear, &mut game));
        assert!(air(Clip::ShowerAir, &game) > 0.9);
        game.turn_shower();
        assert!(pass(&mut ear, &mut game).contains(&Clip::Faucet));
        game.tick += 60;
        assert_eq!(air(Clip::ShowerAir, &game), 0.);
    }

    #[test]
    fn skipping_silences_effects_even_before_the_next_fixed_tick() {
        let mut game = Journey::checkpoint(false);
        game.start_scene();
        let mut ear = attentive(&game);
        ear.take_cut(&game);
        ear.play(Cue::new(Clip::Bloom));
        ear.later(&game, 120, Cue::new(Clip::Bloom));
        assert!(!ear.take_cut(&game));
        let mut profiles = Profiles::default();
        profiles.progress[0] = crate::settings::Progress::Awake;
        assert!(game.skip_story(&profiles));
        assert!(ear.take_cut(&game));
        assert!(ear.heard.is_empty() && ear.waiting.is_empty());
        assert!(!ear.take_cut(&game));
    }

    #[test]
    fn a_paused_clock_neither_repeats_nor_loses_a_sound() {
        let mut game = Journey::default();
        let mut ear = attentive(&game);
        game.bricks.take(2);
        assert_eq!(pass(&mut ear, &mut game), [Clip::BlockUp]);
        for _ in 0..50 {
            ear.listen(&game, true);
        }
        assert!(names(&mut ear).is_empty());
    }

    #[test]
    fn every_floor_has_its_own_steps() {
        let mut game = Journey::default();
        for (feet, clip) in [
            (vec3(-3.85, 1.86, -2.8), Clip::StepSoft),
            (vec3(1., 0.01, 1.2), Clip::StepRug),
            (vec3(5.6, 0.01, 1.2), Clip::StepWood),
            (vec3(-11., 0.01, 0.4), Clip::StepRug),
            (vec3(-14.5, 0.01, 0.4), Clip::StepWood),
            (vec3(-9.5, 0.01, 9.), Clip::StepTile),
            (vec3(-3., 0.01, 6.), Clip::StepWood),
            (garden::at(3., 0.01, 3.5), Clip::StepGrass),
            (garden::at(0., 0.01, 2.88), Clip::StepStone),
            (garden::at(6.95, 0.01, 6.4), Clip::StepWood),
            (garden::CAPS[1], Clip::StepSoft),
        ] {
            game.player.feet = feet;
            assert_eq!(ground(&game), clip, "{feet}");
        }
        game.player.feet = garden::at(3., 0.01, 3.5);
        game.player.speed = 5.;
        let mut ear = attentive(&game);
        let mut steps = 0;
        for _ in 0..200 {
            game.player.step += game.player.speed * 0.01 * 3.2;
            steps += pass(&mut ear, &mut game).len();
        }
        assert_eq!(steps, (game.player.step / std::f32::consts::PI) as usize);
        // In the air her feet touch nothing.
        game.player.grounded = false;
        for _ in 0..100 {
            game.player.step += 0.16;
            assert!(pass(&mut ear, &mut game).is_empty());
        }
    }

    #[test]
    fn a_tower_sounds_higher_with_every_storey() {
        let mut game = Journey::default();
        let mut ear = attentive(&game);
        let mut last = 0.;
        // The first cube goes to the floor, three more on top of it.
        for storey in 0..4 {
            game.player.feet = vec3(1.4, 0.01, 1.);
            game.bricks.fetch();
            assert_eq!(pass(&mut ear, &mut game), [Clip::BlockUp]);
            game.build(false);
            assert_eq!(game.bricks.on_top(), storey > 0);
            assert!(game.bricks.set(default(), game.tick));
            let cue = (0..30)
                .find_map(|_| {
                    game.tick += 1;
                    ear.listen(&game, true);
                    ear.heard.pop()
                })
                .unwrap();
            if storey == 0 {
                assert_eq!(cue.clip, Clip::BlockDown);
            } else {
                assert_eq!(cue.clip, Clip::Stack);
                assert!(cue.speed > last);
                last = cue.speed;
            }
        }
    }

    #[test]
    fn doors_and_ladder_are_heard_where_they_are() {
        let mut game = Journey::default();
        game.player.feet = vec3(-14.6, 0.01, -3.);
        let mut ear = attentive(&game);
        game.home.toggle(Door::Glass);
        game.tick += 1;
        ear.listen(&game, true);
        let close = ear.heard.pop().unwrap();
        assert_eq!(close.clip, Clip::GlassDoor);
        game.home.toggle(Door::Entry);
        game.tick += 1;
        ear.listen(&game, true);
        let far = ear.heard.pop().unwrap();
        assert_eq!(far.clip, Clip::DoorOpen);
        assert!(far.gain < 0.3 * close.gain);
    }

    #[test]
    fn the_hill_is_heard_breathing_in_and_out() {
        let mut game = Journey::checkpoint(true);
        game.passage.bear = true;
        game.stage_glade(glade::CENTER + vec3(0., 0.01, 4.));
        let mut ear = attentive(&game);
        let mut heard = vec![];
        let mut was = game.breath(0.);
        for _ in 0..1700 {
            for clip in pass(&mut ear, &mut game) {
                heard.push(clip);
                // It is heard when it can be seen.
                let grows = game.breath(20.) > was;
                assert_eq!(clip == Clip::BreathIn, grows, "{clip:?}");
            }
            was = game.breath(0.);
        }
        let turns = [Clip::BreathIn, Clip::BreathOut];
        assert!(heard.len() >= 5 && heard.windows(2).all(|w| w[0] != w[1]));
        assert!(heard.iter().all(|c| turns.contains(c)), "{heard:?}");
        // A wave lets him sigh, once.
        game.wave(true);
        let heard: Vec<_> = (0..330).flat_map(|_| pass(&mut ear, &mut game)).collect();
        assert_eq!(heard.iter().filter(|c| **c == Clip::Sigh).count(), 1);
        assert!(air(Clip::WoodAir, &game) == 1. && air(Clip::GardenAir, &game) == 0.);
    }

    #[test]
    fn blossoms_sound_higher_on_the_way_up() {
        let mut last = 0.;
        for step in [0, 2, 4, 6, 8] {
            let mut game = Journey::checkpoint(true);
            game.passage.route = crate::location::Route::Island;
            game.passage.bloomed = true;
            game.passage.luna = true;
            game.player.feet = crate::climb::perch(step).at + Vec3::Y * 0.01;
            game.arrive(step);
            let mut ear = attentive(&game);
            game.leap(Vec3::Y * 5.);
            game.player.grounded = false;
            game.tick += 1;
            ear.listen(&game, true);
            let cue = ear.heard.pop().unwrap();
            assert_eq!(cue.clip, Clip::Petal);
            assert!(cue.speed > last, "{step}: {}", cue.speed);
            last = cue.speed;
        }
    }

    #[test]
    fn nothing_disturbs_the_silence_before_the_sneeze() {
        let mut game = Journey::checkpoint(false);
        let mut ear = attentive(&game);
        game.tick += 200;
        game.start_scene();
        ear.listen(&game, true);
        let mut menu = Menu::default();
        menu.open(Page::Playing);
        let mut heard = vec![];
        while let Some(t) = game.scene() {
            if t >= crate::heart::LENGTH {
                break;
            }
            let now = pass(&mut ear, &mut game);
            if !now.is_empty() {
                heard.push(t + 1);
            }
            if (1500..2300).contains(&t) {
                assert_eq!(tune(&menu, &game), None);
                assert!(AIRS.iter().all(|a| air(*a, &game) == 0.));
            }
        }
        assert!(heard.iter().all(|t| !(1400..2400).contains(t)), "{heard:?}");
        assert_eq!(tune(&menu, &game), Some(Tune::Title));
        game.wake();
        assert_eq!(tune(&menu, &game), Some(Tune::Title));
        game.tick += AFTERGLOW + 1;
        assert_eq!(tune(&menu, &game), Some(Tune::Garden));
    }

    #[test]
    fn portal_and_clearing_mix_follow_the_camera_cut() {
        let mut game = Journey::checkpoint(true);
        let start = game.tick;
        game.passage.route = crate::location::Route::Portal(start);
        for (elapsed, garden, island) in [
            (crate::portal::FLY - 1, 1., 0.),
            (crate::portal::FLY, 0., 0.6),
            (crate::portal::DESCEND, 0., 1.),
        ] {
            game.tick = start + elapsed;
            assert_eq!(air(Clip::GardenAir, &game), garden);
            assert_eq!(air(Clip::IslandAir, &game), island);
        }
        game.stage_glade(crate::glade::CENTER);
        assert_eq!(air(Clip::IslandAir, &game), 0.);
        assert_eq!(air(Clip::WoodAir, &game), 1.);
        game.return_to_garden();
        assert_eq!(air(Clip::WoodAir, &game), 0.);
        assert_eq!(air(Clip::GardenAir, &game), 1.);
    }

    #[test]
    fn every_place_has_its_tune_but_a_threshold_does_not_flicker() {
        let mut menu = Menu::default();
        let mut game = Journey::default();
        assert_eq!(tune(&menu, &game), Some(Tune::Title));
        menu.open(Page::Playing);
        assert_eq!(tune(&menu, &game), Some(Tune::Room));
        game.player.feet = vec3(-11., 0.01, 0.4);
        assert_eq!(tune(&menu, &game), Some(Tune::Home));
        game.player.feet = garden::GATE;
        assert_eq!(tune(&menu, &game), Some(Tune::Garden));
        game.passage.route = crate::location::Route::Island;
        assert_eq!(tune(&menu, &game), Some(Tune::Island));

        let mut band = Band::default();
        band.follow(Some(Tune::Home), 0.01);
        assert_eq!(band.now, Some(Tune::Home));
        for _ in 0..20 {
            for wish in [Tune::Garden, Tune::Home] {
                for _ in 0..80 {
                    band.follow(Some(wish), 0.01);
                    assert_eq!(band.now, Some(Tune::Home));
                }
            }
        }
        for _ in 0..160 {
            band.follow(Some(Tune::Garden), 0.01);
        }
        assert_eq!(band.now, Some(Tune::Garden));
        // The scene and the title change at once.
        band.follow(None, 0.01);
        assert_eq!(band.now, None);
    }

    #[test]
    fn ina_only_sniffs_when_awake_and_never_into_a_sentence() {
        let sniffs = |awake: bool, speaking: bool| {
            let mut game = Journey::checkpoint(awake);
            let mut ear = attentive(&game);
            let mut count = 0;
            for _ in 0..12_000 {
                game.tick += 1;
                ear.listen(&game, speaking);
                count += names(&mut ear)
                    .iter()
                    .filter(|c| **c == Clip::InaSniff)
                    .count();
            }
            count
        };
        assert!((3..=6).contains(&sniffs(true, false)));
        assert_eq!(sniffs(true, true), 0);
        assert_eq!(sniffs(false, false), 0);
    }
}
