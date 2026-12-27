//! Optional DualSense orbit. The authored camera stays in control until the stick moves.
use crate::{
    Journey, garden,
    movement::{BED, DEN, EDGE, Goal, TENT},
};
use bevy::{
    prelude::*,
    shape::{Aabb3d, RayCast3d},
};
use std::f32::consts::{PI, TAU};

#[derive(Default)]
pub struct Look {
    yaw: f32,
    tilt: f32,
    returning: bool,
}

impl Look {
    fn step(&mut self, stick: Vec2, center: bool, dt: f32, tight: bool) {
        if center {
            self.returning = true;
        } else if stick != Vec2::ZERO {
            self.returning = false;
        }
        if self.returning {
            // Return along the shorter arc, even after several full turns.
            let angles = vec2(self.yaw, self.tilt).move_towards(Vec2::ZERO, dt * 5.);
            self.yaw = angles.x;
            self.tilt = angles.y;
            self.returning = angles != Vec2::ZERO;
        } else {
            if stick.x != 0. {
                self.yaw = (self.yaw - stick.x * dt * 2.4 + PI).rem_euclid(TAU) - PI;
            }
            self.tilt = (self.tilt - stick.y * dt * 1.45).clamp(-0.61, 0.66);
        }
        if tight {
            // Stay on the open side of the tent and the den.
            self.yaw = self.yaw.clamp(-0.46, 0.46);
            self.tilt = self.tilt.clamp(-0.18, 0.20);
        }
    }

    fn direction(&self, axis: Vec2) -> Vec2 {
        // Screen up is -Z in the original view. Pitch must never slow a walk.
        (Quat::from_rotation_y(self.yaw) * vec3(axis.x, 0., axis.y)).xz()
    }
}

impl Journey {
    pub fn steer(&mut self, axis: Vec2, stick: Vec2, center: bool, dt: f32) -> Vec2 {
        if self.guided_view() {
            self.look = default();
        } else {
            self.look
                .step(stick, center, dt, self.crawling() || self.inside());
        }
        self.look.direction(axis)
    }

    fn guided_view(&self) -> bool {
        self.scene().is_some()
            || self.travel_time().is_some()
            || self.riding().is_some()
            || self.goal == Goal::Hug
    }

    pub fn orbit(&self, pos: Vec3, focus: Vec3, offset: Vec3) -> (Vec3, Vec3) {
        if self.guided_view() || (self.look.yaw == 0. && self.look.tilt == 0.) {
            return (focus, offset);
        }
        let tight = self.crawling() || self.inside();
        let blend = (vec2(self.look.yaw, self.look.tilt).length() / 0.45).min(1.);
        let focus = if tight {
            focus
        } else {
            focus.lerp(pos + Vec3::Y * 0.86, blend)
        };
        let elevation = (offset.y.atan2(offset.z) + self.look.tilt).clamp(-0.07, 1.27);
        let back =
            Quat::from_rotation_y(self.look.yaw) * Quat::from_rotation_x(-elevation) * Vec3::Z;
        let reach = offset.length();
        let mut radius = reach.lerp(reach.min(if self.outside() { 8.5 } else { 6.4 }), blend);
        // The bedroom walls and furniture are decorative Blender geometry, so
        // a physics ray against the walkable surfaces would miss them.
        let ray = RayCast3d::new(focus, Dir3::new_unchecked(back), radius);
        let mut avoid = |center, half| {
            if let Some(hit) = ray.aabb_intersection_at(&Aabb3d::new(center, half))
                && hit > 0.
            {
                radius = radius.min((hit - 0.28).max(0.65));
            }
        };
        if !self.outside() {
            for x in [-7., 7.] {
                avoid(vec3(x, 4., 0.), vec3(0.65, 5., 4.55));
            }
            avoid(vec3(0., 4., -4.55), vec3(7.6, 5., 0.18));
            if !self.crawling() {
                avoid(
                    vec3(DEN, BED * 0.5, EDGE - 1.2),
                    vec3(2.3, BED * 0.5 + 0.27, 1.2),
                );
            }
            if !self.inside() {
                avoid(TENT + Vec3::Y * 1.48, vec3(1.55, 1.48, 1.55));
            }
        } else {
            let tree = if self.passage.island {
                crate::portal::TREE
            } else {
                garden::TREE
            };
            avoid(tree + Vec3::Y * 2.5, vec3(0.96, 2.5, 0.96));
        }
        (focus, back * radius)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn released_stick_holds_view_and_r3_takes_short_arc() {
        let mut look = Look::default();
        look.step(Vec2::X, false, (TAU + PI * 0.5) / 2.4, false);
        look.step(Vec2::ZERO, false, 1., false);
        assert!(look.direction(Vec2::NEG_Y).distance(Vec2::X) < 0.001);
        look.step(Vec2::ZERO, true, 0.15, false);
        assert!(look.yaw < 0. && look.yaw > -1.);
        look.step(Vec2::ZERO, false, 0.2, false);
        assert_eq!(look.direction(Vec2::NEG_Y), Vec2::NEG_Y);
    }

    #[test]
    fn orbit_respects_walls_and_story_views() {
        let mut game = Journey::default();
        let offset = vec3(0., 5., 7.);
        let focus = game.feet;
        assert_eq!(game.orbit(focus, focus, offset), (focus, offset));
        game.steer(Vec2::ZERO, Vec2::X, false, PI / 2.4);
        let (target, arm) = game.orbit(focus, focus, offset);
        assert!(arm.z < 0. && (target + arm).z > -4.4);
        game.goal = Goal::Hug;
        assert_eq!(game.steer(Vec2::X, Vec2::X, false, 0.01), Vec2::X);
        assert_eq!(game.orbit(focus, focus, offset), (focus, offset));
    }
}
