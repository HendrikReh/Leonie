//! The story clock is the fixed simulation clock. Pausing freezes both actors,
//! the dialogue and the flower effects, regardless of the rendering frame rate.
use crate::{
    Journey, garden,
    movement::{DEN, EDGE, Goal},
    play::Toy,
    voice::Line,
};
use bevy::prelude::*;

pub const LENGTH: u64 = 4650;
pub const PLACE: Vec3 = garden::at(-0.74, 0.01, -1.62);
pub const WRIST: Vec3 = Vec3::new(0.165, 0.686, 0.233);
pub const CUES: &[(u64, Line)] = &[
    (130, Line::Glow),
    (620, Line::Within),
    (1210, Line::Stir),
    (1560, Line::Listen),
    (1990, Line::Sneeze),
    (2330, Line::Name),
    (2540, Line::Really),
    (2840, Line::Talk),
    (3190, Line::Wish),
    (3550, Line::Hold),
    (3910, Line::Love),
    (4180, Line::LoveToo),
];
pub fn ease(t: f32, a: f32, b: f32) -> f32 {
    let f = ((t - a) / (b - a)).clamp(0., 1.);
    f * f * (3. - 2. * f)
}
#[derive(Default)]
pub struct Heart {
    pub woke_at: u64,
    pub release: Option<u64>,
    pub pulse: Option<crate::content::Pulse>,
    pub companion: Vec3,
    pub step: f32,
    pub air_used: bool,
    pub glide: bool,
}
impl Journey {
    pub fn scene(&self) -> Option<u64> {
        self.elapsed_in(crate::timeline::Scene::Awakening)
    }
    pub fn awake(&self) -> bool {
        self.friends.awake
    }
    /// Leonie gets her witch clothes with Ina's first hug and wears them from then
    /// on, in the den as well. The hat lets her glide: without it she falls like
    /// anybody else.
    pub fn wears_hat(&self) -> bool {
        self.awake()
    }
    pub fn scene_line(&self) -> Option<Line> {
        self.scene()?;
        self.story_cue().map(|cue| cue.line)
    }
    pub fn start_scene(&mut self) {
        if self.awake()
            || self.scene().is_some()
            || !self.outside()
            || !self.garden.complete(self.tick)
        {
            return;
        }
        self.friends.pickup(Toy::Ina);
        self.begin(crate::timeline::Scene::Awakening);
        self.goal = Goal::Follow;
        self.player.feet = PLACE;
        self.player.previous = PLACE;
        self.player.yaw = 0.76;
        self.player.speed = 0.;
        self.player.grounded = true;
    }
    pub fn wake(&mut self) {
        self.heart.release = self.scene().map(|_| self.tick);
        self.story = None;
        self.heart.woke_at = self.tick;
        self.friends.held = None;
        self.friends.placed[Toy::Ina as usize] = None;
        self.friends.awake = true;
        self.heart.companion = PLACE + Vec3::new(0.91, 0.58, 0.17);
        self.goal = Goal::Follow;
        self.cast(false);
    }
    pub fn checkpoint(awake: bool) -> Self {
        let mut game = Self {
            tick: 300,
            ..default()
        };
        game.garden.lit = [Some(0); 3];
        game.garden.found_tree = true;
        game.guide = Some((0, PLACE));
        game.player.feet = PLACE;
        game.player.previous = PLACE;
        game.goal = Goal::Follow;
        if awake {
            game.wake();
            game.heart.pulse = None;
        } else {
            game.friends.pickup(Toy::Ina);
        }
        game
    }
    pub fn cast(&mut self, charged: bool) -> crate::content::Pulse {
        let wave = self
            .content
            .stone
            .pulse(charged, self.tick, self.player.feet);
        if self.awake() {
            self.heart.pulse = Some(wave);
        }
        wave
    }
    /// Awake Ina's place in the den while Leonie has something on her back. The
    /// long bricks need the room where Ina is otherwise, so she comes after them.
    /// Where a wall is in the way she goes beside Leonie or ahead of her.
    fn behind_the_load(&self) -> Vec3 {
        let facing = Quat::from_rotation_y(self.player.yaw);
        let places = [
            (0.45, -0.76),
            (-0.45, -0.76),
            (0.86, 0.3),
            (-0.86, 0.3),
            (0.6, 0.75),
            (-0.6, 0.75),
        ];
        let mut places = places.map(|(x, z)| facing * vec3(x, 0., z)).into_iter();
        let first = places.clone().next().unwrap_or_default();
        places
            .find(|way| {
                let p = (self.player.feet + way).xz();
                if p.y < EDGE - 0.2 {
                    (-5.85..-1.85).contains(&p.x) && p.y > -3.95
                } else {
                    (p.x - DEN).abs() < 0.73
                }
            })
            .unwrap_or(first)
    }
    pub fn follow(&mut self) {
        self.follow_with(&crate::intent::Intent::Automatic);
    }
    pub(crate) fn follow_with(&mut self, intent: &crate::intent::Intent) {
        if !self.awake() {
            return;
        }
        if self.passage.start().is_some() {
            self.heart.companion = self.player.feet + vec3(0.94, 0.61, 0.06);
            return;
        }
        if self.in_round() {
            return; // The game leads her.
        }
        if let Some(p) = self.ina_passes() {
            self.heart.step += (p - self.heart.companion).length().min(0.1) * 4.6;
            self.heart.companion = p;
            return;
        }
        if let Some(seat) = self.ina_in_foam() {
            // Over the edge of the tub and into the foam beside her
            let was = self.heart.companion;
            let next = was.xz() + (seat - was.xz()).clamp_length_max(0.036);
            let high = crate::bath::rise(next).max(crate::bath::SEAT) + 0.58;
            let y = was.y + (high - was.y).clamp(-0.05, 0.07);
            self.heart.companion = vec3(next.x, y, next.y);
            self.heart.step += next.distance(was.xz()) * 4.6;
            return;
        }
        if let Some((place, _)) = self.ina_waits() {
            let way = vec3(place.x, 0.59, place.y) - self.heart.companion;
            let step = way.clamp_length_max(0.045);
            self.heart.companion += step;
            self.heart.step += step.length() * 4.6;
            return;
        }
        if let Some((goal, _)) = self.ina_meets() {
            let way = (goal - self.heart.companion) * 0.055;
            let step = way.clamp_length_max(0.062);
            self.heart.companion += step;
            self.heart.step += step.length() * 4.6;
            return;
        }
        if let Some((p, _, _)) = self.performance() {
            self.heart.companion = p;
            return;
        }
        if let Some((p, _)) = self.ina_seat() {
            // In a hop onto the seat, then she moves with it.
            let way = p - self.heart.companion;
            let near = way.length();
            self.heart.companion = if near < 0.16 || near > 14. {
                p
            } else {
                self.heart.companion + way.clamp_length_max(0.085)
            };
            self.heart.step += near.min(0.085) * 4.6;
            return;
        }
        let delta = self.player.feet - self.heart.companion;
        let mut target = self.player.feet + Vec3::Y * 0.58;
        let gap = delta.xz().length();
        let turned = Quat::from_rotation_y(self.look.bearing());
        if self.goal == Goal::Hug && self.friends.held.is_none() {
            target += turned * Vec3::new(0.17, 0.11, 0.41);
        } else if self.crawling() && self.loaded() {
            target += self.behind_the_load();
        } else if self.riding().is_some() || self.crawling() {
            target += Quat::from_rotation_y(self.player.yaw) * Vec3::new(0.27, 0.17, -0.36);
        } else {
            // Come back into view when Leonie stops, including after a cuddle.
            if self.player.speed < 0.1 && self.player.grounded {
                let left = if self.on_bed() {
                    self.player.feet.x > -2.72
                } else if self.passage.island() {
                    // On the blossoms the way on stays free.
                    self.climb.on.is_some() || self.player.feet.x > crate::portal::CENTER.x + 4.4
                } else if self.passage.glade() {
                    self.player.feet.x > crate::glade::CENTER.x + 4.4
                } else if self.in_home() {
                    !self.home.contains(self.player.feet.xz() + Vec2::X * 0.88)
                } else if self.outside() {
                    let x = self.player.feet.x - garden::X;
                    (8. ..11.6).contains(&x) || x > 20.
                } else {
                    self.player.feet.x > 5.
                };
                target += turned * Vec3::new(if left { -0.88 } else { 0.88 }, 0., 0.08);
            } else {
                let away = (-delta.xz()).try_normalize().unwrap_or(Vec2::X);
                target += Vec3::new(away.x, 0., away.y) * gap.clamp(0.72, 1.08);
            }
            // Free steering shares the existing constraints and the same
            // step speed. Scripted positions and distant reunion win.
            if let crate::intent::Intent::Directed(input) = intent
                && gap <= 4.5
                && !self.on_stage()
                && self.led().is_none()
                && !self.in_tunnel()
            {
                let steer = self.look.on_screen(input.direction.clamp_length_max(1.));
                let offset = (-delta.xz() + steer * 0.072).clamp_length_max(4.);
                target = self.player.feet + vec3(offset.x, 0.58, offset.y);
            }
            if self.on_bed() {
                target.x = target.x.clamp(-5.84, -1.87);
                target.z = target.z.clamp(-3.88, -2.14);
            } else if self.passage.island() {
                target = crate::portal::island_floor(target);
            } else if self.passage.glade() {
                target = crate::glade::around(target);
            } else if self.outside() {
                let east = if self.at_playground() { 21.9 } else { 9. };
                target.x = target.x.clamp(garden::X - 9., garden::X + east);
                target.z = target.z.clamp(garden::Z - 4.65, garden::Z + 7.82);
                target.y = target.y.max(0.58 + garden::floor(target));
            } else if self.in_home() {
                target = self.home.constrain(self.player.feet, target);
            }
        }
        if let Some(p) = self.beckon() {
            target = p;
        }
        let offset = target - self.heart.companion;
        if gap > 10. {
            self.heart.companion = target;
        } else {
            let step = offset.clamp_length_max(if self.goal == Goal::Hug { 0.11 } else { 0.072 });
            self.heart.companion += step;
            // Nobody walks through the tub.
            if self.in_home() && crate::bath::over(self.heart.companion.xz(), 0.25) {
                let edge = crate::bath::FOAM + 0.62;
                let y = &mut self.heart.companion.y;
                *y = (*y + 0.06).min(edge).max(*y);
            }
            self.heart.step += step.length() * 4.6;
        }
    }
}

