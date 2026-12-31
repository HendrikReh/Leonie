//! Static metres compiled from the Blender manifest. Avian stays in Rust.
use avian3d::prelude::*;
use bevy::prelude::*;

pub(crate) enum Proxy {
    Box(Vec3, Vec3, f32),
    Cylinder(Vec3, f32, f32),
    Hull(Vec3, &'static [Vec3]),
}
impl Proxy {
    pub fn body(&self) -> (Collider, Transform) {
        match *self {
            Self::Box(p, s, lean) => (
                Collider::cuboid(s.x, s.y, s.z),
                Transform::from_translation(p).with_rotation(Quat::from_rotation_z(lean)),
            ),
            Self::Cylinder(p, r, h) => (Collider::cylinder(r, h), Transform::from_translation(p)),
            Self::Hull(p, points) => (
                Collider::convex_hull(points).expect("validated hull"),
                Transform::from_translation(p),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{glade, home, playground as pg, portal, room};
    use bevy::prelude::*;
    // Include both physical bounds and authored orientation. Lengths in metres.
    fn sample() -> Vec<f32> {
        let mut a = vec![];
        for (c, t) in pg::show::solids() {
            let b = c.shape_scaled().compute_local_aabb();
            a.extend(t.translation.to_array());
            a.extend(t.rotation.to_array());
            for v in [b.mins, b.maxs] {
                a.extend([v.x, v.y, v.z]);
            }
        }
        for (p, s, q) in room::loft() {
            a.extend(p.to_array());
            a.extend(s.to_array());
            a.extend(q.to_array());
        }
        for (x, z, w, h) in home::WALLS {
            a.extend([x, z, w, h]);
        }
        for p in home::PIECES {
            a.extend([p.at.x, p.at.y, p.size.x, p.size.y, p.height]);
        }
        for p in [
            pg::pivot(0),
            pg::pivot(1),
            pg::show::swing_middle(),
            pg::sand::CORNER,
            pg::sand::BOWL,
            portal::LAND,
            portal::BACK,
            portal::ISLAND_VIEW,
            glade::DOOR,
            glade::HEAD,
        ] {
            a.extend(p.to_array());
        }
        for i in 0..=40 {
            a.extend(pg::chute_point(i as f32 * 0.1).to_array());
        }
        for i in 0..glade::FLOWERS {
            a.extend(glade::flower(i).at.to_array());
        }
        for p in [Vec3::ZERO, glade::CENTER, glade::DOOR] {
            let (f, eye) = crate::Journey::default().glade_view(p);
            a.extend(f.to_array());
            a.extend(eye.to_array());
        }
        a
    }
    #[test]
    fn matches_r4_geometry() {
        let old: Vec<f32> =
            serde_json::from_str(include_str!("../tests/fixtures/r5/geometry.json")).unwrap();
        let new = sample();
        assert_eq!(new.len(), old.len());
        for (i, (a, b)) in old.into_iter().zip(new).enumerate() {
            assert!(
                (a - b).abs() < 0.00001,
                "coordinate {i} expected {a} got {b}"
            );
        }
    }
}
