use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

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
    pub warning: bool,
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
            warning: false,
        }
    }
}
impl Profiles {
    pub fn load() -> Self {
        let dir = std::env::var_os("LEONIE_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                    .join("Library/Application Support/Leonie/Prototype-0.1")
            });
        Self::read(dir.join("settings.json"))
    }
    fn read(path: PathBuf) -> Self {
        let parse = |file: &std::path::Path| -> Option<Self> {
            let profile: Self = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
            (profile.version == 1 && profile.active < profile.slots.len()).then_some(profile)
        };
        let mut p = parse(&path)
            .or_else(|| parse(&path.with_extension("bak")))
            .unwrap_or_default();
        p.path = path;
        p
    }
    pub fn aids(&self) -> Aids {
        self.slots[self.active]
    }
    pub fn voice_dir(&self) -> PathBuf {
        self.path.with_file_name("Stimmen")
    }
    /// The story from the start. Buildings, toys and stars on the cards stay.
    pub fn start_over(&self) -> crate::Journey {
        self.furnish(default())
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
                    j.passage.island = true;
                    j.feet = crate::portal::LAND;
                    j.previous = j.feet;
                    j.yaw = std::f32::consts::PI;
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
        let away = passage.island || passage.glade;
        if away || passage.returned {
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
    pub fn save(&mut self) {
        self.warning = self.write().map_err(|e| error!("Settings: {e}")).is_err();
    }
    fn write(&self) -> io::Result<()> {
        fs::create_dir_all(self.path.parent().unwrap())?;
        let temp = self.path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        if let Ok(bytes) = fs::read(&self.path)
            && let Ok(old) = serde_json::from_slice::<Profiles>(&bytes)
            && old.active < old.slots.len()
            && old.version == 1
        {
            fs::write(self.path.with_extension("bak"), bytes)?;
        }
        fs::rename(temp, &self.path)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_profiles_clears_queued_jump_and_input() {
        use crate::{Actions, Journey, Menu, controls::read_input};

        let dir = std::env::temp_dir().join(format!("leonie-switch-{}", std::process::id()));
        let path = dir.join("prefs.json");
        let mut app = App::new();
        app.insert_resource(Profiles::read(path.clone()))
            .init_resource::<Actions>()
            .init_resource::<crate::controls::MouseInput>()
            .init_resource::<Menu>()
            .init_resource::<Journey>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(PreUpdate, read_input);

        let world = app.world_mut();
        let mut game = world.resource_mut::<Journey>();
        game.jumps.press(0, false, false, Aids::default());
        world.resource_mut::<Actions>().jump = Some(0);
        world.resource_mut::<Menu>().cursor = 2;
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        app.update();

        assert_eq!(Profiles::read(path).active, 1);
        assert!(app.world().resource::<Actions>().jump.is_none());
        assert!(
            !app.world_mut()
                .resource_mut::<Journey>()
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
        let mut p = Profiles::read(path.clone());
        p.remember(Progress::Stone);
        let mut j = Profiles::read(path.clone()).resume();
        assert_eq!(j.interaction(), Some(crate::movement::Interaction::Inspect));
        j.start_scene();
        assert!(j.scene().is_some());
        p.remember(Progress::Awake);
        p.remember(Progress::Stone);
        let mut loaded = Profiles::read(path).resume();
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
        let mut p = Profiles::read(path.clone());
        let mut j = crate::Journey::checkpoint(true);
        j.lumies.saved = 1;
        j.passage.dust = 2;
        p.remember_garden(0, 1, &j.passage);
        assert!(Profiles::read(path.clone()).resume().enchanted());
        j.passage.island = true;
        j.passage.dust = 4;
        j.passage.bloomed = true;
        j.passage.luna = true;
        p.remember_garden(0, 1, &j.passage);
        let r = Profiles::read(path.clone()).resume();
        assert!(!r.passage.home && !r.passage.gate);
        // Fips has moved in and the gate is open, and both stay that way.
        j.passage.home = true;
        p.remember_garden(0, 1, &j.passage);
        let r = Profiles::read(path.clone()).resume();
        assert!(r.passage.home && !r.passage.gate);
        j.passage.gate = true;
        p.remember_garden(0, 1, &j.passage);
        assert!(!Profiles::read(path.clone()).resume().passage.bear);
        // Whoever stops on the clearing goes on at the Heart Tree.
        j.passage.island = false;
        j.passage.glade = true;
        j.passage.bear = true;
        p.remember_garden(0, 1, &j.passage);
        p.remember_garden(0, 0, &default());
        let mut p = Profiles::read(path.clone());
        let mut j = p.resume();
        assert_eq!(j.feet, crate::portal::LAND);
        assert!(j.lumies.portal_ready() && j.passage.island && j.passage.bloomed);
        // Luna sits at the tree and has left the garden.
        assert!(j.passage.luna && j.professor(0.).is_some());
        assert!(j.passage.home && j.passage.gate && j.passage.bear);
        assert!(!j.passage.glade);
        assert!(j.moving().is_none() && j.opening().is_none());
        assert_eq!(j.wood(0.), 1.);
        assert_eq!(j.passage.dust, 6);
        assert_eq!(j.travel_line(), None);
        p.active = 1;
        assert!(!p.resume().passage.island && !p.resume().passage.luna);
        assert!(!p.resume().passage.home && !p.resume().passage.gate);
        p.active = 0;
        j.return_to_garden();
        p.remember_garden(0, 1, &j.passage);
        let back = Profiles::read(path).resume();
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
        let mut p = Profiles::read(path.clone());
        p.remember_garden(0b0001001, 2, &default());
        p.remember_garden(0b0011000, 4, &default());
        let mut p = Profiles::read(path.clone());
        let j = p.resume();
        assert!(j.enchanted() && j.performance().is_none());
        assert_eq!(j.magic.hearts, 0b0011001);
        p.active = 1;
        p.remember_garden(0b1000000, 1, &default());
        let mut p = Profiles::read(path);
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
        let mut p = Profiles::read(path.clone());
        p.slots[0].early = false;
        p.preferences[0].device = Device::Mouse;
        p.preferences[1].tips = false;
        p.preferences[0].speech = false;
        p.preferences[0].look_speed = 75;
        p.preferences[1].invert_y = true;
        p.preferences[1].text = false;
        p.active = 1;
        p.slots[1].late = false;
        p.write().unwrap();
        let other = Profiles::read(path.clone());
        assert_eq!(other.active, 1);
        assert_eq!(other.slots, p.slots);
        assert_eq!(other.preferences, p.preferences);
        p.active = 0;
        p.write().unwrap();
        fs::write(&path, "{").unwrap();
        assert_eq!(Profiles::read(path).active, 1);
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