// Camera and actors share the same landmarks and clock. Each transition is
// eased from a held pose to make space for the German lines and the sneeze.
pub fn camera(s: f32) -> (Vec3, Vec3) {
    let close = ease(s, 9., 13.7) - ease(s, 21.3, 25.5);
    let hug = ease(s, 34., 38.9) - ease(s, 43.6, 46.5);
    let wide = 1. - ease(s, 5., 9.) + ease(s, 44., 46.5);
    let focus = PLACE
        + vec3(0.47, 0.72 + 0.32 * wide, 0.086)
            .lerp(vec3(1.132, 0.59, 0.086), close)
            .lerp(vec3(0.125, 0.84, 0.086), hug);
    (
        focus,
        vec3(
            -0.08,
            0.29 + 0.41 * wide - 0.16 * close - 0.17 * hug,
            2.25 + 1.6 * wide - 1.11 * close - 0.60 * hug,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_solved_tree_can_wake_one_ina() {
        let mut j = Journey::default();
        j.start_scene();
        assert_eq!(j.scene(), None);
        j = Journey::checkpoint(false);
        j.player.feet = garden::STONE.with_y(0.01);
        j.friends.held = None;
        j.friends.placed[Toy::Ina as usize] = Some(garden::GATE);
        j.start_scene();
        assert_eq!(j.scene(), Some(0));
        assert!(j.friends.placed[Toy::Ina as usize].is_none());
        for &(t, line) in CUES {
            j.tick = 300 + t;
            assert_eq!(j.scene_line(), Some(line));
        }
        j.wake();
        j.start_scene();
        assert_eq!(j.scene(), None);
        assert!(j.awake());
        assert_ne!(j.friends.choice(crate::movement::TENT), Some(Toy::Ina));
        j.player.feet = crate::movement::TENT;
        j.follow();
        assert!(j.heart.companion.distance(j.player.feet) < 1.5);
    }
}
