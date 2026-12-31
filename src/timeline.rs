//! Finite parallel tracks. Only fixed simulation advances the scene. The rig,
//! camera, captions and mixer can sample it any number of times without writes.
use crate::{
    Journey, gate, glade, heart, homes,
    luna::{self, Who},
    movement::Goal,
    voice::Line,
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Awakening,
    Luna,
    MoveIn,
    Gate,
    Bear,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Run {
    pub scene: Scene,
    pub start: u64,
    pub voice: Option<(Line, u64)>,
}

#[derive(Clone, Copy)]
enum Motion {
    PairedRig,
    WaitUntil(u64, fn(&mut Journey, u64)),
}
#[derive(Clone, Copy)]
enum Mark {
    Unfold,
    Settle,
    ReleaseHug,
    Open,
    Reveal,
}
#[derive(Clone, Copy)]
enum ReturnControl {
    Wake,
    MeetLuna,
    Stand,
    LeaveGate,
}

struct Plan {
    end: u64,
    motion: Motion,
    camera: fn(&Journey, f32) -> (Vec3, Vec3),
    marks: &'static [(u64, Mark)],
    finish: ReturnControl,
}

impl Scene {
    fn plan(self) -> Plan {
        use Mark::*;
        use Motion::*;
        use ReturnControl::*;
        match self {
            Self::Awakening => Plan {
                end: heart::LENGTH,
                motion: PairedRig,
                camera: |_, t| heart::camera(t * 0.01),
                marks: &[],
                finish: Wake,
            },
            Self::Luna => Plan {
                end: luna::LENGTH,
                motion: WaitUntil(0, Journey::walk_to_luna),
                camera: Journey::meeting_camera,
                marks: &[(luna::CALL, Unfold)],
                finish: MeetLuna,
            },
            Self::MoveIn => Plan {
                end: homes::LENGTH,
                motion: WaitUntil(0, Journey::walk_to_house),
                camera: Journey::house_camera,
                marks: &[(homes::IN, Settle)],
                finish: Stand,
            },
            Self::Gate => Plan {
                end: gate::LENGTH,
                motion: WaitUntil(gate::LET_GO, Journey::walk_to_gate),
                camera: Journey::gate_camera,
                marks: &[(gate::LET_GO, ReleaseHug), (gate::OPEN, Open)],
                finish: LeaveGate,
            },
            Self::Bear => Plan {
                end: glade::LENGTH,
                motion: WaitUntil(0, Journey::walk_to_hill),
                camera: Journey::hill_camera,
                marks: &[(glade::BARE, Reveal)],
                finish: Stand,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cue {
    pub at: u64,
    pub until: u64,
    pub next: u64,
    pub line: Line,
    pub who: Option<Who>,
}

impl Scene {
    /// Reading windows and audible windows differ. In the Luna scene the last
    /// caption remains visible across the pauses between speakers.
    pub(crate) fn cue(self, t: u64) -> Option<Cue> {
        let end = self.plan().end;
        let single = |(at, until, line), who| Cue {
            at,
            until,
            next: end,
            line,
            who,
        };
        let cue = match self {
            Self::Awakening => {
                let i = heart::CUES.iter().rposition(|&(start, _)| start <= t)?;
                let (at, line) = heart::CUES[i];
                let next = heart::CUES.get(i + 1).map_or(end, |c| c.0);
                Cue {
                    at,
                    until: (at + 270).min(next),
                    line,
                    next,
                    who: None,
                }
            }
            Self::Luna | Self::Bear => {
                let words: &[_] = if self == Self::Luna {
                    &luna::WORDS
                } else {
                    &glade::WORDS
                };
                let i = words.iter().rposition(|w| w.0 <= t)?;
                let (at, mut until, who, line) = words[i];
                let next = words.get(i + 1).map_or(end, |w| w.0);
                if self == Self::Luna && i + 1 < words.len() {
                    until = next;
                }
                Cue {
                    at,
                    until,
                    next,
                    line,
                    who: Some(who),
                }
            }
            Self::MoveIn => single(homes::WORDS, Some(Who::Ina)),
            Self::Gate => single(gate::TITLE, None),
        };
        (cue.at..cue.next).contains(&t).then_some(cue)
    }
}

impl Journey {
    pub(crate) fn begin(&mut self, scene: Scene) {
        debug_assert!(self.story.is_none());
        self.story = Some(Run {
            scene,
            start: self.tick,
            voice: None,
        });
    }
    pub(crate) fn elapsed_in(&self, scene: Scene) -> Option<u64> {
        let run = self.story.filter(|r| r.scene == scene)?;
        self.tick.checked_sub(run.start)
    }
    pub(crate) fn story_cue(&self) -> Option<Cue> {
        let run = self.story?;
        let age = self.tick - run.start;
        let cue = run.scene.cue(age)?;
        (age < cue.until
            || run
                .voice
                .is_some_and(|(line, end)| line == cue.line && self.tick < end))
        .then_some(cue)
    }
    pub(crate) fn caption(&self, enabled: bool) -> Option<String> {
        if !enabled {
            return None;
        }
        let cue = self.story_cue()?;
        let text = self.content.text(cue.line);
        Some(match cue.who {
            Some(who) => format!("{}: „{}“", who.name(), text),
            None => text.to_owned(),
        })
    }
    pub(crate) fn story_camera(&self) -> Option<(Vec3, Vec3)> {
        let run = self.story?;
        Some((run.scene.plan().camera)(
            self,
            (self.tick - run.start) as f32,
        ))
    }
    pub(crate) fn direct(&mut self, t: u64) {
        let run = self.story.expect("only an active scene advances");
        debug_assert_eq!(self.tick - run.start, t);
        let plan = run.scene.plan();
        if t >= plan.end {
            match plan.finish {
                ReturnControl::Wake => self.wake(),
                ReturnControl::MeetLuna => self.passage.luna = true,
                ReturnControl::LeaveGate => self.bud.glow = None,
                ReturnControl::Stand => {}
            }
            self.player.speed = 0.;
            self.story = None;
            return;
        }
        for &(at, mark) in plan.marks {
            if at != t {
                continue;
            }
            match mark {
                Mark::Unfold => self.luna.called = Some(self.tick),
                Mark::Settle => {
                    self.passage.home = true;
                    self.homes.moved = Some(self.tick);
                }
                Mark::ReleaseHug => self.goal = Goal::Follow,
                Mark::Open => {
                    self.passage.gate = true;
                    self.bud.opened = Some(self.tick);
                }
                Mark::Reveal => {
                    self.passage.bear = true;
                    self.clearing.bared = Some(self.tick);
                }
            }
        }
        if let Motion::WaitUntil(from, motion) = plan.motion
            && t >= from
        {
            motion(self, t);
        }
    }
}
