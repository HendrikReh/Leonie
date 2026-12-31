//! Versioned content is independent of the save schema. Resolve both files before publishing.
use crate::{garden, voice::Line};
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::{Arc, OnceLock};

#[cfg(any(test, feature = "content-dev"))]
mod assets;
#[cfg(any(test, feature = "content-dev"))]
pub(crate) mod dev;
#[cfg(test)]
mod tests;
mod wave;
pub(crate) use wave::Pulse;

const SHARED: &str = "content/shared/heartstone.ron";
const HOME: &str = "content/home/garden.ron";
const STONE: &str = include_str!("../content/shared/heartstone.ron");
const GARDEN: &str = include_str!("../content/home/garden.ron");

macro_rules! ids {
    ($name:ident { $($id:ident),+ }) => {
        #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
        pub(crate) enum $name { $($id),+ }
    };
}
ids!(Ability { Heartstone });
ids!(Location { Garden });
ids!(Prompt { BubbleWave });
ids!(Spawn { ReturnAt });
ids!(Target {
    FipsBubble,
    GardenWonder,
    HeartTree,
    GiantFlower,
    Mossback
});
ids!(Shape { Disc, OpenDisc });
ids!(Sound { Wave, BigWave });
ids!(Step {
    RescueFips,
    FlyToTree,
    Bloom,
    MeetLuna,
    Settle,
    OpenGate,
    Cross
});
ids!(Reward {
    Fips,
    Landing,
    Blossoms,
    Luna,
    Home,
    Gate,
    Clearing
});

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mode {
    pub radius: f32,
    pub sound: Sound,
}

#[derive(Component, Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reaction {
    id: Target,
    shape: Shape,
    sight: bool,
    padding: f32,
}

