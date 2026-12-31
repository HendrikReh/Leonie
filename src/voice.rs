use crate::{
    Journey, Menu, Profiles,
    controls::Page,
    glide::noise,
    luna::Who,
    movement::{Goal, Interaction, MAX_BOUNCE},
    play::Toy,
};
use bevy::{audio::Volume, prelude::*};

// tools/make_voices.py reads these same lines. A missing recording fails the build.
macro_rules! lines {
    ($($id:ident, $speaker:ident, $text:literal;)+) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Component)]
        pub enum Line { $($id,)+ }
        impl Line {
            #[cfg(test)]
            const ALL: &[Self] = &[$(Self::$id,)+];
            pub fn text(self) -> &'static str {
                match self { $(Self::$id => $text,)+ }
            }
            pub fn speaker(self) -> &'static str {
                match self { $(Self::$id => stringify!($speaker),)+ }
            }
            fn personal_file(self) -> Option<&'static str> {
                match self { $(Self::$id => (stringify!($speaker) == "Leonie").then_some(concat!(stringify!($id), ".wav")),)+ }
            }
            fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$id => include_bytes!(concat!("../assets/voices/", stringify!($id), ".ogg")),)+
                }
            }
            pub(crate) fn ticks(self)->Option<u64> {
                match self { $(Self::$id => {
                    static LENGTH: std::sync::OnceLock<Option<u64>>=std::sync::OnceLock::new();
                    *LENGTH.get_or_init(||vorbis_ticks(self.bytes()))
                },)+ }
            }
            fn clip(self)->AudioSource {
                AudioSource { bytes:self.bytes().into() }
            }
        }
    };
}

