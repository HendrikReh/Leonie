//! The IDs belong to the save format, independent of labels and menu order.
use super::{Aids, Preferences, Profiles, Progress};
use crate::{bricks, playground::sand, portal::IslandSave};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Id {
    #[serde(rename = "p01")]
    First,
    #[serde(rename = "p02")]
    Second,
    #[serde(rename = "global")]
    Global,
}

pub(super) const IDS: [Id; 3] = [Id::First, Id::Second, Id::Global];
impl Id {
    pub fn name(self) -> &'static str {
        match self {
            Self::First => "p01",
            Self::Second => "p02",
            Self::Global => "global",
        }
    }
    pub fn slot(self) -> usize {
        match self {
            Self::First => 0,
            Self::Second => 1,
            Self::Global => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Data {
    Global {
        active: Id,
    },
    Player {
        aids: Aids,
        preferences: Preferences,
        checkpoint: Progress,
        hearts: u8,
        rescues: u8,
        island: IslandSave,
        bricks: Option<bricks::Save>,
        sand: sand::Save,
    },
}

impl Data {
    pub(super) fn version(&self) -> u32 {
        if matches!(self, Self::Player{preferences,..} if !preferences.bindings.is_default()) {
            3
        } else {
            2
        }
    }
}
impl Profiles {
    pub(super) fn snapshot(&self, id: Id) -> Data {
        if id == Id::Global {
            return Data::Global {
                active: IDS[self.active],
            };
        }
        let i = id.slot();
        Data::Player {
            aids: self.slots[i],
            preferences: self.preferences[i],
            checkpoint: self.progress[i],
            hearts: self.hearts[i],
            rescues: self.lumies[i],
            island: self.islands[i],
            bricks: self.bricks[i].clone(),
            sand: self.sand[i].clone(),
        }
    }

    pub(super) fn install(&mut self, id: Id, data: Data) {
        match data {
            Data::Global { active } => self.active = active.slot(),
            Data::Player {
                aids,
                preferences,
                checkpoint,
                hearts,
                rescues,
                island,
                bricks,
                sand,
            } => {
                let i = id.slot();
                self.slots[i] = aids;
                self.preferences[i] = preferences;
                self.progress[i] = checkpoint;
                self.hearts[i] = hearts;
                self.lumies[i] = rescues;
                self.islands[i] = island;
                self.bricks[i] = bricks;
                self.sand[i] = sand;
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    pub version: u32,
    pub id: Id,
    pub revision: u64,
    pub data: Data,
}
impl Record {
    pub fn initial(id: Id, profiles: &Profiles) -> Self {
        let data = profiles.snapshot(id);
        Self {
            version: data.version(),
            id,
            revision: 1,
            data,
        }
    }
    pub fn valid_for(&self, id: Id) -> bool {
        self.version == self.data.version()
            && self.id == id
            && self.revision > 0
            && match &self.data {
                Data::Global { active } => id == Id::Global && *active != Id::Global,
                Data::Player { preferences, .. } => {
                    id != Id::Global && preferences.bindings.valid()
                }
            }
    }
}

use super::storage::Problem;
impl Record {
    pub fn parse(id: Id, bytes: &[u8]) -> Result<Self, Problem> {
        let json: serde_json::Value =
            serde_json::from_slice(bytes).map_err(|_| Problem::Damaged)?;
        match json.get("version") {
            Some(v) if v == 2 || v == 3 => {}
            Some(_) => return Err(Problem::Unsupported),
            None => return Err(Problem::Damaged),
        }
        let record: Self = serde_json::from_slice(bytes).map_err(|_| Problem::Damaged)?;
        let normalized: serde_json::Value =
            serde_json::from_slice(&record.encode()?).map_err(|_| Problem::Damaged)?;
        if !same_fields(&json, &normalized) {
            return Err(Problem::Damaged);
        }
        if !record.valid_for(id) {
            return Err(Problem::Damaged);
        }
        Ok(record)
    }
    pub fn encode(&self) -> Result<Vec<u8>, Problem> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|_| Problem::Damaged)?;
        let check: Self = serde_json::from_slice(&bytes).map_err(|_| Problem::Damaged)?;
        if !check.valid_for(self.id) {
            return Err(Problem::Damaged);
        }
        Ok(bytes)
    }
}

// V1 intentionally supplies defaults. V2 and V3 require every field, including
// nullable bricks and all nested fields. Float formatting may differ.
fn same_fields(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value::*;
    match (a, b) {
        (Object(left), Object(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .all(|(key, v)| right.get(key).is_some_and(|other| same_fields(v, other)))
        }
        (Array(left), Array(right)) => {
            left.len() == right.len() && left.iter().zip(right).all(|(l, r)| same_fields(l, r))
        }
        (Number(_), Number(_)) => true,
        _ => a == b,
    }
}
