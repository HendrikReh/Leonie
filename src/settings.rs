mod diagnostics;
mod manage;
mod migration;
mod paths;
mod record;
mod storage;
mod writer;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Aids {
    pub late: bool,
    pub early: bool,
}
impl Default for Aids {
    fn default() -> Self {
        Self {
            late: true,
            early: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Device {
    #[default]
    Auto,
    Controller,
    Keyboard,
    Mouse,
}

impl Device {
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Controller,
            Self::Controller => Self::Keyboard,
            Self::Keyboard => Self::Mouse,
            Self::Mouse => Self::Auto,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Automatisch",
            Self::Controller => "Controller",
            Self::Keyboard => "Tastatur",
            Self::Mouse => "Maus",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Loudness {
    Off,
    Quiet,
    #[default]
    Normal,
    Loud,
}

impl Loudness {
    pub fn change(&mut self, quieter: bool) {
        let all = [Self::Off, Self::Quiet, Self::Normal, Self::Loud];
        *self = all[(*self as usize + if quieter { all.len() - 1 } else { 1 }) % all.len()];
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Aus",
            Self::Quiet => "Leise",
            Self::Normal => "Normal",
            Self::Loud => "Laut",
        }
    }
    /// Factor for the amplitude. Each step is clearly audible, but never a shock.
    pub fn gain(self) -> f32 {
        match self {
            Self::Off => 0.,
            Self::Quiet => 0.45,
            Self::Normal => 1.,
            Self::Loud => 1.8,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    #[serde(skip_serializing_if = "crate::bindings::Bindings::is_default")]
    pub bindings: crate::bindings::Bindings,
    pub device: Device,
    pub tips: bool,
    pub look_speed: u16,
    pub invert_y: bool,
    pub speech: bool,
    pub text: bool,
    pub music: Loudness,
    pub sounds: Loudness,
}
impl Preferences {
    const SPEEDS: [u16; 5] = [50, 75, 100, 125, 150];

    pub fn speed_percent(self) -> u16 {
        if Self::SPEEDS.contains(&self.look_speed) {
            self.look_speed
        } else {
            100
        }
    }

    pub fn change_speed(&mut self, slower: bool) {
        let n = Self::SPEEDS.len();
        let current = self.speed_percent();
        let index = Self::SPEEDS.iter().position(|&s| s == current).unwrap();
        self.look_speed = Self::SPEEDS[(index + if slower { n - 1 } else { 1 }) % n];
    }

    pub fn camera_input(self, stick: Vec2) -> Vec2 {
        let y = if self.invert_y { -stick.y } else { stick.y };
        Vec2::new(stick.x, y) * (f32::from(self.speed_percent()) / 100.)
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            bindings: default(),
            device: Device::Auto,
            tips: true,
            look_speed: 100,
            invert_y: false,
            speech: true,
            text: true,
            music: default(),
            sounds: default(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Progress {
    #[default]
    Bedroom,
    Stone,
    Awake,
}

#[derive(Resource, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Profiles {
    version: u8,
    pub active: usize,
    pub slots: [Aids; 2],
    pub progress: [Progress; 2],
    hearts: [u8; 2],
    lumies: [u8; 2],
    pub islands: [crate::portal::IslandSave; 2],
    /// None until something was built
    bricks: [Option<crate::bricks::Save>; 2],
    sand: [crate::playground::sand::Save; 2],
    pub preferences: [Preferences; 2],
    #[serde(skip)]
    path: PathBuf,
    #[serde(skip)]
    storage: storage::Storage,
}
impl Default for Profiles {
    fn default() -> Self {
        Self {
            version: 1,
            active: 0,
            slots: [Aids::default(); 2],
            progress: default(),
            hearts: default(),
            lumies: default(),
            islands: default(),
            bricks: default(),
            sand: default(),
            preferences: default(),
            path: PathBuf::new(),
            storage: storage::Storage::default(),
        }
    }
}
impl Profiles {
    #[cfg(test)]
    pub(crate) fn fixture(path: PathBuf) -> Self {
        Self::open(path)
    }
    pub fn load() -> io::Result<Self> {
        Ok(Self::open(paths::directory()?.join("settings.json")))
    }
    #[cfg(feature = "playtest")]
    pub fn directory(&self) -> String {
        self.path.parent().unwrap().display().to_string()
    }
    pub fn aids(&self) -> Aids {
        self.slots[self.active]
    }
    pub fn voice_root(&self) -> Option<&std::path::Path> {
        if cfg!(any(feature = "playtest", feature = "content-dev"))
            || std::env::var_os("LEONIE_DATA_DIR").is_some()
        {
            return None;
        }
        self.path.parent()?.parent()
    }
    /// The story from the start. Buildings, toys and stars on the cards stay.
    pub fn start_over(&self) -> crate::Journey {
        let mut game = self.furnish(default());
        game.passage.replaying = self.progress[self.active] == Progress::Awake;
        game
    }
    fn furnish(&self, mut j: crate::Journey) -> crate::Journey {
        if let Some(save) = &self.bricks[self.active] {
            j.bricks = crate::bricks::Bricks::restore(save, &mut j.friends);
        }
        j.playground.sand = crate::playground::Sandbox::restore(&self.sand[self.active]);
        j
    }
    pub fn remember_bricks(&mut self, game: &crate::Journey) {
        let save = Some(game.bricks.save(&game.friends));
        let slot = self.active;
        if self.bricks[slot] != save {
            self.bricks[slot] = save;
            self.save();
        }
    }
    pub fn remember_sand(&mut self, game: &crate::Journey) {
        let save = game.playground.sand.save();
        let slot = self.active;
        if self.sand[slot] != save {
            self.sand[slot] = save;
            self.save();
        }
    }
    pub fn resume(&self) -> crate::Journey {
        self.furnish(self.checkpoint())
    }
    fn checkpoint(&self) -> crate::Journey {
        match self.progress[self.active] {
            Progress::Bedroom => default(),
            Progress::Stone => crate::Journey::checkpoint(false),
            Progress::Awake => {
                let mut j = crate::Journey::checkpoint(true);
                j.magic.hearts = self.hearts[self.active] & 0x7f;
                j.lumies.saved = self.lumies[self.active] & 7;
                let saved = self.islands[self.active];
                j.passage.dust = saved.dust;
                j.passage.bloomed = saved.bloomed;
                j.passage.luna = saved.luna;
                j.passage.home = saved.home;
                j.passage.gate = saved.gate;
                j.passage.bear = saved.bear;
                if saved.here && j.lumies.portal_ready() {
                    j.passage.route = crate::location::Route::Island;
                    j.player.feet = crate::portal::LAND;
                    j.player.previous = j.player.feet;
                    j.player.yaw = std::f32::consts::PI;
                    j.follow();
                }
                j
            }
        }
    }
    pub fn remember_garden(&mut self, hearts: u8, lumies: u8, passage: &crate::portal::Passage) {
        let slot = self.active;
        let mut saved = self.islands[slot];
        // A replay of the bedroom never replaces a more advanced checkpoint.
        // Whoever stops on the clearing goes on at the Heart Tree.
        let away = passage.island() || passage.glade();
        if !passage.replaying && (away || passage.returned) {
            saved.here = away;
        }
        saved.dust |= passage.dust;
        saved.bloomed |= passage.bloomed;
        saved.luna |= passage.luna;
        saved.home |= passage.home;
        saved.gate |= passage.gate;
        saved.bear |= passage.bear;
        let combined = self.hearts[slot] | hearts;
        let rescued = self.lumies[slot] | lumies;
        if self.progress[slot] != Progress::Awake
            || self.hearts[slot] != combined
            || self.lumies[slot] != rescued
            || self.islands[slot] != saved
        {
            self.islands[slot] = saved;
            self.lumies[slot] = rescued;
            self.progress[slot] = Progress::Awake;
            self.hearts[slot] = combined;
            self.save();
        }
    }
    pub fn remember(&mut self, checkpoint: Progress) {
        if self.progress[self.active] != checkpoint && self.progress[self.active] != Progress::Awake
        {
            self.progress[self.active] = checkpoint;
            self.save();
        }
    }
    pub fn prefs(&self) -> Preferences {
        self.preferences[self.active]
    }
}
pub fn drain_saves(mut profiles: ResMut<Profiles>, mut exit: MessageReader<AppExit>) {
    if exit.read().next().is_some() {
        profiles.storage.shutdown();
    }
}

pub fn manage_profiles() -> io::Result<()> {
    manage::menu(&paths::directory()?.join("settings.json"))
        .map_err(|issue| io::Error::other(issue.message()))
}

pub fn export_diagnostics() -> io::Result<()> {
    println!(
        "Für Erwachsene. Nur technische Zähler lokal als Diagnose.txt im Spielordner speichern? Kein Versand. Zum Bestätigen ERWACHSEN EXPORT eingeben."
    );
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    if diagnostics::export(&paths::directory()?, answer.trim())? {
        println!("Diagnose.txt liegt in ~/Library/Application Support/Leonie/Prototype-0.1/.");
    } else {
        println!("Abgebrochen.")
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{Duration, Instant},
    };

    #[test]
    fn failed_checkpoint_and_building_retry_while_idle() {
        let dir = std::env::temp_dir().join(format!("leonie-retry-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        let mut p = Profiles::open(path.clone());
        let built: Profiles =
            serde_json::from_slice(include_bytes!("../tests/fixtures/v1/combined.json")).unwrap();
        let offline = dir.with_extension("offline");
        for checkpoint in [true, false] {
            fs::rename(&dir, &offline).unwrap();
            let start = Instant::now();
            if checkpoint {
                p.remember_garden(1, 0, &default())
            } else {
                p.remember_bricks(&built.resume())
            }
            p.storage.wait();
            assert!(p.notice().is_some());
            for n in 0..410 {
                p.preferences[0].tips = n % 2 == 0;
                p.save();
            }
            fs::rename(&offline, &dir).unwrap();
            while p.notice().is_some() {
                assert!(start.elapsed() < Duration::from_secs(30));
                std::thread::sleep(Duration::from_millis(10));
            }
            assert!(start.elapsed() >= Duration::from_secs(2));
            let disk = p.reload();
            assert!(!disk.prefs().tips);
            assert!(disk.resume().awake());
            assert_eq!(disk.bricks, p.bricks);
            assert_eq!(disk.resume().bricks.stars, if checkpoint { 0 } else { 2 });
        }
        fs::rename(&dir, &offline).unwrap();
        p.active = 1;
        p.save();
        p.storage.wait();
        fs::rename(offline, &dir).unwrap();
        let mut app = App::new();
        app.insert_resource(p).add_systems(Last, drain_saves);
        app.world_mut().write_message(AppExit::Success);
        app.update();
        assert_eq!(app.world().resource::<Profiles>().reload().active, 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn v1_fixtures_restore_both_slots_and_independent_aids() {
        let dir = std::env::temp_dir().join(format!("leonie-v1-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        fs::write(&path, include_bytes!("../tests/fixtures/v1/minimal.json")).unwrap();
        let old = storage::decode(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(old.active, 1);
        assert!(old.aids().early && !old.aids().late);
        assert_eq!(old.prefs(), Preferences::default());
        assert_eq!(old.progress, [Progress::Bedroom; 2]);

        fs::write(&path, include_bytes!("../tests/fixtures/v1/combined.json")).unwrap();
        let mut p = Profiles::open(path.clone());
        assert_eq!(p.active, 0);
        assert!(p.aids().late && !p.aids().early);
        assert!(!p.prefs().tips && !p.prefs().speech && p.prefs().text);
        let island = p.resume();
        assert!(island.awake() && island.passage.island() && island.passage.bear);
        assert_eq!(
            (
                island.magic.hearts,
                island.lumies.saved,
                island.passage.dust
            ),
            (127, 7, 37)
        );
        assert!(island.bricks.any());
        assert_eq!(island.bricks.stars, 2);
        assert_eq!(island.friends.placed[2], Some(vec3(2.2, 0.04, 1.4)));
        assert_eq!(island.playground.sand.save(), p.sand[0]);
        assert_eq!(island.playground.sand.cakes.len(), 1);
        p.active = 1;
        assert!(p.prefs().tips && p.prefs().speech && !p.prefs().text);
        let stone = p.resume();
        assert_eq!(
            stone.interaction(),
            Some(crate::movement::Interaction::Inspect)
        );
        assert!(!stone.awake() && stone.playground.sand.cakes.is_empty());

        for slot in 0..2 {
            p.active = slot;
            for late in [true, false] {
                for early in [true, false] {
                    p.slots[slot] = Aids { late, early };
                    p.save();
                    let loaded = p.reload();
                    assert_eq!(loaded.active, slot);
                    assert_eq!(loaded.slots, p.slots);
                    assert_eq!(loaded.preferences, p.preferences);
                    assert_eq!(loaded.progress, [Progress::Awake, Progress::Stone]);
                    assert_eq!(loaded.bricks, p.bricks);
                    assert_eq!(loaded.sand, p.sand);
                    assert_eq!(loaded.islands, p.islands);
                }
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn returning_before_bloom_preserves_the_garden_during_replay() {
        for dust in [0, 1] {
            let mut p = Profiles::default();
            let mut game = crate::Journey::checkpoint(true);
            game.passage.route = crate::location::Route::Island;
            game.passage.dust = dust;
            p.remember_garden(0, 7, &game.passage);
            game.return_to_garden();
            p.remember_garden(0, 7, &game.passage);
            let mut replay = p.start_over();
            replay.passage.route = crate::location::Route::Island;
            p.remember_garden(0, 7, &replay.passage);
            assert!(p.resume().awake() && !p.resume().at_tree());
            assert_eq!(p.resume().passage.dust, dust);
        }
    }

    #[test]
    fn completed_route_replays_without_moving_continue_or_rewarding_twice() {
        use super::record::IDS;
        let dir = std::env::temp_dir().join(format!("leonie-replay-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        fs::write(&path, include_bytes!("../tests/fixtures/v1/combined.json")).unwrap();
        let original = Profiles::open(path.clone());
        let state = IDS.map(|id| original.snapshot(id));
        let disk = || {
            IDS.map(|id| {
                fs::read(migration::root(&path).join(id.name()).join("current.json")).unwrap()
            })
        };
        let before = disk();
        drop(original);
        for stage in 0..3 {
            let mut profiles = Profiles::open(path.clone());
            assert_eq!(IDS.map(|id| profiles.snapshot(id)), state);
            let mut j = profiles.start_over();
            assert!(j.passage.replaying && !j.awake() && !j.passage.bear);
            assert!(j.bricks.any() && j.bricks.stars == 2 && j.playground.sand.cakes.len() == 1);
            let stone = crate::Journey::checkpoint(false);
            j.garden = stone.garden;
            j.guide = stone.guide;
            j.player.feet = stone.player.feet;
            j.tick = stone.tick;
            j.start_scene();
            j.tick += 150;
            assert_eq!(j.scene(), Some(150));
            profiles.remember(Progress::Stone);
            if stage == 0 {
                continue;
            }
            j.wake();
            j.passage.dust = 37;
            j.passage.gate = true;
            j.stage_hill(if stage == 1 { 50 } else { crate::glade::LENGTH });
            assert_eq!(j.passage.bear, stage == 2);
            profiles.remember_garden(127, 7, &j.passage);
            if stage == 1 {
                continue;
            }
            j.return_to_garden();
            profiles.remember_garden(127, 7, &j.passage);
            profiles.remember_garden(127, 7, &j.passage);
        }
        let mut p = Profiles::open(path.clone());
        assert_eq!(disk(), before);
        assert!(p.resume().at_tree() && p.resume().passage.bear);
        assert_eq!(state, IDS.map(|id| p.snapshot(id)));
        let mut j = p.start_over();
        j.playground.sand.cakes.clear();
        p.remember_sand(&j);
        j.passage.dust = 128;
        p.remember_garden(127, 7, &j.passage);
        let disk = p.reload();
        assert_eq!(disk.resume().passage.dust, 165);
        assert!(disk.resume().playground.sand.cakes.is_empty());
        assert_eq!(disk.snapshot(IDS[1]), state[1]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn switching_profiles_clears_queued_jump_and_input() {
        use crate::{Actions, Journey, Menu, controls::read_input};

        let dir = std::env::temp_dir().join(format!("leonie-switch-{}", std::process::id()));
        let path = dir.join("prefs.json");
        let mut app = App::new();
        app.insert_resource(Profiles::open(path.clone()))
            .init_resource::<Actions>()
            .init_resource::<crate::controls::MouseInput>()
            .init_resource::<Menu>()
            .init_resource::<Journey>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(PreUpdate, read_input);

        let world = app.world_mut();
        let mut game = world.resource_mut::<Journey>();
        game.player.jumps.press(0, false, false, Aids::default());
        world.resource_mut::<Actions>().jump = Some(0);
        world.resource_mut::<Menu>().cursor = 2;
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        app.update();

        assert_eq!(app.world().resource::<Profiles>().reload().active, 1);
        assert!(app.world().resource::<Actions>().jump.is_none());
        assert!(
            !app.world_mut()
                .resource_mut::<Journey>()
                .player
                .jumps
                .land(1, Aids::default())
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn camera_defaults_preserve_old_profiles_and_invert_only_y() {
        let mut p: Preferences = serde_json::from_str(r#"{"tips":false}"#).unwrap();
        let input = vec2(0.8, -0.4);
        assert_eq!(p.camera_input(input), input);
        assert!(!p.tips);
        for percent in [125, 150, 50, 75, 100] {
            p.change_speed(false);
            assert_eq!(p.speed_percent(), percent);
        }
        p.change_speed(true);
        p.change_speed(true);
        p.invert_y = true;
        assert_eq!(p.camera_input(input), vec2(0.4, 0.2));
        p.look_speed = 0;
        assert_eq!(p.speed_percent(), 100);
    }

    #[test]
    fn old_profiles_keep_jump_aids_and_get_automatic_controls() {
        let p: Profiles = serde_json::from_str(
            r#"{"version":1,"active":1,"slots":[{"late":true,"early":false},{"late":false,"early":true}]}"#,
        ).unwrap();
        assert!(!p.aids().late && p.aids().early);
        assert_eq!(p.prefs().device, Device::Auto);
        assert!(p.prefs().tips && p.prefs().speech && p.prefs().text);
    }

    #[test]
    fn awakening_is_per_profile_and_never_rolled_back_by_replay() {
        let dir = std::env::temp_dir().join(format!("ina-save-{}", std::process::id()));
        let path = dir.join("story.json");
        let mut p = Profiles::open(path.clone());
        p.remember(Progress::Stone);
        let mut j = p.reload().resume();
        assert_eq!(j.interaction(), Some(crate::movement::Interaction::Inspect));
        j.start_scene();
        assert!(j.scene().is_some());
        p.remember(Progress::Awake);
        p.remember(Progress::Stone);
        let mut loaded = p.reload().resume();
        assert!(loaded.awake() && loaded.garden.complete(loaded.tick));
        loaded.start_scene();
        assert!(loaded.scene().is_none());
        p.active = 1;
        assert!(!p.resume().awake());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn travel_checkpoint_survives_reload_replay_and_an_explicit_return() {
        let dir = std::env::temp_dir().join(format!("leonie-portal-{}", std::process::id()));
        let path = dir.join("story.json");
        let mut p = Profiles::open(path.clone());
        let mut j = crate::Journey::checkpoint(true);
        j.lumies.saved = 1;
        j.passage.dust = 2;
        p.remember_garden(0, 1, &j.passage);
        assert!(p.reload().resume().enchanted());
        j.passage.route = crate::location::Route::Island;
        j.passage.dust = 4;
        j.passage.bloomed = true;
        j.passage.luna = true;
        p.remember_garden(0, 1, &j.passage);
        let r = p.reload().resume();
        assert!(!r.passage.home && !r.passage.gate);
        // Fips has moved in and the gate is open, and both stay that way.
        j.passage.home = true;
        p.remember_garden(0, 1, &j.passage);
        let r = p.reload().resume();
        assert!(r.passage.home && !r.passage.gate);
        j.passage.gate = true;
        p.remember_garden(0, 1, &j.passage);
        assert!(!p.reload().resume().passage.bear);
        // Whoever stops on the clearing goes on at the Heart Tree.
        j.passage.route = crate::location::Route::Glade;
        j.passage.bear = true;
        p.remember_garden(0, 1, &j.passage);
        p.remember_garden(0, 0, &default());
        drop(p);
        let mut p = Profiles::open(path.clone());
        let mut j = p.resume();
        assert_eq!(j.player.feet, crate::portal::LAND);
        assert!(j.lumies.portal_ready() && j.passage.island() && j.passage.bloomed);
        // Luna sits at the tree and has left the garden.
        assert!(j.passage.luna && j.professor(0.).is_some());
        assert!(j.passage.home && j.passage.gate && j.passage.bear);
        assert!(!j.passage.glade());
        assert!(j.moving().is_none() && j.opening().is_none());
        assert_eq!(j.wood(0.), 1.);
        assert_eq!(j.passage.dust, 6);
        assert_eq!(j.travel_line(), None);
        p.active = 1;
        assert!(!p.resume().passage.island() && !p.resume().passage.luna);
        assert!(!p.resume().passage.home && !p.resume().passage.gate);
        p.active = 0;
        j.return_to_garden();
        p.remember_garden(0, 1, &j.passage);
        let back = p.reload().resume();
        assert!(back.enchanted() && back.passage.bloomed && back.passage.luna);
        assert!(back.passage.home && back.passage.gate);
        assert_eq!(back.passage.dust, 6);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn garden_save_before_lumies_keeps_awake_ina_and_all_hearts() {
        let p: Profiles = serde_json::from_str(
            r#"{"version":1,"progress":["Awake","Bedroom"],"hearts":[127,0]}"#,
        )
        .unwrap();
        let j = p.resume();
        assert!(j.enchanted());
        assert_eq!(j.magic.hearts, 127);
        assert_eq!(j.lumies.saved, 0);
        assert_eq!(j.garden_reaction(), None);
    }
    #[test]
    fn garden_hearts_merge_between_visits_and_stay_in_their_profile() {
        let dir = std::env::temp_dir().join(format!("leonie-hearts-{}", std::process::id()));
        let path = dir.join("story.json");
        let mut p = Profiles::open(path.clone());
        p.remember_garden(0b0001001, 2, &default());
        p.remember_garden(0b0011000, 4, &default());
        drop(p);
        let mut p = Profiles::open(path.clone());
        let j = p.resume();
        assert!(j.enchanted() && j.performance().is_none());
        assert_eq!(j.magic.hearts, 0b0011001);
        p.active = 1;
        p.remember_garden(0b1000000, 1, &default());
        drop(p);
        let mut p = Profiles::open(path);
        assert_eq!(p.resume().magic.hearts, 0b1000000);
        assert_eq!(p.resume().lumies.saved, 1);
        assert_eq!(p.resume().garden_reaction(), None);
        p.active = 0;
        p.remember_garden(0, 0, &default());
        assert_eq!(p.resume().lumies.saved, 6);
        assert_eq!(p.resume().magic.hearts, 0b0011001);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn separate_profiles_relaunch_and_recovery() {
        let dir = std::env::temp_dir().join(format!("leonie-settings-{}", std::process::id()));
        let path = dir.join("prefs.json");
        let mut p = Profiles::open(path.clone());
        p.slots[0].early = false;
        p.preferences[0].device = Device::Mouse;
        p.preferences[1].tips = false;
        p.preferences[0].speech = false;
        p.preferences[0].look_speed = 75;
        p.preferences[1].invert_y = true;
        p.preferences[1].text = false;
        p.active = 1;
        p.slots[1].late = false;
        p.save();
        let other = p.reload();
        assert_eq!(other.active, 1);
        assert_eq!(other.slots, p.slots);
        assert_eq!(other.preferences, p.preferences);
        p.active = 0;
        p.save();
        p.storage.wait();
        fs::write(migration::root(&path).join("global/current.json"), "{").unwrap();
        assert_eq!(p.reload().active, 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn music_and_sounds_are_adjusted_apart_and_per_profile() {
        // Profiles written before there was any music start with the normal loudness.
        let mut p: Profiles =
            serde_json::from_str(r#"{"version":1,"preferences":[{"speech":false},{}]}"#).unwrap();
        assert!(!p.prefs().speech);
        assert_eq!(p.prefs().music, Loudness::Normal);
        assert_eq!(p.prefs().sounds, Loudness::Normal);
        p.preferences[0].music.change(true);
        p.preferences[0].sounds.change(false);
        let p: Profiles = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert_eq!(p.preferences[0].music, Loudness::Quiet);
        assert_eq!(p.preferences[0].sounds, Loudness::Loud);
        assert_eq!(p.preferences[1].music, Loudness::Normal);
        let mut level = Loudness::Off;
        for next in [Loudness::Quiet, Loudness::Normal, Loudness::Loud] {
            let quieter = level.gain();
            level.change(false);
            assert_eq!(level, next);
            assert!(level.gain() > quieter);
        }
        level.change(false);
        assert_eq!(level.gain(), 0.);
    }
}