lines! {
    Birdhouse, Guide, "Wer schläft denn da am Vogelhäuschen?";
    BubbleWave, Guide, "Schick der Blase eine Herzwelle!";
    PondGlide, Guide, "Schwebe über den Teich!";
    Trio, Guide, "Alle drei Lumies sind frei!";
    Fips, Ina, "Huch, Fips sitzt auf meinem Kopf!";
    Blubbi, Ina, "Blubbi! Du kannst ja fliegen!";
    Button, Ina, "Komm raus, Knöpfchen!";
    Apple, Ina, "Schau mal, der Apfelbaum funkelt!";
    FollowFips, Guide, "Folge Fips zum Apfelbaum!";
    Tunnel, Guide, "Flieg durch den Sternenstaub!";
    Chapter, Guide, "Kapitel eins. Der Herzbaum.";
    BackGarden, Guide, "Zurück in den Garten";
    Invite, Ina, "Komm, Leonie! Wir gehen zusammen durch das Tor!";
    Island, Ina, "Da ist ja eine Insel!";
    Bud, Ina, "Der Herzbaum blüht!";
    EnterArch, Guide, "Geh durch das funkelnde Tor!";
    WakeTree, Guide, "Schick dem Herzbaum eine Herzwelle!";
    AtTree, Guide, "Erkunde die Insel mit Ina!";
    Find, Guide, "Wo ist Ina?";
    CuddleIna, Guide, "Kuschle mit Ina!";
    Cuddle, Guide, "Kuschelzeit!";
    Love, Leonie, "Ich habe dich lieb!";
    Missed, Leonie, "Du hast mir gefehlt!";
    Soft, Leonie, "Du bist so schön weich!";
    Tight, Leonie, "Ich halte dich ganz fest!";
    Tickle, Leonie, "Hihi, du kitzelst!";
    Pair, Leonie, "Wir zwei gehören zusammen!";
    Best, Leonie, "Kuscheln mit dir ist am schönsten!";
    Nose, Leonie, "Hihi, deine Nase ist ganz kalt!";
    Attack, Leonie, "Achtung, Kuschelangriff!";
    Follow, Guide, "Folge dem Schmetterling!";
    Bed, Guide, "Geh zur Leiter oder zur Rutsche.";
    Tent, Guide, "Schau im rosa Zelt nach!";
    Choose, Guide, "Kuscheltier wechseln";
    PickUp, Guide, "Hochheben";
    Cat, Guide, "Schieb die Holzkatze an!";
    Door, Guide, "Zur Tür mit dem Herz!";
    BedIna, Guide, "Ina sitzt auf dem Bett.";
    FloorIna, Guide, "Ina sitzt auf dem Boden.";
    Higher, Leonie, "Noch höher!";
    Bounce, Guide, "Weiterhüpfen!";
    Slide, Guide, "Rutschen";
    Whee, Leonie, "Hui!";
    Up, Guide, "Hochklettern";
    Down, Guide, "Runterklettern";
    Climb, Guide, "Hoch oder runter klettern";
    Garden, Guide, "In den Garten";
    Den, Guide, "Ab in die Kuschelhöhle!";
    Home, Guide, "Zurück ins Kinderzimmer";
    Tree, Guide, "Zum Apfelbaum!";
    Caps, Guide, "Spring auf die drei Zauberpilze!";
    Gem, Guide, "Da ist der Herzstein!";
    TakeBlock, Guide, "Bauklotz nehmen";
    Stack, Guide, "Oben draufstellen";
    Build, Guide, "Zum Stapeln zu einem anderen Klotz gehen";
    Touch, Guide, "Berühre den Herzstein!";
    Explore, Guide, "Entdeckt zusammen den Garten!";
    Magic, Guide, "Herzenszauber!";
    Fly, Guide, "Zweimal springen und zum Schweben gedrückt halten";
    PlayRoom, Guide, "Im Zimmer spielen";
    Glow, Guide, "Der Herzstein leuchtet.";
    Within, Guide, "Die Magie war schon immer in dir, Leonie.";
    Stir, Guide, "Schau mal, Ina bewegt sich!";
    Listen, Leonie, "Ina? Kannst du mich hören?";
    Talk, Leonie, "Du kannst ja sprechen!";
    Sneeze, Ina, "Hatschi!";
    Name, Ina, "Leonie?";
    Really, Ina, "Du bist es wirklich!";
    Wish, Ina, "Weißt du, was ich schon immer machen wollte?";
    Hold, Ina, "Dich auch mal drücken!";
    Bloom, Guide, "Schick den Blumen eine Herzwelle!";
    Leap, Guide, "Spring auf dem Pilz zweimal!";
    Float, Guide, "Halte den Sprung zum Schweben!";
    Dive, Guide, "Spring hoch und saus nach unten!";
    Slam, Guide, "Stampf auf den Boden!";
    Peek, Guide, "Lass Ina durch die kleine Tür schlüpfen!";
    Hats, Guide, "Verzaubere die Häschen!";
    Tea, Guide, "Halte Ina beim Picknick fest im Arm!";
    Together, Guide, "Halt die Kuscheltaste gedrückt!";
    Charge, Guide, "Halte den Zauber für eine große Welle!";
    Whoosh, Ina, "Huch! Ich kann ja fliegen!";
    Cloud, Ina, "Bis zu den Wolken!";
    Pop, Ina, "Oh, eine Seifenblase!";
    Found, Ina, "Schau mal, was ich gefunden habe!";
    Carrot, Ina, "So eine riesige Möhre!";
    Fancy, Ina, "Hihi! Die haben ja Hüte auf!";
    Cheers, Ina, "Auf uns zwei!";
    Seven, Ina, "Alle Herzen leuchten!";
    Song, Ina, "Hör mal, die Blumen singen!";
    PetalCall, Guide, "La!";
    PetalReply, Guide, "Lu!";
    PetalHigh, Guide, "Li!";
    LoveToo, Ina, "Ich hab dich auch lieb!";
    Missing, Ina, "Da fehlt ja eine Blüte!";
    FipsHouse, Ina, "Fips, schau mal! Ein Haus für dich!";
    SleepyBud, Ina, "Sie schläft wieder ein. Komm, wir umarmen uns!";
    HillBreathes, Ina, "Leonie, der Hügel atmet!";
    OwlBlinked, Ina, "Leonie, die Eule hat geblinzelt! Weck sie auf!";
    OwlLives, Ina, "Deine Eule lebt! Und sie kann fliegen!";
    WakeOwl, Guide, "Schick der Eule eine Herzwelle!";
    TalkToo, Leonie, "Du kannst ja auch sprechen!";
    Hush, Leonie, "Psst! Er schläft.";
    Yarn, Luna, "Ach, diese Wolle!";
    Professor, Luna, "Natürlich. Ich bin Professor Luna.";
    NotMe, Luna, "Das war ich nicht.";
    SixBoughs, Luna, "Sechs Äste schlafen noch. Klettert hinauf!";
    Somebody, Luna, "Die Blüte? Ich glaube, jemand braucht sie.";
    GoldenWay, Luna, "Die goldene Blüte zeigt euch den Weg.";
    TwiceFloat, Luna, "Zweimal springen, dann schweben!";
    ClimbUp, Guide, "Klettert die Blüten hinauf!";
    GlimmerBud, Guide, "Ganz oben! Da glimmt eine Knospe!";
    WoodGate, Guide, "Das Tor zum Flüsterwald!";
    IntoWood, Guide, "Hinein in den Flüsterwald!";
    WarmWind, Guide, "Der warme Wind trägt euch zum Tor!";
    Clearing, Guide, "Die Lichtung im Flüsterwald.";
    WhatHill, Guide, "Was ist das für ein Hügel?";
    WakeFlowers, Guide, "Weckt die Riesenblumen!";
    AllAwake, Guide, "Alle Riesenblumen sind wach!";
    WayBack, Guide, "Hier geht es zurück zum Herzbaum.";
    HideInvite, Ina, "Zähl bis fünf! Ich verstecke mich!";
    CountInvite, Ina, "Versteck dich, Leonie! Ich zähle bis fünf!";
    One, Leonie, "Eins!";
    Two, Leonie, "Zwei!";
    Three, Leonie, "Drei!";
    Four, Leonie, "Vier!";
    Five, Leonie, "Fünf!";
    Coming, Leonie, "Ich komme!";
    InaOne, Ina, "Eins …";
    InaTwo, Ina, "Zwei …";
    InaThree, Ina, "Drei …";
    InaFour, Ina, "Vier …";
    InaFive, Ina, "Fünf …";
    InaComing, Ina, "Ich komme, Leonie!";
    SeekIna, Guide, "Wo hat sich Ina versteckt?";
    HidePlace, Guide, "Versteck dich an einem leuchtenden Platz!";
    Giggle, Ina, "Hihihi!";
    FoundIna, Leonie, "Da bist du ja, Ina!";
    FoundInaToo, Leonie, "Hihi, ich hab dich gefunden!";
    InaFound, Ina, "Hihi, du hast mich gefunden!";
    InaFoundToo, Ina, "Das war ein gutes Versteck, oder?";
    NotHere, Ina, "Hier ist Leonie nicht.";
    WhereIs, Ina, "Nanu, wo ist Leonie nur?";
    HereYouAre, Ina, "Da bist du ja, Leonie!";
    HereYouAreToo, Ina, "Hab dich gefunden, Leonie!";
    CatchIna, Guide, "Fang Ina!";
    CatchMe, Ina, "Fang mich doch, Leonie!";
    CatchMeToo, Ina, "Hihi, hier bin ich!";
    Tired, Ina, "Puh, ich kann nicht mehr!";
    GotIna, Leonie, "Hab dich!";
    InaCaught, Ina, "Huch, du hast mich!";
    RunAway, Guide, "Lauf schnell weg vor Ina!";
    InaRuns, Ina, "Lauf, Leonie! Ich fange dich!";
    Nearly, Ina, "Gleich hab ich dich!";
    Safe, Ina, "Da oben kriege ich dich nicht!";
    GotLeonie, Ina, "Hab dich, Leonie!";
    TooFast, Ina, "Puh, bist du schnell!";
    Again, Ina, "Noch eine Runde?";
    AgainToo, Ina, "Spielen wir das noch mal?";
    HideToday, Ina, "Heute verstecke ich mich im ganzen Haus und im Garten!";
    RiddleBedroom, Ina, "Hier wohnen alle Kuscheltiere!";
    RiddleHall, Ina, "Hier fliegen Schmetterlinge an der Wand!";
    RiddleLounge, Ina, "Hier steht ein großes rotes Sofa!";
    RiddleKitchen, Ina, "Hier riecht es nach Pfannkuchen!";
    RiddleParents, Ina, "Hier steht das größte Bett im ganzen Haus!";
    RiddleBath, Ina, "Hier ist alles voller Schaum!";
    RiddleGuest, Ina, "Hier ist das allerkleinste Zimmer!";
    RiddlePantry, Ina, "Hier stapeln sich bunte Kisten!";
    RiddleEntry, Ina, "Hier hängen unsere Jacken!";
    RiddleGarden, Ina, "Hier wachsen Pilze mit Punkten!";
    RiddlePlayground, Ina, "Hier kann man schaukeln!";
}

