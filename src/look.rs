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
    /// The camera around the Heart Tree and how close it is, see climb.rs
    base: f32,
    close: f32,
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

    /// Steps on the ground to the side and towards the viewer
    pub fn on_screen(&self, axis: Vec2) -> Vec2 {
        // Screen up is -Z in the original view. Pitch must never slow a walk.
        (Quat::from_rotation_y(self.yaw + self.base) * vec3(axis.x, 0., axis.y)).xz()
    }
    /// Direction from the tree to the camera, 0 everywhere else
    pub fn bearing(&self) -> f32 {
        self.base
    }
    pub fn close(&self) -> f32 {
        self.close
    }
    /// Follows her around the tree, along the shorter arc
    fn round_the_tree(&mut self, base: f32, close: f32, dt: f32) {
        let way = (base - self.base + PI).rem_euclid(TAU) - PI;
        let turn = way * (1. - (-7. * dt).exp());
        self.base = (self.base + turn.clamp(-2.8 * dt, 2.8 * dt) + PI).rem_euclid(TAU) - PI;
        self.close += (close - self.close).clamp(-1.1 * dt, 1.1 * dt);
    }
}

/// Crown of the apple tree above its foot: middle and half size
const CROWN: (Vec3, Vec3) = (vec3(0., 4.4, -0.28), vec3(4., 1.75, 1.9));
/// Just before the gutter of the house
const EAVES: f32 = crate::home::FRONT - 1.2;

impl Journey {
    #[cfg(any(test, feature = "playtest"))]
    pub fn turn_view(&mut self, yaw: f32, tilt: f32) {
        (self.look.yaw, self.look.tilt) = (yaw, tilt);
    }

    /// In another place she looks straight ahead again.
    pub(crate) fn face_ahead(&mut self) {
        let (base, close) = if self.passage.island() {
            self.island_view()
        } else {
            (0., 0.)
        };
        self.look = Look {
            base,
            close,
            ..default()
        };
    }

    pub fn steer(&mut self, axis: Vec2, stick: Vec2, center: bool, dt: f32) -> Vec2 {
        if self.passage.island() {
            let (base, close) = self.island_view();
            self.look.round_the_tree(base, close, dt);
        } else {
            (self.look.base, self.look.close) = (self.hug_turn(), 0.);
        }
        if self.guided_view() {
            self.look = Look {
                base: self.look.base,
                close: self.look.close,
                ..default()
            };
        } else {
            self.look
                .step(stick, center, dt, self.crawling() || self.inside());
        }
        self.look.on_screen(axis)
    }

    fn guided_view(&self) -> bool {
        self.scene().is_some()
            || self.travel_time().is_some()
            || self.riding().is_some() && self.play_squat().is_none()
            || self.goal == Goal::Hug
            || self.led().is_some()
    }

