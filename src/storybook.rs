//! Read-only entry for the future storybook. The player owns a separate stage,
//! has no profile writer, and never enters gameplay after the final frame.
pub use crate::timeline::Scene;
use crate::{Journey, Profiles, location::Route, portal, settings::Progress};
use bevy::prelude::*;

/// A chapter is obtained through the active profile, never a caller-supplied flag.
pub struct Chapter(Scene);
impl Profiles {
    pub(crate) fn chapter(&self, scene: Scene) -> Option<Chapter> {
        let flags = self.islands[self.active];
        let seen = self.progress[self.active] == Progress::Awake
            && match scene {
                Scene::Awakening => true,
                Scene::Luna => flags.luna,
                Scene::MoveIn => flags.home,
                Scene::Gate => flags.gate,
                Scene::Bear => flags.bear,
            };
        seen.then_some(Chapter(scene))
    }
}

pub struct Replay {
    stage: Journey,
}

impl Chapter {
    pub fn open(&self) -> Replay {
        let scene = self.0;
        let mut stage = Journey::checkpoint(scene != Scene::Awakening);
        stage.tick = 2000;
        if scene != Scene::Awakening {
            stage.passage.route = Route::Island;
            stage.passage.bloomed = true;
            stage.passage.luna = scene != Scene::Luna;
            stage.passage.home = matches!(scene, Scene::Gate | Scene::Bear);
            stage.passage.gate = scene == Scene::Bear;
            stage.lumies.saved = 1;
        }
        match scene {
            Scene::Awakening => stage.start_scene(),
            Scene::Luna => {
                stage.player.feet = portal::CENTER + vec3(0., 0.01, 0.05);
                stage.player.previous = stage.player.feet;
                stage.heart.companion = stage.player.feet + vec3(0.88, 0.58, 0.);
                stage.stage_meeting(0);
            }
            Scene::MoveIn => stage.stage_house(0),
            Scene::Gate => stage.stage_gate(0),
            Scene::Bear => stage.stage_hill(0),
        }
        debug_assert_eq!(stage.elapsed_in(scene), Some(0));
        Replay { stage }
    }
}

impl Replay {
    pub fn camera(&self) -> Option<(Vec3, Vec3)> {
        self.stage.story_camera()
    }
    pub fn caption(&self, enabled: bool) -> Option<String> {
        self.stage.caption(enabled)
    }

    /// The caller advances only while playing. No input or rewards are sampled.
    pub fn advance(&mut self) -> bool {
        if self.stage.story.is_some() {
            self.stage.story_tick();
        }
        self.stage.story.is_some()
    }
    pub fn skip(&mut self) {
        while self.advance() {}
    }
}

impl Journey {
    pub(crate) fn skippable(&self, profiles: &Profiles) -> bool {
        self.story
            .is_some_and(|run| profiles.chapter(run.scene).is_some())
            && !self.access.hold
    }

    pub(crate) fn skip_story(&mut self, profiles: &Profiles) -> bool {
        if !self.skippable(profiles) {
            return false;
        }
        while self.story.is_some() {
            self.story_tick();
        }
        true
    }
}