/// Everything Leonie may say while she cuddles
const CUDDLES: [Line; 9] = [
    Line::Love,
    Line::Missed,
    Line::Soft,
    Line::Tight,
    Line::Tickle,
    Line::Pair,
    Line::Best,
    Line::Nose,
    Line::Attack,
];

/// Each sentence has its turn before one of them comes again.
#[derive(Default)]
pub struct Cuddles {
    said: u16,
    line: Option<Line>,
}
impl Cuddles {
    /// `first` opens the round as long as it has not been said yet.
    pub fn next(&mut self, first: Option<Line>, tick: u64) {
        let free = |said: u16| (0..CUDDLES.len()).filter(move |i| said & 1 << i == 0);
        if free(self.said).next().is_none() {
            // A new round, but never the same sentence twice in a row
            self.said = self
                .line
                .and_then(|l| CUDDLES.iter().position(|&c| c == l))
                .map_or(0, |i| 1 << i);
        }
        let pick = noise(tick as u32) * free(self.said).count() as f32;
        let i = free(self.said)
            .find(|&i| Some(CUDDLES[i]) == first)
            .or_else(|| free(self.said).nth(pick as usize))
            .or_else(|| free(self.said).next_back())
            .unwrap_or_default();
        self.said |= 1 << i;
        self.line = Some(CUDDLES[i]);
    }
}

impl Line {
    /// Ticks a sentence takes that somebody says to somebody else
    pub fn lasts(self) -> u64 {
        match self {
            Self::Missing | Self::TalkToo | Self::NotMe => 155,
            Self::Yarn => 175,
            Self::FipsHouse => 275,
            Self::SleepyBud => 300,
            Self::HillBreathes => 205,
            Self::OwlBlinked => 410,
            Self::OwlLives => 340,
            Self::Hush => 198,
            Self::Professor => 310,
            Self::SixBoughs => 345,
            Self::Somebody => 375,
            Self::GoldenWay | Self::TwiceFloat => 240,
            Self::HideInvite | Self::WhereIs => 305,
            Self::CountInvite | Self::InaRuns => 335,
            Self::InaFound | Self::FoundInaToo => 260,
            Self::HideToday => 385,
            Self::RiddleParents => 310,
            Self::RiddleHall | Self::RiddleLounge => 285,
            Self::RiddleBedroom | Self::RiddleGuest => 245,
            Self::RiddleKitchen | Self::RiddlePantry | Self::RiddleGarden => 220,
            Self::InaFoundToo | Self::HereYouAreToo | Self::InaCaught | Self::HidePlace => 230,
            _ => 195,
        }
    }

    pub fn main(game: &Journey) -> Self {
        if let Some(line) = game.travel_line() {
            return line;
        }
        if let Some(line) = game.scene_line() {
            return line;
        }
        if let Some(line) = game.game_line().or_else(|| game.task_line()) {
            return line;
        }
        if game.goal != Goal::Hug
            && let Some(line) = game.wood_line()
        {
            return line;
        }
        if game.enchanted()
            && game.goal != Goal::Hug
            && let Some(line) = game.garden_reaction()
        {
            return line;
        }
        match game.goal {
            Goal::Find => Self::Find,
            Goal::Carry if game.friends.held == Some(Toy::Ina) => Self::CuddleIna,
            Goal::Carry => Self::Cuddle,
            Goal::Hug => game.cuddles.line.unwrap_or(Self::Love),
            Goal::Follow if game.awake() => {
                if game.outside() {
                    if game.away() {
                        Self::AtTree
                    } else if game.arch_open() > 0.98 && !game.knows_tree() {
                        Self::FollowFips
                    } else if !game.lumies.portal_ready() && game.tick >= game.heart.woke_at + 500 {
                        Self::Birdhouse
                    } else {
                        Self::Explore
                    }
                } else {
                    Self::PlayRoom
                }
            }
            Goal::Follow if game.outside() && game.garden.complete(game.tick) => Self::Gem,
            Goal::Follow if game.outside() && game.garden.found_tree => Self::Caps,
            Goal::Follow if game.outside() => Self::Tree,
            Goal::Follow => Self::Follow,
        }
    }

    pub fn hint(game: &Journey) -> Option<Self> {
        Self::hint_for(game, &game.available())
    }