    pub fn orbit(&self, pos: Vec3, focus: Vec3, offset: Vec3) -> (Vec3, Vec3) {
        if self.guided_view() || (self.look.yaw == 0. && self.look.tilt == 0.) {
            // The scenes at the tree have their own pictures.
            let base = if self.acting() { 0. } else { self.look.base };
            return (focus, Quat::from_rotation_y(base) * offset);
        }
        let tight = self.crawling() || self.inside();
        let blend = (vec2(self.look.yaw, self.look.tilt).length() / 0.45).min(1.);
        let focus = if tight {
            focus
        } else {
            focus.lerp(pos + Vec3::Y * 0.86, blend)
        };
        let elevation = (offset.y.atan2(offset.z) + self.look.tilt).clamp(-0.07, 1.27);
        let back = Quat::from_rotation_y(self.look.yaw + self.look.base)
            * Quat::from_rotation_x(-elevation)
            * Vec3::Z;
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
        if self.in_home() {
            // Walls in the way sink into the floor, see room/home.rs.
        } else if !self.outside() {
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
        } else if self.passage.glade() {
            use crate::glade::{CENTER, HILL};
            avoid(HILL + Vec3::Y * 0.8, vec3(2.4, 0.8, 1.6));
            // Between the clearing and the trunks of the wood
            let (at, way) = ((focus - CENTER).xz(), back.xz());
            let ahead = at.dot(way) / way.length_squared().max(1e-4);
            let room = (8.4_f32.powi(2) - at.length_squared()) / way.length_squared().max(1e-4);
            let edge = (ahead * ahead + room).max(0.).sqrt() - ahead;
            radius = radius.min(radius.lerp(edge.max(0.65), blend));
        } else {
            let tree = if self.passage.island() {
                crate::portal::TREE
            } else {
                garden::TREE
            };
            avoid(tree + Vec3::Y * 2.5, vec3(0.96, 2.5, 0.96));
            if self.passage.island() {
                let (center, half) = crate::portal::CROWN;
                avoid(center, half);
                let nest = crate::climb::perch(crate::climb::TOP);
                avoid(nest.at, vec3(nest.size, 0.2, nest.size));
            } else {
                // The crown is wide and flat, inside it there are only leaves.
                avoid(garden::TREE + CROWN.0, CROWN.1);
                avoid(garden::SHED + Vec3::Y * 1.7, vec3(1.9, 1.7, 1.7));
                avoid(
                    crate::playground::TOWER + Vec3::Y * 0.9,
                    vec3(1.25, 0.9, 1.05),
                );
                avoid(
                    crate::playground::TOWER + Vec3::Y * 4.7,
                    vec3(1.5, 0.7, 1.3),
                );
            }
        }
        let mut arm = back * radius;
        if self.outside() && !self.away() && !self.in_tunnel() {
            // A camera just behind the front would show an empty corner of the
            // house. It stays before the eaves until it has to go far inside.
            let deep = (focus + arm).z - EAVES;
            if deep > 0. {
                let f = ((deep - 2.3) / 1.5).clamp(0., 1.);
                arm.z -= deep * (1. - f * f * (3. - 2. * f)) * blend;
            }
        }
        (focus, arm)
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
        assert!(look.on_screen(Vec2::NEG_Y).distance(Vec2::X) < 0.001);
        look.step(Vec2::ZERO, true, 0.15, false);
        assert!(look.yaw < 0. && look.yaw > -1.);
        look.step(Vec2::ZERO, false, 0.2, false);
        assert_eq!(look.on_screen(Vec2::NEG_Y), Vec2::NEG_Y);
    }

    #[test]
    fn garden_camera_stays_out_of_leaves_and_walls() {
        let mut game = Journey::checkpoint(true);
        let crown = Aabb3d::new(garden::TREE + CROWN.0, CROWN.1);
        let offset = vec3(0., 5., 7.);
        for x in -8..=8 {
            for z in -4..=6 {
                let feet = garden::at(x as f32, 0.01, z as f32);
                for turn in 1..24 {
                    game.player.feet = feet;
                    game.look.yaw = turn as f32 * TAU / 24.;
                    let (focus, arm) = game.orbit(feet, feet + Vec3::Y, offset);
                    let eye = focus + arm;
                    assert!(
                        crown.closest_point(eye).distance(eye.into()) > 0.,
                        "{feet} {turn}: {eye}"
                    );
                    // Seen along the front the house keeps its walls.
                    if (5..=19).contains(&turn) {
                        assert!(eye.z < crate::home::FRONT - 0.95, "{feet} {turn}: {eye}");
                    }
                }
            }
        }
    }

    #[test]
    fn orbit_respects_walls_and_story_views() {
        let mut game = Journey::default();
        let offset = vec3(0., 5., 7.);
        let focus = game.player.feet;
        assert_eq!(game.orbit(focus, focus, offset), (focus, offset));
        game.steer(Vec2::ZERO, Vec2::X, false, PI / 2.4);
        let (target, arm) = game.orbit(focus, focus, offset);
        assert!(arm.z < 0. && (target + arm).z > -4.4);
        game.goal = Goal::Hug;
        assert_eq!(game.steer(Vec2::X, Vec2::X, false, 0.01), Vec2::X);
        assert_eq!(game.orbit(focus, focus, offset), (focus, offset));
    }
}
