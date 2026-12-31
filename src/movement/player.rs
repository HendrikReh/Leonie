//! Locomotion state lives for one journey. Cross-feature transitions stay in Journey.
use super::{Bounce, Jumps, Ride, SPAWN};
use bevy::math::Vec3;

pub(crate) struct Player {
    pub previous: Vec3,
    pub feet: Vec3,
    pub yaw: f32,
    pub step: f32,
    pub speed: f32,
    pub grounded: bool,
    pub jumps: Jumps,
    pub bounce: Bounce,
    pub(super) ride: Option<Ride>,
    pub(super) velocity: Vec3,
    /// Ticks without ground under the feet, and ticks of standing on the slide
    pub(super) air: u16,
    pub(super) still: u8,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            feet: SPAWN,
            previous: SPAWN,
            yaw: 0.,
            step: 0.,
            speed: 0.,
            grounded: true,
            jumps: Default::default(),
            bounce: Default::default(),
            ride: None,
            velocity: Vec3::ZERO,
            air: 0,
            still: 0,
        }
    }
}

impl Player {
    pub fn vertical_speed(&self) -> f32 {
        self.velocity.y
    }

    pub(super) fn leap(&mut self, velocity: Vec3) {
        self.velocity = velocity;
        self.jumps.clear();
        self.grounded = false;
        self.air = 7;
        if velocity.x.abs() > 1. {
            self.yaw = std::f32::consts::FRAC_PI_2 * velocity.x.signum();
        }
    }

    pub(super) fn halt(&mut self) {
        self.velocity = Vec3::ZERO;
        self.speed = 0.;
        self.jumps.clear();
    }
}