    pub(crate) fn hint_for(game: &Journey, choices: &crate::actions::Available) -> Option<Self> {
        use Interaction as I;
        if game.on_stage() || game.passage.start().is_some() || game.in_round() {
            return None;
        }
        if game.carried() {
            return None;
        }
        if game.crawling() && choices.primary.is_none() {
            return Some(Self::Den);
        }
        if let Some(line) = game.garden_hint() {
            return Some(line);
        }
        if game
            .heart
            .pulse
            .is_some_and(|wave| game.tick - wave.start < 145)
            && game.goal != Goal::Hug
            && choices.primary == Some(I::Hug)
        {
            return Some(Self::Magic);
        }
        if game.wears_hat() && !game.player.grounded && game.riding().is_none() {
            return Some(Self::Fly);
        }
        if let Some(action) = choices.primary {
            return match action {
                I::Door(_) | I::Tub | I::Sit(_) | I::Flush(_) | I::Hands(_) | I::Shower => None,
                I::Slide => Some(Self::Slide),
                I::Up => Some(Self::Up),
                I::Down => Some(Self::Down),
                I::Pickup(_) if choices.cycle == Some(crate::actions::Cycle::Friends) => {
                    Some(Self::Choose)
                }
                I::Pickup(_) => Some(Self::PickUp),
                I::Invite(_) => None, // The pictures say it.
                I::Hug => None,       // The main objective already asks for a hug.
                I::Leave => Some(Self::Garden),
                I::Return => Some(Self::Home),
                I::Inspect => Some(Self::Touch),
                I::BackGarden => Some(Self::BackGarden),
                I::Wind => None, // The title above speaks of it.
                I::Investigate => Some(Self::Peek),
                I::Lift(_) => Some(Self::TakeBlock),
                I::Set if game.bricks.on_top() => Some(Self::Stack),
                I::Chest if game.bricks.next().is_some() => Some(Self::TakeBlock),
                // Only written on the screen by crate::ui
                I::Chest | I::Stow | I::Set | I::Play(_) => None,
            };
        }
        if game.bricks.carried.is_some() {
            return (game.player.grounded && !game.outside()).then_some(Self::Build);
        }
        if game.play_ride().is_some() {
            return None;
        }
        if let Some(ride) = game.riding() {
            return Some(if ride == I::Slide {
                Self::Whee
            } else {
                Self::Climb
            });
        }
        if game.goal == Goal::Hug
            || game.outside()
            || (game.in_home() && game.player.bounce.level == 0)
        {
            return None;
        }
        Some(if game.player.bounce.level == MAX_BOUNCE {
            Self::Bounce
        } else if game.player.bounce.level > 0 {
            Self::Higher
        } else if game.player.feet.y < 0.25
            && game.player.feet.xz().distance(game.cat.position) < 1.38
        {
            Self::Cat
        } else if game.awake() {
            return None;
        } else if game.goal == Goal::Follow {
            Self::Door
        } else if let Some(spot) = game.friends.placed[Toy::Ina as usize] {
            if spot.y > 1. {
                Self::BedIna
            } else {
                Self::FloorIna
            }
        } else if game.on_bed() {
            Self::Bed
        } else {
            Self::Tent
        })
    }
}

/// The last Vorbis granule is a sample count, independent of encoder padding.
/// Read the packaged mono stream once per ID, without decoding it on the game thread.
fn vorbis_ticks(bytes: &[u8]) -> Option<u64> {
    if bytes.get(..4)? != b"OggS" {
        return None;
    }
    let header = 27 + usize::from(*bytes.get(26)?);
    if bytes.get(header..header + 7)? != b"\x01vorbis" {
        return None;
    }
    let rate = u32::from_le_bytes(bytes.get(header + 12..header + 16)?.try_into().ok()?) as u64;
    let last = bytes.windows(4).rposition(|w| w == b"OggS")?;
    if bytes.get(last + 5)? & 4 == 0 || rate == 0 {
        return None;
    }
    let samples = u64::from_le_bytes(bytes.get(last + 6..last + 14)?.try_into().ok()?);
    let ticks = samples.checked_mul(100)?.div_ceil(rate);
    (ticks > 0).then_some(ticks)
}

struct Recording {
    source: AudioSource,
    ticks: u64,
}

fn select_recording(
    line: Line,
    personal: Option<Recording>,
    available: u64,
    bundled: Option<u64>,
) -> Option<(Recording, bool)> {
    if let Some(take) = personal.filter(|take| take.ticks <= available) {
        return Some((take, true));
    }
    let ticks = bundled.filter(|&ticks| ticks <= available)?;
    Some((
        Recording {
            source: line.clip(),
            ticks,
        },
        false,
    ))
}

pub struct Voices;
impl Plugin for Voices {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, speak);
        #[cfg(feature = "playtest")]
        app.add_systems(Update, |started: Query<&Line, Added<AudioSink>>| {
            for line in &started {
                println!("Audio sink started: {line:?}");
            }
        });
    }
}

// A take is local to this Mac. Only Leonie's lines may be overridden.
// Read on cue so a freshly approved take works without restarting the game.
fn approved_take(line: Line, root: &std::path::Path) -> Option<Recording> {
    let file = line.personal_file()?;
    let approved = root.join("Stimmen");
    if approved.is_symlink() || root.is_symlink() {
        return None;
    }
    if approved.join(file).try_exists().ok()? {
        return personal_take(line, &approved);
    }
    if approved.join(format!("{file}.retired")).try_exists().ok()? {
        return None;
    }
    let old = root.join("Prototype-0.1");
    if old.is_symlink() {
        return None;
    }
    personal_take(line, &old.join("Stimmen"))
}

