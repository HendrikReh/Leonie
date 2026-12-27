//! Furnish the connected rooms using the same wood, linen and lacquer as the bedroom.
use super::*;
use crate::home::{Door, EAST, FRONT, HALL, KITCHEN, PIECES, SOFA, WEST};
use bevy::shape::{Aabb3d, RayCast3d};

const OAK: u32 = 0xb57b52;
const WALNUT: u32 = 0x724434;
const RED: u32 = 0xd21f32;
const DARK: u32 = 0x312c3b;
const TILE: u32 = 0xfff2dc;
const DRAW: [u32; 6] = [PINK, MINT, GOLD, 0x68b6ec, 0xb088d7, 0xf48059];

#[derive(Component)]
pub(crate) struct Bedroom;
#[derive(Component)]
pub(crate) struct Wing;
#[derive(Component)]
pub(crate) struct Cutaway(Aabb3d);
#[derive(Component)]
pub(crate) struct Leaf(Door);

type RoomSections<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        Has<Bedroom>,
        Option<&'static Cutaway>,
    ),
    (
        Or<(With<Bedroom>, With<Wing>, With<Cutaway>)>,
        Without<Leaf>,
    ),
>;

pub(crate) fn animate(
    game: Res<Journey>,
    camera: Single<&Transform, With<Camera3d>>,
    mut rooms: RoomSections,
    mut doors: Query<(&Leaf, &mut Transform, &mut Visibility), Without<Camera3d>>,
) {
    let p = game.feet;
    let eye = camera.translation;
    let line = eye - (p + Vec3::Y * 0.42);
    let ray = RayCast3d::new(eye, Dir3::new(-line).unwrap_or(Dir3::NEG_Y), line.length());
    for (mut vis, bedroom, cutaway) in &mut rooms {
        let hidden = if bedroom {
            game.at_tree()
                || game.in_tunnel()
                || (game.outside() && eye.z > FRONT)
                || (p.x < EAST && eye.x > EAST)
        } else if let Some(wall) = cutaway {
            ray.aabb_intersection_at(&wall.0).is_some()
        } else {
            game.at_tree()
                || game.in_tunnel()
                || (!game.in_home() && !game.outside() && p.z < 1.6 && eye.z > HALL)
        };
        vis.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    for (leaf, mut t, mut vis) in &mut doors {
        let d = leaf.0;
        let smooth = game.home.amount(d);
        if d == Door::Glass {
            t.translation.x = d.center().x + d.width() * smooth;
        } else {
            let sign = if d == Door::Bedroom { 1. } else { -1. };
            t.rotation = Quat::from_rotation_y(sign * smooth * PI * 0.5);
            // Test the camera ray in hinge space as the panel turns.
            let inv = t.rotation.inverse();
            let local = RayCast3d::new(
                inv * (eye - t.translation),
                Dir3::new(inv * -line).unwrap_or(Dir3::NEG_Y),
                line.length(),
            );
            let panel = Aabb3d::new(vec3(1., 1.45, 0.), vec3(1., 1.45, 0.06));
            vis.set_if_neq(if local.aabb_intersection_at(&panel).is_some() {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}

fn floor(k: &mut Kit, x: f32, z: f32, w: f32, l: f32) {
    k.stuff = "holz";
    let rows = (l / 0.42).ceil() as i32;
    let pitch = l / rows as f32;
    for i in 0..rows {
        let mut left = x;
        let mut n = 0;
        while left < x + w - 0.01 {
            let width = (if n == 0 {
                1.1 + (i % 4) as f32 * 0.68
            } else {
                3.15_f32
            })
            .min(x + w - left);
            k.block(
                vec3(left + width / 2., -0.062, z + (i as f32 + 0.5) * pitch),
                vec3(width - 0.005, 0.132, pitch - 0.005),
                [0xe1ad78, 0xedbe8d, 0xdba977, 0xe8b480][((i * 3 + n * 5) % 4) as usize],
            );
            left += width;
            n += 1;
        }
    }
    k.solid(vec3(x + w / 2., -0.16, z + l / 2.), vec3(w, 0.32, l));
}

fn wall(k: &mut Kit, x: f32, z: f32, w: f32, l: f32) {
    let parent = k.parent;
    let center = vec3(x, 1.95, z);
    let size = vec3(w, 3.9, l);
    let group = k.group("Wand", Vec3::ZERO);
    k.commands.entity(group).insert((
        ChildOf(parent.unwrap()),
        Cutaway(Aabb3d::new(center, size * 0.5 + vec3(0.16, 0., 0.16))),
    ));
    k.stuff = "putz";
    k.block(center, size, TILE);
    k.stuff = "holz";
    k.block(vec3(x, 0.12, z), vec3(w + 0.07, 0.24, l + 0.07), WHITE);
    k.block(vec3(x, 3.79, z), vec3(w + 0.06, 0.14, l + 0.06), WHITE);
    k.parent = parent;
}

fn doorway(k: &mut Kit, d: Door) {
    let parent = k.parent.unwrap();
    let p = d.center();
    let frame = k.group("Türrahmen", Vec3::ZERO);
    k.commands.entity(frame).insert((
        ChildOf(parent),
        Cutaway(Aabb3d::new(vec3(p.x, 3.32, p.y), vec3(1.13, 0.59, 0.18))),
    ));
    k.stuff = "holz";
    for side in [-1., 1.] {
        k.block(
            vec3(p.x + side * 1.04, 1.49, p.y),
            vec3(0.13, 2.98, 0.21),
            WHITE,
        );
    }
    k.block(vec3(p.x, 2.98, p.y), vec3(2.2, 0.14, 0.21), WHITE);
    k.stuff = "putz";
    k.block(vec3(p.x, 3.47, p.y), vec3(d.width(), 0.86, 0.16), TILE);
    k.stuff = "holz";
    let hinge = vec3(p.x - 1., 0., p.y);
    let e = k.group("Zimmertür", hinge);
    k.commands.entity(e).insert((ChildOf(parent), Leaf(d)));
    k.block(vec3(1., 1.45, 0.), vec3(1.97, 2.9, 0.086), WHITE);
    for sign in [-1., 1.] {
        k.block(
            vec3(1.68, 1.1, sign * 0.116),
            vec3(0.32, 0.073, 0.1),
            WALNUT,
        );
        k.round(vec3(1.81, 1.1, sign * 0.076), 0.14, GOLD);
        for (n, colour) in DRAW.into_iter().enumerate() {
            let p = vec3(
                0.48 + (n % 3) as f32 * 0.51,
                1.53 + (n / 3) as f32 * 0.63,
                sign * 0.054,
            );
            k.block(p, vec3(0.44, 0.55, 0.014), 0xfffdf1);
            k.heart(p + vec3(0., 0., sign * 0.014), 0.275, colour);
        }
    }
    k.parent = Some(parent);
}

fn glass(k: &mut Kit) {
    let parent = k.parent.unwrap();
    let d = Door::Glass;
    let material = k.glass(Color::srgba(0.55, 0.88, 1., 0.13));
    for n in 0..3 {
        let p = vec3(
            d.center().x + d.width() * n as f32,
            0.,
            FRONT + if n == 0 { 0.11 } else { 0. },
        );
        let e = k.group("Glasfront", p);
        k.commands.entity(e).insert(ChildOf(parent));
        if n == 0 {
            k.commands.entity(e).insert(Leaf(d));
        }
        let pane = k.block(vec3(0., 1.92, 0.), vec3(2.76, 3.84, 0.025), WHITE);
        k.commands.entity(pane).insert((
            MeshMaterial3d(material.clone()),
            bevy::light::NotShadowCaster,
        ));
        for sign in [-1., 1.] {
            k.block(vec3(sign * 1.37, 1.92, 0.), vec3(0.07, 3.84, 0.088), WHITE);
            k.block(vec3(0., 1.92 + sign * 1.87, 0.), vec3(2.8, 0.1, 0.1), WHITE);
        }
        if n == 0 {
            k.block(vec3(-1.22, 1.18, 0.1), vec3(0.07, 0.49, 0.12), GOLD);
            k.prop(
                "FalterRosa",
                Transform::from_xyz(-0.74, 1.79, 0.06).with_scale(Vec3::splat(0.4)),
            );
        }
    }
    k.parent = Some(parent);
}

fn table(k: &mut Kit, x: f32, z: f32, w: f32, l: f32, h: f32, c: u32) -> Entity {
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            k.block(
                vec3(x + a * w * 0.4, h * 0.48, z + b * l * 0.4),
                vec3(0.085, h * 0.96, 0.085),
                DARK,
            );
        }
    }
    k.block(vec3(x, h - 0.055, z), vec3(w, 0.11, l), c)
}

fn shelves(k: &mut Kit, x: f32, z: f32, rows: usize) {
    k.stuff = "holz";
    for side in [-1., 1.] {
        k.block(
            vec3(x, 1.32, z + side * 1.19),
            vec3(0.73, 2.6, 0.08),
            WALNUT,
        );
    }
    for r in 0..=rows {
        let y = 0.1 + 2.49 * r as f32 / rows as f32;
        k.block(vec3(x, y, z), vec3(0.73, 0.078, 2.4), OAK);
        if r == rows {
            break;
        }
        for i in 0..11 {
            let height = 0.31 + ((r + i * 3) % 5) as f32 * 0.04;
            k.block(
                vec3(x, y + 0.04 + height / 2., z - 1.03 + i as f32 * 0.158),
                vec3(0.52, height, 0.14),
                DRAW[(r * 3 + i * 5) % 6],
            );
        }
        k.round(vec3(x, y + 0.25, z + 0.84), 0.4, [GOLD, MINT, PINK][r % 3]);
    }
}

fn lounge(k: &mut Kit, meshes: &mut Assets<Mesh>) {
    k.stuff = "leinen";
    k.block(vec3(-11., 0.021, 0.35), vec3(4.62, 0.032, 4.26), 0x982e43);
    for i in 0..3 {
        k.block(
            vec3(-12.91 + 0.14 * i as f32, 0.042, 0.35),
            vec3(0.045, 0.01, 4.26),
            0xe39753,
        );
    }
    k.stuff = "plüsch";
    k.block(vec3(SOFA.x, 0.29, SOFA.y), vec3(1.31, 0.5, 3.44), RED);
    for s in [-1., 1.] {
        let z = SOFA.y + s * 0.77;
        let cushion = k.oval(vec3(-8.48, 0.5, z), vec3(1.42, 0.31, 1.85), 0xec3641);
        k.mark(cushion, Part::Seat);
        k.block(vec3(-7.93, 0.98, z), vec3(0.33, 1.01, 1.5), RED);
        k.oval(vec3(-7.98, 1.43, z), vec3(0.43, 0.31, 1.54), 0xf04342);
        k.oval(
            vec3(-8.39, 0.66, SOFA.y + s * 1.64),
            vec3(1.42, 0.64, 0.35),
            RED,
        );
        k.roll(
            vec3(-8.32, 0.87, SOFA.y + s * 1.21),
            vec3(0.4, 0.69, 0.66),
            if s > 0. { GOLD } else { 0xf98488 },
            0.38,
        );
        // Framed skyline prints on the wall over the sofa.
        k.block(vec3(-7.71, 2.53, z), vec3(0.055, 0.99, 1.46), DARK);
        k.block(vec3(-7.75, 2.53, z), vec3(0.03, 0.9, 1.37), 0x9bd5ed);
        for n in 0..9 {
            let h = 0.15 + ((n * 5 + 3) % 7) as f32 * 0.078;
            k.block(
                vec3(-7.78, 2.1 + h / 2., z - 0.6 + n as f32 * 0.15),
                vec3(0.022, h, 0.13),
                [0x67508a, 0x465183, 0xd8898c][n % 3],
            );
        }
    }
    k.stuff = "lack";
    let e = table(k, -11.14, 0.35, 1.52, 2.1, 0.51, WHITE);
    let glass = k.glass(Color::srgba(0.52, 0.8, 0.9, 0.53));
    k.commands.entity(e).insert(MeshMaterial3d(glass));
    k.block(vec3(-11.12, 0.56, 0.53), vec3(0.16, 0.07, 0.41), DARK);
    for (i, colour) in DRAW.into_iter().take(4).enumerate() {
        k.round(vec3(-11.12, 0.601, 0.4 + i as f32 * 0.078), 0.052, colour);
    }
    k.stuff = "holz";
    k.block(vec3(-15.53, 0.43, 0.), vec3(0.8, 0.78, 3.36), WALNUT);
    for z in [-1.12, 0., 1.12] {
        k.block(vec3(-15.11, 0.42, z), vec3(0.04, 0.64, 1.06), OAK);
    }
    k.stuff = "lack";
    k.block(vec3(-15.53, 1.7, 0.), vec3(0.14, 1.78, 3. + 2. * 0.07), INK);
    k.block(vec3(-15.45, 1.7, 0.), vec3(0.023, 1.64, 3.), 0x1d2541);
    for i in 0..10 {
        k.block(
            vec3(
                -14.55 + (i % 2) as f32 * 0.55,
                0.02,
                -1.03 + (i / 2) as f32 * 0.55,
            ),
            vec3(0.535, 0.026, 0.535),
            DRAW[(i * 5) % 6],
        );
        k.round(
            vec3(
                -14.55 + (i % 2) as f32 * 0.55,
                0.038,
                -1.03 + (i / 2) as f32 * 0.55,
            ),
            0.1,
            WHITE,
        );
    }
    table(k, -8.14, -2.86, 0.91, 1.84, 0.93, OAK);
    k.block(vec3(-7.97, 1.39, -2.86), vec3(0.1, 0.8, 1.3), DARK);
    k.block(vec3(-8.03, 1.39, -2.86), vec3(0.02, 0.72, 1.2), 0x386480);
    k.block(vec3(-8.34, 0.96, -2.86), vec3(0.28, 0.06, 0.86), DARK);
    let ring = meshes.add(Torus::new(0.105, 0.14));
    for i in 0..14 {
        let a = i as f32 * 2.4;
        let p = vec3(
            -11.14 + 0.55 * a.sin(),
            3.27 + (i % 5) as f32 * 0.19,
            0.35 + 0.65 * a.cos(),
        );
        k.form(
            ring.clone(),
            p,
            Vec3::ONE,
            [0xe04952, GOLD, 0x76c9d2, WALNUT][i % 4],
            Quat::from_rotation_x(PI / 2.) * Quat::from_rotation_z(a),
        );
        k.block(
            p.with_y((p.y + 5.) / 2.),
            vec3(0.01, 5. - p.y, 0.01),
            WALNUT,
        );
    }
}

fn kitchen(k: &mut Kit) {
    shelves(k, -15.53, 4.2, 4);
    shelves(k, -15.53, 7.77, 4);
    k.stuff = "holz";
    table(k, -12.2, 5.64, 3.5, 1.48, 0.93, WHITE);
    table(k, -12.2, 4.24, 2.94, 0.55, 0.52, WALNUT);
    for x in [-12.95, -11.45] {
        table(k, x, 6.83, 0.72, 0.67, 0.53, WALNUT);
        k.block(vec3(x, 0.86, 7.1), vec3(0.72, 0.81, 0.12), WALNUT);
        k.oval(vec3(x, 0.94, 5.65), vec3(0.77, 0.05, 0.77), MINT);
        k.block(vec3(x, 3.96, 5.64), vec3(0.023, 1.98, 0.023), INK);
        for i in 0..4 {
            let r = 0.22 + 0.07 * i as f32;
            let col = [PINK, GOLD, MINT, 0x68b6ec][i];
            let e = k.oval(vec3(x, 3.1 - 0.058 * i as f32, 5.64), vec3(r, 0.12, r), col);
            k.light(e, col, 1.4);
        }
    }
    k.stuff = "lack";
    for i in 0..5 {
        let z = 8.05 + i as f32 * 0.96;
        for (y, h) in [(0.51, 0.98), (2.44, 0.84)] {
            k.block(vec3(-8.14, y, z), vec3(0.94, h, 0.94), WHITE);
        }
        if i == 0 || i == 4 {
            k.block(vec3(-8.14, 1.5, z), vec3(0.94, 1.07, 0.94), WHITE);
        }
    }
    k.block(vec3(-8.65, 1.39, 8.05), vec3(0.08, 0.97, 0.9), DARK);
    k.block(vec3(-8.71, 1.32, 8.05), vec3(0.04, 0.58, 0.75), 0x554153);
    k.block(vec3(-8.76, 1.68, 8.05), vec3(0.08, 0.07, 0.79), OAK);
    k.block(vec3(-8.15, 1.02, 9.97), vec3(1., 0.08, 2.93), DARK);
    k.block(vec3(-8.21, 1.07, 10.), vec3(0.6, 0.06, 0.87), 0x99a9b5);
    k.block(vec3(-7.93, 1.35, 10.), vec3(0.065, 0.56, 0.065), 0x8097a4);
    k.block(vec3(-8.07, 1.59, 10.), vec3(0.34, 0.07, 0.07), 0x8097a4);
    k.block(vec3(-11.31, 0.45, 10.05), vec3(1.48, 0.9, 4.78), WHITE);
    k.block(vec3(-11.31, 0.93, 10.05), vec3(1.57, 0.08, 4.86), DARK);
    for x in [-11.66, -10.96] {
        for z in [10.5, 11.24] {
            k.oval(vec3(x, 0.98, z), vec3(0.59, 0.035, 0.59), 0x716770);
        }
    }
    k.oval(vec3(-11.42, 1.08, 8.43), vec3(0.89, 0.24, 0.82), 0x3768a0);
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        k.round(
            vec3(-11.42 + a.cos() * 0.22, 1.25, 8.43 + a.sin() * 0.22),
            0.29,
            [RED, GOLD, 0x9aca40][i % 3],
        );
    }
    for (i, colour) in DRAW.into_iter().take(3).enumerate() {
        let p = vec3(-11.79 + i as f32 * 0.47, 0.52, 7.64);
        k.block(p, vec3(0.4, 0.54, 0.025), 0xfffdf5);
        k.heart(p - Vec3::Z * 0.038, 0.28, colour);
    }
}

fn halls(k: &mut Kit) {
    k.stuff = "leinen";
    for (x, z, w, l) in [(-3.55, 6., 7.53, 1.32), (-14.18, 14.84, 1.37, 3.93)] {
        k.block(vec3(x, 0.025, z), vec3(w, 0.035, l), 0x337f88);
        for side in [-1., 1.] {
            let d = if w > l {
                vec3(0., 0.022, side * 0.53)
            } else {
                vec3(side * 0.53, 0.022, 0.)
            };
            k.block(
                vec3(x, 0.025, z) + d,
                vec3(
                    if w > l { w } else { 0.05 },
                    0.01,
                    if w > l { 0.05 } else { l },
                ),
                0xe9bb73,
            );
        }
    }
    // Closed destinations from hall one, plus guest bathroom and front door.
    for (x, z, yaw, col) in [
        (0.5, 6., -PI / 2., MINT),
        (-1.9, 7.39, PI, 0x8284db),
        (-12.61, 14.6, -PI / 2., MINT),
        (-14.2, 17.09, PI, OAK),
    ] {
        let parent = k.parent.unwrap();
        let group = k.group("Tür", vec3(x, 0., z));
        k.commands.entity(group).insert((
            ChildOf(parent),
            Transform::from_xyz(x, 0., z).with_rotation(Quat::from_rotation_y(yaw)),
            Cutaway(Aabb3d::new(
                vec3(x, 1.5, z),
                if yaw == PI {
                    vec3(1.07, 1.5, 0.2)
                } else {
                    vec3(0.2, 1.5, 1.07)
                },
            )),
        ));
        k.stuff = "holz";
        k.block(vec3(0., 1.5, 0.), vec3(2.07, 3., 0.1), OAK);
        k.block(vec3(0., 1.46, 0.07), vec3(1.93, 2.92, 0.08), WHITE);
        k.block(vec3(0., 1.92, 0.12), vec3(0.74, 0.82, 0.04), col);
        k.heart(vec3(0., 1.93, 0.16), 0.56, WHITE);
        k.round(vec3(0.78, 1.06, 0.18), 0.15, GOLD);
        k.parent = Some(parent);
    }
    // Lanterns, paper streamers, butterflies and a trail to the dining room.
    for (i, colour) in DRAW.into_iter().take(5).enumerate() {
        let p = vec3(-2.66 + i as f32 * 0.38, 2.96, 4.58);
        for n in 0..7 {
            let a = (n + i) as f32 * 1.35;
            k.block(
                p + vec3(0.047 * a.sin(), -0.074 * n as f32, 0.046 * a.cos()),
                vec3(0.046, 0.095, 0.048),
                colour,
            );
        }
        let stem = vec3(-0.15 + i as f32 * 0.104, 0., 5.03);
        let h = 1.22 + 0.31 * (i * 3 % 5) as f32;
        k.block(stem.with_y(h * 0.5), vec3(0.03, h, 0.03), WALNUT);
        let e = k.oval(stem.with_y(h), vec3(0.091, 0.28, 0.091), GOLD);
        k.light(e, 0xffdc92, 2.3);
    }
    for i in 0..4 {
        k.prop(
            "FalterRosa",
            Transform::from_xyz(
                -6.69 + i as f32 * 0.89,
                1.67 + 0.35 * (i as f32 * 1.6).sin(),
                4.69,
            )
            .with_scale(Vec3::splat(0.34)),
        );
    }
    shelves(k, -8.07, 14.24, 4);
    table(k, -15.58, 15.92, 0.67, 1.84, 1.05, OAK);
    for i in 0..3 {
        k.block(
            vec3(-11.35, 0.29 + 0.58 * i as f32, 14.94),
            vec3(0.84, 0.56, 0.83),
            [OAK, MINT, GOLD][i],
        );
        k.block(
            vec3(-11.35, 0.29 + 0.58 * i as f32, 14.51),
            vec3(0.39, 0.17, 0.023),
            WHITE,
        );
    }
}

pub(super) fn build(k: &mut Kit, meshes: &mut Assets<Mesh>) {
    let wing = k.group("Unsere Wohnung", Vec3::ZERO);
    k.commands.entity(wing).insert(Wing);
    floor(k, WEST, FRONT, EAST - WEST, KITCHEN - FRONT);
    floor(k, EAST, HALL, 0.6 - EAST, 3.);
    floor(k, WEST, KITCHEN, 3.5, 4.7);
    floor(k, -12., KITCHEN, 4.4, 3.2);
    for &(x, z, w, l) in &[
        (WEST, 6.35, 0.16, 21.7),
        (EAST, 0., 0.16, 9.),
        (EAST, 11.6, 0.16, 8.2),
        (-5.25, HALL, 4.7, 0.16),
        (-0.15, HALL, 1.5, 0.16),
        (0.6, 6., 0.16, 3.),
        (-3.5, 7.5, 8.2, 0.16),
        (-15.625, KITCHEN, 0.75, 0.16),
        (-11.825, KITCHEN, 2.85, 0.16),
        (-8., KITCHEN, 0.8, 0.16),
        (-12., 14.1, 0.16, 3.2),
        (-12.5, 14.85, 0.16, 4.7),
        (-14.25, 17.2, 3.5, 0.16),
        (-9.8, 15.7, 4.4, 0.16),
    ] {
        wall(k, x, z, w, l);
    }
    for d in [Door::Bedroom, Door::Entry, Door::Pantry] {
        doorway(k, d);
    }
    glass(k);
    lounge(k, meshes);
    kitchen(k);
    halls(k);
    for piece in PIECES {
        let x = piece.at.x;
        k.solid(
            vec3(x, piece.height / 2., piece.at.y),
            vec3(piece.size.x, piece.height, piece.size.y),
        );
    }
    // A row of little stitched footprints leads from the slide towards the
    // opening, visible even when the foreground walls are cut away.
    k.parent = None;
    k.stuff = "filz";
    for i in 0..6 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = vec3(-1.9 + side * 0.14, 0.067, 2.56 + i as f32 * 0.34);
        k.oval(p, vec3(0.13, 0.019, 0.2), GOLD);
        for n in -1..=1 {
            k.oval(
                p + vec3(n as f32 * 0.06, 0., 0.135),
                vec3(0.053, 0.02, 0.066),
                GOLD,
            );
        }
    }
    for (x, z) in [
        (-12., 0.4),
        (-12., 6.),
        (-11., 10.),
        (-3.5, 6.),
        (-14.3, 14.7),
        (-10., 14.),
    ] {
        k.commands.spawn((
            PointLight {
                intensity: 57000.,
                range: 6.5,
                radius: 1.05,
                color: colour(0xffdfbe),
                ..default()
            },
            Transform::from_xyz(x, 3.55, z),
        ));
    }
}
