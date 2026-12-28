//! The garden shares the bedroom's fixed-step player and camera. World-space
//! coordinates keep both entrances and all puzzle positions in the same scene.
use bevy::prelude::*;

pub const X: f32 = -6.6;
pub const Z: f32 = crate::home::FRONT - 8.;
pub const ORIGIN: Vec3 = at(0., 0., 0.);
pub fn outdoors(p: Vec3) -> bool {
    p.z < crate::home::FRONT || p.x > 20.
}
pub const GATE: Vec3 = at(crate::movement::EXIT.x - X, 0., 7.);
pub const TREE: Vec3 = at(0., 0., -4.3);
pub const STONE: Vec3 = at(0., 1.05, -2.95);
pub const CAPS: [Vec3; 3] = [at(0., 0.67, 1.2), at(-3.1, 0.67, -1.7), at(3.1, 0.67, -1.7)];
pub const BUDS: [Vec3; 3] = [
    at(0., 0.46, -2.62),
    at(-1.35, 0.46, -2.74),
    at(1.35, 0.46, -2.74),
];
pub const POND: Vec3 = at(6.6, 0., 0.9);
pub const CARROT: Vec3 = at(-6.5, 0., 0.25);
pub const PICNIC: Vec3 = at(5.1, 0., 5.);
pub const LUNA: Vec3 = at(-4.6, 0., 3.7);
pub const SHED: Vec3 = at(-7.3, 0., -4.9);
pub const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(X + x, y, Z + z)
}
pub fn cap(p: Vec3) -> Option<usize> {
    CAPS.iter()
        .position(|q| q.xz().distance_squared(p.xz()) <= 0.94 * 0.94)
}
pub fn floor(p: Vec3) -> f32 {
    cap(p).map_or_else(|| crate::playground::floor(p), |i| CAPS[i].y)
}
pub fn drop_spot(p: Vec2) -> bool {
    if p.x > X + 9.6 {
        return crate::playground::seat(p);
    }
    (p.x - X).abs() < 8.7
        && (-4.2..6.9).contains(&(p.y - Z))
        && p.distance(TREE.xz()) > 1.55
        && p.distance(SHED.xz()) > 2.25
        && p.distance(GATE.xz()) > 1.6
        && CAPS.iter().all(|q| p.distance(q.xz()) > 1.1)
}

#[derive(Default)]
pub struct Garden {
    pub found_tree: bool,
    pub lit: [Option<u64>; 3],
    pub cat_start: Option<u64>,
    pub carrot_start: Option<u64>,
    pub frog_start: Option<u64>,
    pub picnic_start: Option<u64>,
}
impl Garden {
    pub fn blossoms(&self, tick: u64) -> usize {
        self.lit
            .iter()
            .filter(|t| t.is_some_and(|start| tick >= start + 110))
            .count()
    }
    pub fn complete(&self, tick: u64) -> bool {
        self.blossoms(tick) == CAPS.len()
    }
    pub fn next_target(&self, tick: u64) -> Vec3 {
        if self.complete(tick) {
            return STONE;
        }
        CAPS.iter()
            .enumerate()
            .find(|(i, _)| self.lit[*i].is_none())
            .map_or(STONE, |(_, p)| *p)
    }
    pub fn visit(&mut self, p: Vec3, tick: u64, landed: bool) {
        let near = |q: Vec3, r: f32| p.xz().distance(q.xz()) < r;
        self.found_tree |= near(TREE, 6.8);
        if landed && let Some(i) = cap(p) {
            self.lit[i].get_or_insert(tick);
            self.found_tree = true;
        }
        if near(LUNA, 2.4) {
            self.cat_start.get_or_insert(tick);
        }
        for (q, r, t) in [
            (POND, 2., &mut self.frog_start),
            (CARROT, 1.9, &mut self.carrot_start),
            (PICNIC, 1.8, &mut self.picnic_start),
        ] {
            if near(q, r) {
                t.get_or_insert(tick);
            } else if t.is_some_and(|start| tick - start > 175) {
                *t = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn side_trips_replay_without_resetting_flowers() {
        let mut g = Garden::default();
        g.visit(CAPS[2], 100, true);
        for (i, p) in [LUNA, CARROT, PICNIC, POND].into_iter().enumerate() {
            g.visit(p, 120 + i as u64, false);
        }
        assert_eq!(g.cat_start, Some(120));
        assert_eq!(g.carrot_start, Some(121));
        assert_eq!(g.picnic_start, Some(122));
        assert_eq!(g.frog_start, Some(123));
        g.visit(GATE, 400, false);
        assert!(g.carrot_start.is_none() && g.picnic_start.is_none() && g.frog_start.is_none());
        assert_eq!(g.blossoms(400), 1);
        g.visit(POND, 500, false);
        assert_eq!(g.frog_start, Some(500));
    }

    #[test]
    fn only_a_landing_lights_a_bud_once_in_any_order() {
        for (first, &start) in CAPS.iter().enumerate() {
            for second in 0..3 {
                if first == second {
                    continue;
                }
                let mut g = Garden::default();
                g.visit(start, 1, false);
                assert_eq!(g.lit, [None; 3]);
                for (i, n) in [first, second, 3 - first - second].into_iter().enumerate() {
                    let tick = 10 + i as u64 * 200;
                    g.visit(CAPS[n], tick, true);
                    g.visit(GATE, tick + 10, false);
                    g.visit(CAPS[n], tick + 40, true);
                    assert_eq!(g.lit[n], Some(tick));
                    assert!(!g.complete(tick + 109));
                    assert_eq!(g.complete(tick + 110), i == 2);
                }
                assert_eq!(g.next_target(999), STONE);
            }
        }
    }
}