fn personal_take(line: Line, folder: &std::path::Path) -> Option<Recording> {
    use std::{fs, io::Cursor};
    if folder.is_symlink() {
        return None;
    }
    let path = folder.join(line.personal_file()?);
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > 512_000 {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let mut wav = hound::WavReader::new(Cursor::new(&bytes)).ok()?;
    let spec = wav.spec();
    if spec.channels != 1
        || spec.sample_rate != 24_000
        || spec.bits_per_sample != 16
        || spec.sample_format != hound::SampleFormat::Int
        || !(3_600..=192_000).contains(&wav.duration())
    {
        return None;
    }
    let peak = wav
        .samples::<i16>()
        .try_fold(0, |peak, sample| sample.map(|s| peak.max(s.unsigned_abs())))
        .ok()?;
    let ticks = u64::from(wav.duration()).div_ceil(240);
    (peak > 100).then(|| Recording {
        source: AudioSource {
            bytes: bytes.into(),
        },
        ticks,
    })
}

#[derive(Default)]
struct Narration {
    tick: u64,
    scene: Option<(crate::timeline::Scene, u64)>,
    main: Option<Line>,
    main_due: u64,
    hint: Option<Line>,
    due: u64,
    heard: std::collections::HashSet<Line>,
    /// Luna's last tip. She does not repeat herself to somebody who runs in circles.
    tip: Option<(u64, Line)>,
}

/// So long Luna waits until she says the same thing again.
const AGAIN: u64 = 2500;

impl Narration {
    fn next(&mut self, game: &Journey, tips: bool, busy: bool) -> Option<Line> {
        let tick = game.tick;
        self.tick = tick;
        if game.scene().is_some() {
            let cue = game.scene_line();
            if cue == self.main {
                return None;
            }
            self.main = cue;
            self.hint = None;
            return cue;
        }
        // Leonie, Ina and Luna talk to each other at the Heart Tree and in the wood.
        if let Some((who, line)) = game.spoken() {
            if self.main == Some(line) {
                return None;
            }
            self.main = Some(line);
            self.hint = None;
            // The narrator does not say the same thing once more.
            if line == Line::SixBoughs {
                self.heard.insert(Line::ClimbUp);
            }
            if who == Who::Luna && !game.acting() {
                if self.tip.is_some_and(|(t, l)| l == line && tick < t + AGAIN) {
                    return None;
                }
                self.tip = Some((tick, line));
            }
            return Some(line);
        }
        let scene = game.opening().and_then(|_| game.gate_title());
        if scene.is_none() && game.acting() {
            return None; // The narrator listens.
        }
        let event = scene
            .or_else(|| game.travel_line())
            .or_else(|| game.game_line());
        if let Some(line) = event.or_else(|| {
            if game.enchanted() && game.goal != Goal::Hug && !game.in_round() {
                game.garden_reaction()
            } else {
                None
            }
        }) {
            if self.main == Some(line) {
                return None;
            }
            self.main = Some(line);
            self.hint = None;
            if scene.is_some() {
                self.heard.insert(line);
            }
            return Some(line);
        }
        if game.round_speaks_for_itself() {
            return None;
        }
        let main = Line::main(game);
        let hint = if tips { Line::hint(game) } else { None };
        if hint != self.hint {
            self.hint = hint;
            // Do not narrate every toy or every action Leonie runs past.
            self.due = tick
                + match hint {
                    Some(Line::Whee | Line::Slam) => 0,
                    Some(Line::Den) => 15,
                    Some(Line::Higher) => 15,
                    Some(Line::Bed | Line::Tent | Line::Door) => 240,
                    _ => 75,
                };
        }
        if self.main != Some(main) {
            self.main = Some(main);
            self.main_due = tick
                + match main {
                    // First the flowers sing.
                    Line::AllAwake => 310,
                    // Skip the pickup instruction if she immediately starts a hug.
                    _ if game.goal == Goal::Carry => 40,
                    _ => 0,
                };
        }
        // A child's own take can be longer than the hug animation.
        if game.goal == Goal::Follow && busy && self.main_due != u64::MAX {
            return None;
        }
        if tick >= self.main_due {
            self.main_due = u64::MAX;
            if game.goal == Goal::Hug || self.heard.insert(main) {
                return Some(main);
            }
        }
        hint.filter(|line| !busy && tick >= self.due && self.heard.insert(*line))
    }
}

fn speak(
    mut commands: Commands,
    menu: Res<Menu>,
    mut game: ResMut<Journey>,
    profiles: Res<Profiles>,
    mut sources: ResMut<Assets<AudioSource>>,
    playing: Query<(Entity, &Line, Option<&AudioSink>)>,
    mut state: Local<Narration>,
) {
    let prefs = profiles.prefs();
    let paused = menu.paused();
    let reset = !prefs.speech || (!paused && menu.page != Page::Playing) || game.tick < state.tick;
    if reset {
        *state = default();
    }
    let scene = game.story.map(|run| (run.scene, run.start));
    use crate::timeline::Scene;
    // The nest hug starts before the gate takes control. Its line belongs
    // to both beats and may finish during the opening movement.
    let carry_hug = state.scene.is_none()
        && matches!(scene, Some((Scene::Gate, _)))
        && state.main == Some(game.cuddles.line.unwrap_or(Line::Love));
    let cut = scene != state.scene && !carry_hug;
    if cut {
        // Skipping walks the fixed clock without polling the mixer. Suppress
        // the same follow-up narration as an uninterrupted viewing.
        match state.scene {
            Some((Scene::Gate, _)) if game.passage.gate => {
                state.heard.insert(Line::WoodGate);
            }
            Some((Scene::Luna, _)) if game.passage.luna => {
                state.heard.insert(Line::ClimbUp);
            }
            _ => {}
        }
        state.main = None;
        state.hint = None;
    }
    state.scene = scene;
    let next = if prefs.speech && menu.page == Page::Playing {
        state.next(&game, prefs.tips, !cut && !playing.is_empty())
    } else {
        None
    };
    for (entity, line, sink) in &playing {
        let muted_hint = !prefs.tips && Some(*line) != state.main && line.personal_file().is_none();
        if reset || next.is_some() || muted_hint || cut {
            if let Some(sink) = sink {
                sink.stop();
            }
            commands.entity(entity).despawn();
        } else if let Some(sink) = sink {
            if paused && !sink.is_paused() {
                sink.pause();
            } else if !paused && sink.is_paused() {
                sink.play();
            }
        }
    }
    if let Some(line) = next {
        let personal = profiles
            .voice_root()
            .and_then(|root| approved_take(line, root));
        let tick = game.tick;
        // A longer approved take can borrow silence, never the next speaker's time.
        let budget = game
            .story
            .zip(game.story_cue())
            .map_or(u64::MAX, |(run, cue)| run.start + cue.next - tick);
        let Some((clip, _local)) = select_recording(line, personal, budget, line.ticks()) else {
            return; // the caption still uses the typed line
        };
        if let Some(run) = &mut game.story {
            run.voice = Some((line, tick + clip.ticks));
        }
        #[cfg(feature = "playtest")]
        println!("Speech: {line:?} personal={_local} {tick}");
        commands.spawn((
            line,
            AudioPlayer::new(sources.add(clip.source)),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(game.carries(line))),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::TENT;

    #[test]
    fn all_recordings_are_distinct_decodable_and_audible() {
        let mut words = std::collections::HashSet::new();
        let mut clips = std::collections::HashSet::new();
        for &line in Line::ALL {
            assert!(words.insert(line.text()));
            let clip = line.clip();
            assert!(clips.insert(clip.bytes.clone()));
            let samples: Vec<_> = clip.decoder().collect();
            assert!(samples.len() > 5_000, "{line:?} too short");
            assert!(samples.iter().any(|x| x.abs() > 0.05), "{line:?} silent");
        }
    }

    #[test]
    fn sentences_of_the_games_are_never_cut_short() {
        use bevy::audio::Source;
        let first = Line::ALL
            .iter()
            .position(|l| *l == Line::HideInvite)
            .unwrap();
        let told = Line::ALL
            .iter()
            .filter(|l| l.speaker() == "Luna")
            .chain(&[Line::Missing, Line::FipsHouse, Line::SleepyBud])
            .chain(&[Line::HillBreathes, Line::TalkToo, Line::Hush])
            .chain(&[Line::OwlBlinked, Line::OwlLives]);
        for &line in Line::ALL[first..].iter().chain(told) {
            let clip = line.clip();
            let sound = clip.decoder();
            let rate = f32::from(sound.channels().get()) * sound.sample_rate().get() as f32;
            let long = sound.count() as f32 / rate;
            assert!(line.lasts() as f32 * 0.01 > long, "{line:?} {long}");
        }
    }

    #[test]
    fn speech_and_text_switches_are_independent() {
        let mut app = App::new();
        app.init_resource::<Assets<AudioSource>>()
            .init_resource::<Journey>()
            .init_resource::<Profiles>()
            .init_resource::<Menu>()
            .add_plugins(Voices);
        app.world_mut().resource_mut::<Menu>().open(Page::Playing);
        for (speech, text) in [
            (true, true),
            (true, false),
            (false, true),
            (false, false),
            (true, false),
        ] {
            let prefs = &mut app.world_mut().resource_mut::<Profiles>().preferences[0];
            prefs.speech = speech;
            prefs.text = text;
            app.update();
            let world = app.world_mut();
            assert_eq!(
                world.query::<&Line>().iter(world).count(),
                usize::from(speech)
            );
            assert_eq!(world.resource::<Profiles>().prefs().text, text);
        }
    }

    #[test]
    fn cycling_every_toy_speaks_one_neutral_hint() {
        let mut game = Journey::default();
        game.player.feet = TENT;
        let mut voice = Narration::default();
        assert_eq!(voice.next(&game, true, false), Some(Line::Find));
        game.tick = 100;
        assert_eq!(voice.next(&game, true, true), None);
        assert_eq!(voice.next(&game, true, false), Some(Line::Choose));
        for _ in Toy::ALL {
            game.friends.cycle(TENT, 1);
            game.tick += 100;
            assert_eq!(Line::hint(&game), Some(Line::Choose));
            assert_eq!(voice.next(&game, true, false), None);
        }
    }

    #[test]
    fn dialogue_plays_once_in_order_even_with_hints_off() {
        let mut j = Journey::checkpoint(false);
        j.start_scene();
        let mut voice = Narration::default();
        let mut heard = Vec::new();
        for t in 0..crate::heart::LENGTH {
            if let Some(line) = voice.next(&j, false, false) {
                heard.push((t, line));
                assert_eq!(Some(line), j.scene_line());
                assert_eq!(voice.next(&j, false, true), None);
            }
            j.tick += 1;
        }
        assert_eq!(heard, crate::heart::CUES);
        j.wake();
        assert_eq!(voice.next(&j, false, false), Some(Line::Explore));
    }

    /// Everything somebody says until nobody is acting any more, and when
    fn told(j: &mut Journey, voice: &mut Narration, step: impl Fn(&mut Journey)) -> Vec<Line> {
        let mut heard: Vec<(u64, Line)> = Vec::new();
        for _ in 0..3000 {
            let busy = heard.last().is_some_and(|(t, l)| j.tick < t + l.lasts());
            if let Some(line) = voice.next(j, false, busy) {
                assert!(!busy, "{line:?} interrupts {:?}", heard.last());
                heard.push((j.tick, line));
            }
            j.tick += 1;
            step(j);
        }
        heard.into_iter().map(|(_, line)| line).collect()
    }

    #[test]
    fn nobody_is_interrupted_at_the_trunk_and_the_narrator_does_not_repeat_luna() {
        let mut j = Journey::checkpoint(true);
        j.passage.route = crate::location::Route::Island;
        j.passage.bloomed = true;
        j.player.feet = crate::portal::LAND;
        j.stage_meeting(0);
        let mut voice = Narration::default();
        let heard = told(&mut j, &mut voice, |j| {
            if let Some(t) = j.meeting() {
                j.direct(t);
            }
        });
        assert_eq!(heard, crate::luna::WORDS.map(|w| w.3));
        // Up in the nest there is something new to talk about.
        j.climb.best = crate::climb::TOP + 1;
        assert_eq!(voice.next(&j, true, false), Some(Line::GlimmerBud));
    }

    #[test]
    fn the_hug_ends_what_ina_says_about_the_bud() {
        let mut j = Journey::checkpoint(true);
        j.tick = 2000;
        j.passage.route = crate::location::Route::Island;
        j.passage.bloomed = true;
        j.passage.luna = true;
        j.passage.home = true;
        j.lumies.saved = 1;
        j.player.feet = crate::climb::perch(crate::climb::TOP).at + Vec3::Y * 0.01;
        j.arrive(crate::climb::TOP);
        let mut voice = Narration::default();
        let mut heard = vec![];
        for t in 0..3000 {
            match t {
                400 => j.wave(false),
                // Right into her sentence
                700 => {
                    j.goal = Goal::Hug;
                    j.hug_start = j.tick;
                    j.cuddles.line = Some(Line::Love);
                }
                _ => (),
            }
            heard.extend(voice.next(&j, false, false));
            j.tick += 1;
            match j.opening() {
                Some(t) => j.direct(t),
                None => j.try_gate(),
            }
        }
        assert_eq!(heard.last(), Some(&Line::WoodGate), "{heard:?}");
        for line in [Line::SleepyBud, Line::WoodGate] {
            assert_eq!(heard.iter().filter(|l| **l == line).count(), 1, "{heard:?}");
        }
    }

    #[test]
    fn luna_repeats_a_tip_only_after_a_while() {
        let mut j = Journey::checkpoint(true);
        j.passage.route = crate::location::Route::Island;
        j.passage.bloomed = true;
        j.passage.luna = true;
        j.climb.best = crate::climb::TOP + 1;
        let mut voice = Narration::default();
        let mut visit = |j: &mut Journey, wait: u64| {
            j.player.feet = crate::portal::LAND;
            j.visit_luna();
            voice.next(j, false, false);
            j.tick += wait;
            j.player.feet = crate::luna::HOME + vec3(1.1, 0.01, 1.2);
            j.visit_luna();
            assert_eq!(j.luna_says(), Some(Line::Somebody));
            voice.next(j, false, false)
        };
        assert_eq!(visit(&mut j, 50), Some(Line::Somebody));
        assert_eq!(visit(&mut j, 400), None);
        assert_eq!(visit(&mut j, 400), None);
        assert_eq!(visit(&mut j, AGAIN), Some(Line::Somebody));
    }

    #[test]
    fn the_narrator_speaks_about_the_wood_once() {
        let mut j = Journey::checkpoint(true);
        j.tick += 1000;
        j.passage.luna = true;
        j.passage.bear = true;
        j.stage_glade(crate::glade::CENTER + vec3(0., 0.01, 4.));
        let mut voice = Narration::default();
        assert_eq!(voice.next(&j, true, false), Some(Line::WakeFlowers));
        let door = crate::glade::DOOR + vec3(0.7, 0.01, 0.5);
        for _ in 0..3 {
            for feet in [door, crate::glade::CENTER + vec3(0., 0.01, 4.)] {
                j.player.feet = feet;
                j.tick += 400;
                let line = voice.next(&j, false, false);
                assert!(line.is_none() || line == Some(Line::WayBack), "{line:?}");
            }
        }
        assert!(voice.heard.contains(&Line::WayBack));
    }

    #[test]
    fn nobody_asks_for_ina_before_she_has_hidden() {
        use crate::games::{Phase, Sport};
        let mut j = Journey::checkpoint(true);
        j.tick = 1000;
        j.player.feet = vec3(-9.6, 0.01, 1.7);
        j.heart.companion = j.player.feet + vec3(0.8, 0.57, 0.);
        let mut voice = Narration::default();
        voice.next(&j, false, false);
        j.begin_round(Sport::Hide);
        let mut heard = vec![];
        for _ in 0..3400 {
            if let Some(line) = voice.next(&j, false, false) {
                heard.push(line);
                let hunt = j.games.round.as_ref().unwrap().phase == Phase::Hunt;
                assert!(line != Line::SeekIna || hunt, "{heard:?}");
            }
            j.tick += 1;
            j.play_round();
        }
        assert_eq!(heard[..2], [Line::HideToday, Line::HideInvite]);
        assert_eq!(heard[7..9], [Line::Coming, Line::SeekIna], "{heard:?}");
        assert_eq!(heard.iter().filter(|l| **l == Line::SeekIna).count(), 1);
    }

    #[test]
    fn every_cuddle_sentence_has_its_turn_before_one_returns() {
        for start in 0..40 {
            let mut c = Cuddles::default();
            let mut last = None;
            for round in 0..4 {
                let mut heard = std::collections::HashSet::new();
                // Later rounds leave out the sentence that ended the one before.
                for n in 0..CUDDLES.len() - usize::from(round > 0) {
                    c.next(None, start * 977 + round * 5000 + n as u64 * 263);
                    assert_ne!(c.line, last);
                    assert!(heard.insert(c.line));
                    last = c.line;
                }
            }
        }
    }

    #[test]
    fn the_first_hugs_keep_their_words() {
        let mut j = Journey::default();
        let hug = |j: &mut Journey, toy| {
            j.friends.pickup(toy);
            j.tick += 700;
            j.interact(Interaction::Hug);
            Line::main(j)
        };
        assert_eq!(hug(&mut j, Toy::Cat), Line::Missed);
        assert_eq!(hug(&mut j, Toy::Ina), Line::Love);
        let later = hug(&mut j, Toy::Ina);
        assert!(![Line::Love, Line::Missed].contains(&later), "{later:?}");
    }

    #[test]
    fn immediate_hug_skips_the_prompt_and_precedes_the_butterfly() {
        let mut game = Journey::default();
        let mut voice = Narration::default();
        game.friends.pickup(Toy::Ina);
        game.goal = Goal::Carry;
        assert_eq!(voice.next(&game, false, false), None);
        game.tick = 10;
        game.goal = Goal::Hug;
        assert_eq!(voice.next(&game, false, true), Some(Line::Love));
        game.tick += 100;
        assert_eq!(voice.next(&game, false, false), None);
        game.tick += 60;
        game.goal = Goal::Follow;
        assert_eq!(voice.next(&game, false, true), None);
        game.tick += 65;
        assert_eq!(voice.next(&game, false, false), Some(Line::Follow));
        game.tick += 500;
        assert_eq!(voice.next(&game, false, false), None);
    }
}

#[cfg(test)]
mod recording_tests {
    use super::*;
    use std::fs;

    #[test]
    fn only_a_valid_matching_local_take_overrides_leonie() {
        let dir = std::env::temp_dir().join(format!("leonie-voice-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Love.wav");
        fs::write(&path, b"incomplete").unwrap();
        assert!(personal_take(Line::Love, &dir).is_none());
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 24_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for n in 0..6_000 {
            writer.write_sample((n % 400 - 200) as i16).unwrap();
        }
        writer.finalize().unwrap();
        assert_eq!(
            personal_take(Line::Love, &dir)
                .unwrap()
                .source
                .decoder()
                .count(),
            6_000
        );
        assert!(personal_take(Line::Missed, &dir).is_none());
        let approved = dir.join("Stimmen");
        let legacy = dir.join("Prototype-0.1/Stimmen");
        let drafts = dir.join("Entwuerfe");
        for folder in [&approved, &legacy, &drafts] {
            fs::create_dir_all(folder).unwrap();
        }
        fs::copy(&path, drafts.join("Love.wav")).unwrap();
        assert!(approved_take(Line::Love, &dir).is_none());
        fs::copy(&path, legacy.join("Love.wav")).unwrap();
        assert!(approved_take(Line::Love, &dir).is_some());
        fs::write(approved.join("Love.wav.retired"), []).unwrap();
        assert!(approved_take(Line::Love, &dir).is_none());
        fs::copy(&path, approved.join("Love.wav")).unwrap();
        assert!(approved_take(Line::Love, &dir).is_some());
        fs::remove_file(approved.join("Love.wav")).unwrap();
        assert!(approved_take(Line::Love, &dir).is_none());
        fs::copy(&path, dir.join("Find.wav")).unwrap();
        assert!(personal_take(Line::Find, &dir).is_none());
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod track_tests {
    use super::*;
    use crate::timeline::Scene;
    use bevy::audio::Source;

    #[test]
    fn all_story_cues_fit_and_identify_the_speaker() {
        use Scene::*;
        let mut count = 0;
        for scene in [Awakening, Luna, MoveIn, Gate, Bear] {
            for t in 0..crate::heart::LENGTH {
                let Some(cue) = scene.cue(t).filter(|c| c.at == t) else {
                    continue;
                };
                count += 1;
                assert!(cue.at < cue.until && cue.until <= cue.next, "{cue:?}");
                assert!(cue.line.ticks().unwrap() <= cue.next - t, "{cue:?}");
                if let Some(who) = cue.who {
                    assert_eq!(who.name(), cue.line.speaker());
                }
            }
        }
        assert_eq!(count, 22);
    }

    #[test]
    fn catalog_has_text_speaker_and_measured_duration_for_every_id() {
        for &line in Line::ALL {
            assert!(!line.text().trim().is_empty());
            assert!(
                matches!(line.speaker(), "Leonie" | "Ina" | "Luna" | "Guide"),
                "{line:?}"
            );
            assert_eq!(line.personal_file().is_some(), line.speaker() == "Leonie");
            let ticks = line.ticks().unwrap();
            let (bundled, local) = select_recording(line, None, u64::MAX, Some(ticks)).unwrap();
            assert!(!local);
            let audio = bundled.source.decoder();
            let rate = u64::from(audio.channels().get()) * u64::from(audio.sample_rate().get());
            let decoded = (audio.count() as u64 * 100).div_ceil(rate);
            // A decoder may include the tail of the final Vorbis block.
            assert!(
                decoded.abs_diff(ticks) <= 5,
                "{line:?} {decoded} vs {ticks}"
            );
            assert!(select_recording(line, None, u64::MAX, None).is_none());
        }
        assert_eq!(vorbis_ticks(b"invalid"), None);
    }

    #[test]
    fn speech_captions_and_interruption_are_independent() {
        for speech in [false, true] {
            for text in [false, true] {
                let mut app = App::new();
                let mut game = Journey::checkpoint(false);
                game.start_scene();
                game.tick += 130;
                let mut prefs = Profiles::default();
                prefs.preferences[0].speech = speech;
                prefs.preferences[0].text = text;
                prefs.preferences[0].tips = false;
                app.init_resource::<Assets<AudioSource>>()
                    .insert_resource(prefs)
                    .insert_resource(game)
                    .init_resource::<Menu>()
                    .add_plugins(Voices);
                app.world_mut().resource_mut::<Menu>().open(Page::Playing);
                app.update();
                let world = app.world_mut();
                assert_eq!(
                    world.query::<&Line>().iter(world).count(),
                    usize::from(speech)
                );
                let game = world.resource::<Journey>();
                assert_eq!(game.caption(text).is_some(), text);
                assert_eq!(game.scene_line(), Some(Line::Glow));
                world.resource_mut::<Menu>().open(Page::Pause);
                app.update();
                assert_eq!(app.world().resource::<Journey>().scene(), Some(130));
                app.world_mut().resource_mut::<Menu>().open(Page::Title);
                app.update();
                let world = app.world_mut();
                assert_eq!(world.query::<&Line>().iter(world).count(), 0);
            }
        }
    }

    #[test]
    fn longer_synthetic_take_can_borrow_only_the_gap_between_cues() {
        let folder =
            std::env::temp_dir().join(format!("leonie-r7-synthetic-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join("Listen.wav");
        let mut writer = hound::WavWriter::create(
            file,
            hound::WavSpec {
                channels: 1,
                sample_rate: 24_000,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )
        .unwrap();
        for i in 0..72_000 {
            writer.write_sample((i % 800 - 400) as i16).unwrap();
        }
        writer.finalize().unwrap();
        let line = Line::Listen;
        let choose = |available| {
            select_recording(line, personal_take(line, &folder), available, line.ticks()).unwrap()
        };
        let (long, local) = choose(430);
        assert!(local && long.ticks == 300 && long.ticks > line.ticks().unwrap());
        let (fallback, local) = choose(299);
        assert!(!local && fallback.ticks == line.ticks().unwrap());
        std::fs::remove_dir_all(folder).unwrap();

        let mut game = Journey::checkpoint(false);
        game.begin(Scene::Awakening);
        let start = game.tick;
        game.tick = start + 1560;
        game.story.as_mut().unwrap().voice = Some((line, game.tick + long.ticks));
        game.tick += 299;
        assert_eq!(game.scene_line(), Some(line));
        game.tick += 1;
        assert_eq!(game.scene_line(), None);
        game.tick = start + 1990;
        assert_eq!(game.scene_line(), Some(Line::Sneeze));
    }
}
