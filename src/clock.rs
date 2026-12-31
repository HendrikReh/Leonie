//! The virtual clock drives fixed ticks. A single sample supplies world rendering.
//! Real time stays available to interface, loading, mixing and diagnostics.
use crate::Menu;
use bevy::prelude::*;

pub(crate) const HZ: f64 = 100.;

pub(crate) struct Clocks;
impl Plugin for Clocks {
    fn build(&self, app: &mut App) {
        use bevy::app::RunFixedMainLoopSystems::{AfterFixedMainLoop, BeforeFixedMainLoop};
        app.insert_resource(Time::<Fixed>::from_hz(HZ))
            .init_resource::<Frame>()
            .add_systems(
                RunFixedMainLoop,
                (
                    pause_clock.in_set(BeforeFixedMainLoop),
                    sample.in_set(AfterFixedMainLoop),
                ),
            );
    }
}

// First has already advanced virtual time when input opens the menu. Discard
// that frame's delta before Bevy adds it to the fixed-step remainder.
fn pause_clock(menu: Res<Menu>, mut clock: ResMut<Time<Virtual>>) {
    if menu.paused() {
        clock.pause();
        clock.advance_by(std::time::Duration::ZERO);
    } else if clock.is_paused() {
        clock.unpause();
    }
}

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frame {
    fraction: f32,
    delta: f32,
    title: bool,
}

impl Frame {
    pub fn fraction(&self) -> f32 {
        self.fraction
    }
    pub fn delta_secs(&self) -> f32 {
        self.delta
    }
    pub fn seconds(&self, tick: u64) -> f32 {
        (tick as f32 + self.fraction) * (1. / HZ as f32)
    }

    /// The title has a separate performance. Story actors stay at their tick pose there.
    pub fn story_fraction(&self) -> f32 {
        if self.title { 0. } else { self.fraction }
    }
}

fn sample(
    menu: Res<Menu>,
    fixed: Res<Time<Fixed>>,
    clock: Res<Time<Virtual>>,
    mut frame: ResMut<Frame>,
) {
    if menu.paused() {
        frame.delta = 0.;
        return;
    }
    *frame = Frame {
        fraction: fixed.overstep_fraction(),
        delta: clock.delta_secs(),
        title: menu.at_title(),
    };
}