#[derive(Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Rig {
    model: String,
    joint: String,
    clip: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dialogue {
    id: Prompt,
    text: String,
    voice: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Heartstone {
    schema: u32,
    id: Ability,
    pub charge_ticks: u64,
    pub charge_lead: u64,
    pub duration: u64,
    pub cooldown: u64,
    pub tap: Mode,
    pub charged: Mode,
    pub blast: f32,
    targets: Vec<Reaction>,
    actor: Rig,
    companion: Rig,
    lines: Vec<Dialogue>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    id: Step,
    requires: Vec<Reward>,
    grants: Reward,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rescue {
    object: Target,
    reward: Reward,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Garden {
    schema: u32,
    id: Location,
    model: String,
    anchor: String,
    spawn: Spawn,
    camera: (f32, f32, f32),
    ability: Ability,
    prompt: Prompt,
    rescue: Rescue,
    route: Vec<Event>,
}

pub(crate) struct Book {
    pub stone: Heartstone,
    pub camera: Vec3,
    pub spawn: Vec3,
    prompt: String,
}

fn unique<T, K: Copy + Eq + std::fmt::Debug>(
    items: &[T],
    key: impl Fn(&T) -> K,
) -> Result<(), String> {
    for (i, item) in items.iter().enumerate() {
        let id = key(item);
        if items[..i].iter().any(|other| key(other) == id) {
            return Err(format!("duplicate {id:?}"));
        }
    }
    Ok(())
}

impl Heartstone {
    fn validate(&self) -> Result<(), String> {
        if self.schema != 1 {
            return Err(format!("unsupported schema {}", self.schema));
        }
        if !(10..=crate::movement::HUG_TICKS).contains(&self.charge_ticks)
            || !(1..self.charge_ticks).contains(&self.charge_lead)
            || !(50..=300).contains(&self.duration)
            || !(260..=1000).contains(&self.cooldown)
            || !(1.0..=4.0).contains(&self.tap.radius)
            || !(4.0..=8.0).contains(&self.charged.radius)
            || self.charged.radius <= self.tap.radius
            || !(0.5..=3.0).contains(&self.blast)
            || self.tap.sound != Sound::Wave
            || self.charged.sound != Sound::BigWave
        {
            return Err("invalid tap, charge or timing".into());
        }
        unique(&self.targets, |r| r.id)?;
        use Target::*;
        for id in [FipsBubble, GardenWonder, HeartTree, GiantFlower, Mossback] {
            let rule = self
                .targets
                .iter()
                .find(|r| r.id == id)
                .ok_or_else(|| format!("missing {id:?}"))?;
            if !(0.0..=1.0).contains(&rule.padding)
                || rule.sight != matches!(id, FipsBubble | GardenWonder)
                || (rule.shape == Shape::OpenDisc) != matches!(id, GiantFlower | Mossback)
            {
                return Err(format!("invalid {id:?} reaction"));
            }
        }
        unique(&self.lines, |l| l.id)?;
        for line in &self.lines {
            if line.text.trim().is_empty()
                || line.text.chars().count() > 80
                || line.text.contains(char::is_control)
                || line.voice != "voices/BubbleWave.ogg"
            {
                return Err(format!("invalid {:?} text or voice", line.id));
            }
        }
        for (rig, model, joint, clip) in [
            (&self.actor, "leonie/Leonie.glb", "Grip.R", "Magic"),
            (&self.companion, "ina/Ina.glb", "Carry.R", "Wake"),
        ] {
            if (rig.model.as_str(), rig.joint.as_str(), rig.clip.as_str()) != (model, joint, clip) {
                return Err(format!(
                    "invalid rig {} / {} / {} (expected {model} {joint} {clip})",
                    rig.model, rig.joint, rig.clip
                ));
            }
        }
        Ok(())
    }
}

impl Garden {
    fn validate(&self, stone: &Heartstone) -> Result<(), String> {
        if self.schema != 1 {
            return Err(format!("unsupported schema {}", self.schema));
        }
        if self.ability != stone.id
            || self.rescue.object != Target::FipsBubble
            || self.rescue.reward != Reward::Fips
            || !stone.targets.iter().any(|r| r.id == self.rescue.object)
        {
            return Err("invalid Heartstone / FipsBubble / Fips reference".into());
        }
        if self.model != "garten/Apfelgarten.glb" || self.anchor != "Apfelholz" {
            return Err(format!(
                "invalid model or anchor {} / {}",
                self.model, self.anchor
            ));
        }
        let camera = Vec3::from(self.camera);
        if !camera.is_finite() || camera.distance(garden::GARDEN_VIEW) > 2.0 {
            return Err("invalid camera".into());
        }
        unique(&self.route, |e| e.id)?;
        unique(&self.route, |e| e.grants)?;
        // These are mandatory Rust story transitions, independent of file order.
        use {Reward::*, Step::*};
        let mut earned = vec![];
        for (id, grant) in [
            (RescueFips, Fips),
            (FlyToTree, Landing),
            (Bloom, Blossoms),
            (MeetLuna, Luna),
            (Settle, Home),
            (OpenGate, Gate),
            (Cross, Clearing),
        ] {
            let step = self
                .route
                .iter()
                .find(|e| e.id == id)
                .ok_or_else(|| format!("missing {id:?}"))?;
            if step.grants != grant
                || step.requires.as_slice()
                    != earned.last().map(std::slice::from_ref).unwrap_or_default()
            {
                return Err(format!(
                    "broken route at {id:?}, expected {:?} -> {grant:?}",
                    earned.last()
                ));
            }
            earned.push(grant);
        }
        Ok(())
    }
}

impl Book {
    fn parse(shared: &str, home: &str) -> Result<Self, String> {
        let stone_error = |e: String| format!("{SHARED} [Heartstone] {e}");
        let home_error = |e: String| format!("{HOME} [Garden] {e}");
        let stone: Heartstone = ron::from_str(shared).map_err(|e| stone_error(e.to_string()))?;
        stone.validate().map_err(stone_error)?;
        let garden: Garden = ron::from_str(home).map_err(|e| home_error(e.to_string()))?;
        garden.validate(&stone).map_err(home_error)?;
        let prompt = stone
            .lines
            .iter()
            .find(|l| l.id == garden.prompt)
            .ok_or_else(|| home_error(format!("missing {:?} in {SHARED}", garden.prompt)))?
            .text
            .clone();
        let spawn = match garden.spawn {
            Spawn::ReturnAt => garden::RETURN_AT,
        };
        if !safe_spawn(spawn) {
            return Err(home_error("unsafe ReturnAt".into()));
        }
        let Location::Garden = garden.id;
        Ok(Self {
            stone,
            camera: garden.camera.into(),
            spawn,
            prompt,
        })
    }
    pub fn text(&self, line: Line) -> &str {
        match line {
            Line::BubbleWave => &self.prompt,
            _ => line.text(),
        }
    }
}

fn safe_spawn(at: Vec3) -> bool {
    let [(floor, size), solids @ ..] = garden::GARDEN_SOLIDS else {
        return false;
    };
    at.is_finite()
        && (at.y - floor.y - size.y * 0.5).abs() < 0.05
        && (at.y - garden::floor(at) - 0.01).abs() < 0.005
        && (at.xz() - floor.xz())
            .abs()
            .cmplt(size.xz() * 0.5 - Vec2::splat(0.35))
            .all()
        && solids
            .iter()
            .all(|(p, s)| ((at.xz() - p.xz()).abs() - s.xz() * 0.5).max_element() > 0.35)
}
pub(crate) fn packaged() -> Result<&'static Arc<Book>, &'static str> {
    static CONTENT: OnceLock<Result<Arc<Book>, String>> = OnceLock::new();
    CONTENT
        .get_or_init(|| Book::parse(STONE, GARDEN).map(Arc::new))
        .as_ref()
        .map_err(String::as_str)
}

#[cfg(test)]
mod growth;
