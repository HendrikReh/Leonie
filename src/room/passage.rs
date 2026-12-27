//! The arch, flight corridor and island share one scene and one camera.
use super::*;
use crate::{heart::ease, portal::*};

#[derive(Component)]
pub(crate) enum PartFx {
    Gate,
    IslandSet,
    GardenScenery,
    Curl(usize),
    Halo(usize),
    Stream(usize),
    Dust(usize),
    Flower(usize),
    Core,
    Pad,
    Apple,
    Wake(usize),
}
use PartFx::*;
fn group(k: &mut Kit, p: Vec3, fx: PartFx) {
    let e = k.group("herzbaum", p);
    k.commands.entity(e).insert(fx);
}

fn shine(k: &mut Kit, e: Entity, c: u32) {
    let m = k
        .unlit
        .entry(c)
        .or_insert_with(|| {
            k.paints.add(StandardMaterial {
                base_color: colour(c),
                unlit: true,
                ..default()
            })
        })
        .clone();
    k.commands
        .entity(e)
        .insert((MeshMaterial3d(m), bevy::light::NotShadowCaster));
}
fn twinkle(k: &mut Kit, p: Vec3, r: f32, c: u32) {
    for a in [0., PI / 2.] {
        let e = k.form(
            k.ball.clone(),
            p,
            vec3(0.19, 1., 0.17) * r,
            c,
            Quat::from_rotation_z(a),
        );
        shine(k, e, c);
    }
}
fn branch(k: &mut Kit, a: Vec3, b: Vec3, w: f32, c: u32) {
    let d = b - a;
    k.form(
        k.disc.clone(),
        a.lerp(b, 0.5),
        vec3(w, d.length(), w),
        c,
        Quat::from_rotation_arc(Vec3::Y, d.normalize()),
    );
    k.round(b, w, c);
}
pub(super) fn build(k: &mut Kit, meshes: &mut Assets<Mesh>) {
    group(k, ARCH, Gate);
    // Concentric colours frame a deep blue opening between the roots.
    for (i, c) in [0xffdb94, 0x88fbff, 0x6da9ed, 0x6860cb, 0x473584, 0x29215a]
        .into_iter()
        .enumerate()
    {
        let n = i as f32;
        let e = k.oval(
            vec3(0., 1.02, 0.015 * n),
            vec3(2.78 - 0.18 * n, 2.78 - 0.18 * n, 0.055),
            c,
        );
        shine(k, e, c);
    }
    for side in [-1., 1.] {
        let mut p = vec3(side * 1.72, 0.04, 0.19);
        for i in 0..10 {
            let f = i as f32 / 10.;
            let a = f * 1.81 - 0.23;
            let q = vec3(
                side * (1.43 * a.cos() + 0.16 * (f * TAU).cos()),
                0.92 + 1.53 * a.sin(),
                0.13 + 0.07 * (f * TAU).sin(),
            );
            branch(k, p, q, 0.47 - 0.28 * f, 0x975338);
            if i % 2 == 1 {
                k.roll(
                    q + vec3(side * 0.15, 0.05, 0.12),
                    vec3(0.22, 0.47, 0.12),
                    MINT,
                    -side * 0.86,
                );
                k.round(q + Vec3::Z * 0.19, 0.14, GOLD);
            }
            p = q;
        }
    }
    for n in 0..31 {
        group(k, ARCH, Curl(n));
        twinkle(
            k,
            Vec3::ZERO,
            if n % 4 == 0 { 0.23 } else { 0.105 },
            if n % 3 == 0 { GOLD } else { WHITE },
        );
    }
    // A series of thin hoops with a changing radius gives the flight depth.
    let hoop = meshes.add(Torus::new(0.988, 1.));
    let colours = [0x6759bd, 0x4c4695, 0xa96cad, 0x3960b2];
    let sky = k.group("sternentunnel", SKY);
    for i in 0..25 {
        let c = [
            0x182350, 0x273477, 0x324694, 0x5256ae, 0x756ec7, 0xb19adc, 0xffccb9,
        ][(i / 4).min(6)];
        let e = k.oval(
            vec3(0., 0., -37. + i as f32 * 0.03),
            Vec3::new(30. - i as f32 * 1.14, 30. - i as f32 * 1.14, 0.04),
            c,
        );
        shine(k, e, c);
    }
    k.commands
        .entity(sky)
        .insert(Name::new("sternentunnel.horizont"));
    for i in 0..15 {
        group(k, SKY, Halo(i));
        let c = colours[i % 4];
        let e = k.form(
            hoop.clone(),
            Vec3::ZERO,
            Vec3::ONE,
            c,
            Quat::from_rotation_x(PI / 2.),
        );
        shine(k, e, c);
    }
    for i in 0..240 {
        group(k, SKY, Stream(i));
        let c = [0xbba4ff, WHITE, 0x72d9ff, 0xf6a7df, 0x9eb7ff][i % 5];
        let e = k.oval(
            Vec3::ZERO,
            if i % 3 == 0 {
                vec3(0.043, 0.043, 1.34)
            } else {
                vec3(0.084, 0.084, 0.17)
            },
            c,
        );
        shine(k, e, c);
    }
    for i in 0..DUST.len() {
        group(k, SKY, Dust(i));
        for n in 0..5 {
            let a = n as f32 * TAU / 5.;
            let e = k.form(
                k.cone.clone(),
                vec3(-a.sin(), a.cos(), 0.) * 0.25,
                vec3(0.36, 0.48, 0.19),
                GOLD,
                Quat::from_rotation_z(a),
            );
            shine(k, e, GOLD);
        }
        let e = k.round(Vec3::ZERO, 0.41, GOLD);
        shine(k, e, 0xffec94);
        twinkle(k, vec3(-0.09, 0.08, 0.23), 0.17, WHITE);
    }
    for i in 0..12 {
        group(k, SKY, Wake(i));
        twinkle(k, Vec3::ZERO, 0.21, if i % 2 == 0 { GOLD } else { WHITE });
    }
    island(k, meshes);
    k.parent = None;
}

fn island(k: &mut Kit, meshes: &mut Assets<Mesh>) {
    group(k, CENTER, IslandSet);
    // A vertex gradient on the horizon keeps the neighbouring sets out of view.
    let mut horizon = Mesh::from(Rectangle::new(126., 102.));
    let colours: Vec<[f32; 4]> = horizon
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .iter()
        .map(|p| {
            if p[1] > 0. {
                [0.08, 0.06, 0.37, 1.]
            } else {
                [1.0, 0.51, 0.73, 1.]
            }
        })
        .collect();
    horizon.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    let horizon = meshes.add(horizon);
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * PI * 0.5);
        let backdrop = k.form(
            horizon.clone(),
            turn * vec3(0., -7., -18.),
            Vec3::ONE,
            WHITE,
            turn,
        );
        shine(k, backdrop, 0xffffff);
    }
    // Soft, layered rock surrounded by clouds and distant garden islands.
    k.form(
        k.disc.clone(),
        vec3(0., -0.25, 0.),
        vec3(13.45, 0.49, 13.45),
        0xaebfc1,
        Quat::IDENTITY,
    );
    k.oval(vec3(0., -0.61, 0.), vec3(13.25, 1.12, 13.25), 0x897595);
    k.form(
        k.cone.clone(),
        vec3(0., -2.55, 0.),
        vec3(12.74, 3.98, 12.74),
        0x625781,
        Quat::from_rotation_x(PI),
    );
    for n in 0..54 {
        let a = n as f32 * TAU / 54.;
        let r = 0.71 + (n as f32 * 2.7).sin() * 0.18;
        k.oval(
            vec3(6.39 * a.cos(), -0.22, 6.39 * a.sin()),
            vec3(1.37, r, 1.34),
            if n % 3 == 0 { 0xa4b6c4 } else { 0xb3c6c7 },
        );
        k.oval(
            vec3(5.43 * a.cos(), -1.11, 5.43 * a.sin()),
            vec3(1.34, 1.83 + r, 1.32),
            [0x72678b, 0x8e81a6, 0x9387ac][n % 3],
        );
    }
    for n in 0..90 {
        let x = ((n as f32 * 32.47).sin() * 1357.13).fract() * 24.;
        let y = ((n as f32 * 9.39).cos() * 687.44).fract() * 13. + 1.;
        twinkle(
            k,
            vec3(x, y, -17.3),
            0.13 + (n % 4) as f32 * 0.097,
            0xfff0cc,
        );
    }
    let moon = k.round(vec3(7.7, 5.14, -15.), 4.19, WHITE);
    shine(k, moon, 0xffe6bd);
    for n in 0..38 {
        let a = n as f32 * TAU / 38.;
        let p = vec3(14. * a.cos(), -4.1 + (a * 6.).sin() * 1.27, 13. * a.sin());
        for i in 0..3 {
            k.oval(
                p + vec3(i as f32 * 1.72 - 1.72, if i == 1 { 0.63 } else { 0. }, 0.),
                vec3(4.21, 2.33, 4.63),
                [0xe9dcf4, 0xffedf3, 0xe6e1f9][i],
            );
        }
    }
    for (x, y, z) in [
        (-9., 0., -7.),
        (10., -0.4, -5.),
        (-15., 2.3, -13.),
        (11., 2.4, -13.),
    ] {
        let p = vec3(x, y, z);
        k.oval(p, vec3(4.1, 0.94, 3.98), 0x9aa8c3);
        k.form(
            k.cone.clone(),
            p - Vec3::Y * 0.89,
            vec3(3.84, 1.94, 3.84),
            0x736dac,
            Quat::from_rotation_x(PI),
        );
        for i in 0..3 {
            k.oval(
                p + vec3(i as f32 * 0.74 - 0.6, 0.54, 0.),
                vec3(1.09, if i == 1 { 2.1 } else { 1.3 }, 1.),
                0x7d8ba7,
            );
        }
    }
    for i in 0..18 {
        let a = i as f32 * TAU / 18.;
        let p = vec3(4.86 * a.cos(), 0.027, 4.86 * a.sin());
        k.oval(p, vec3(0.33, 0.065, 0.32), 0xe2d6dc);
        if i % 3 != 0 {
            k.roll(
                p + vec3(0.18, 0.15, 0.),
                vec3(0.13, 0.43, 0.18),
                0x829eaa,
                -0.73,
            );
            k.round(p + Vec3::Y * 0.19, 0.18, PETAL);
        }
    }
    for i in 0..7 {
        k.oval(
            vec3(0.24 * (i as f32 * 2.7).sin(), 0.021, 3.7 - i as f32 * 0.73),
            vec3(1.11, 0.072, 0.57),
            0xd6cdd6,
        );
    }
    group(k, TREE, IslandSet);
    let wood = 0x886479;
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let d = vec3(a.cos(), 0., a.sin());
        branch(k, Vec3::Y * 0.9, d * 0.81 + Vec3::Y * 0.27, 0.61, wood);
        branch(
            k,
            d * 0.81 + Vec3::Y * 0.27,
            d * 1.76 + Vec3::Y * 0.02,
            0.34,
            wood,
        );
    }
    k.oval(Vec3::Y * 0.94, vec3(1.91, 3.34, 1.52), wood);
    let mut tips = Vec::new();
    for s in [-1., 1.] {
        // Two curved boughs meet around a floating heart.
        let mut prev = vec3(0., 1.48, 0.);
        for (i, (x, y)) in [
            (0.8, 2.21),
            (1.4, 2.87),
            (1.51, 3.54),
            (1.19, 4.12),
            (0.64, 4.21),
            (0., 3.72),
        ]
        .into_iter()
        .enumerate()
        {
            let q = vec3(x * s, y, 0.);
            branch(k, prev, q, 0.66 - i as f32 * 0.081, wood);
            prev = q;
        }
        for (i, (base, mid, tip)) in [
            ((1.38, 2.89), (2.62, 3.01), (3.38, 3.82)),
            ((2.54, 3.01), (3.05, 2.81), (3.72, 3.02)),
            ((1.42, 3.67), (2.1, 4.27), (2.06, 5.01)),
            ((2.11, 4.28), (2.62, 4.42), (2.96, 4.8)),
            ((0.67, 4.2), (1.04, 4.76), (0.76, 5.35)),
            ((0.99, 4.68), (1.44, 4.95), (1.56, 5.48)),
            ((2.58, 3.02), (2.67, 3.5), (2.48, 3.86)),
        ]
        .into_iter()
        .enumerate()
        {
            let depth = 0.35 * (i as f32 * 2.1 + s).sin();
            let a = vec3(base.0 * s, base.1, 0.);
            let b = vec3(mid.0 * s, mid.1, depth);
            let d = vec3(tip.0 * s, tip.1, depth * 1.47);
            branch(k, a, b, if i % 2 == 0 { 0.29 } else { 0.18 }, wood);
            branch(k, b, d, 0.13, wood);
            tips.push(d);
        }
    }
    group(k, TREE + Vec3::Y * 3.1, Core);
    k.heart(Vec3::ZERO, 1.38, PINK);
    k.heart(Vec3::Z * 0.066, 0.98, GOLD);
    k.heart(Vec3::Z * 0.13, 0.65, WHITE);
    for (i, p) in tips.into_iter().enumerate() {
        group(k, TREE + p, Flower(i));
        for n in 0..6 {
            let a = n as f32 * TAU / 6.;
            k.roll(
                vec3(a.cos(), a.sin(), 0.) * 0.27,
                vec3(0.51, 0.31, 0.24),
                [PETAL, PINK, 0xb49bff][i % 3],
                a,
            );
        }
        k.round(Vec3::Z * 0.09, 0.32, GOLD);
        k.roll(
            vec3(-0.36, -0.32, -0.12),
            vec3(0.66, 0.25, 0.17),
            MINT,
            -0.48,
        );
    }
    group(k, BACK, Pad);
    for (i, c) in [GOLD, 0x6b62a3, 0x564f86].into_iter().enumerate() {
        let d = 2.05 - i as f32 * 0.23;
        k.oval(Vec3::Y * (0.012 + 0.025 * i as f32), vec3(d, 0.08, d), c);
    }
    group(k, BACK, Apple);
    k.heart(Vec3::Y * 0.78, 0.82, 0xec4468);
    k.round(Vec3::Y * 0.71, 0.71, 0xef4155);
    k.roll(vec3(0.17, 1.21, 0.), vec3(0.21, 0.52, 0.12), MINT, -0.92);
    k.round(vec3(-0.16, 0.89, 0.29), 0.088, WHITE);
    group(k, BACK, Pad);
    for i in 0..15 {
        let a = TAU * i as f32 / 15.;
        k.round(vec3(a.cos(), 0.1, a.sin()) * 0.91, 0.075, WHITE);
    }
}

pub(crate) fn animate(
    game: Res<Journey>,
    mut bg: ResMut<ClearColor>,
    mut items: Query<(&PartFx, &mut Transform, &mut Visibility)>,
) {
    let now = game.tick as f32 / 100.;
    let elapsed = game.travel_time().unwrap_or(0);
    let gate = game.arch_open();
    let tunnel = game.in_tunnel();
    bg.0 = colour(if tunnel {
        0x151537
    } else if game.at_tree() {
        0x8987c8
    } else {
        0xffd5bd
    });
    for (fx, mut t, mut vis) in &mut items {
        *vis = Visibility::Hidden;
        let size = match *fx {
            IslandSet | GardenScenery => {
                if game.outside() && !tunnel && game.at_tree() == matches!(fx, IslandSet) {
                    *vis = Visibility::Inherited;
                }
                continue;
            }
            Gate => {
                if gate == 0. {
                    continue;
                }
                t.scale = vec3(0.65 + 0.35 * gate, gate, gate);
                *vis = Visibility::Inherited;
                continue;
            }
            Curl(i) => {
                if gate == 0. {
                    continue;
                }
                let a = now * 0.65 + i as f32 * 2.4;
                let r = (1. - (now * 0.31 + i as f32 * 0.183).fract()) * 1.21;
                t.translation = ARCH + vec3(a.cos() * r, 1.08 + a.sin() * r, 0.15);
                gate * (1.3 - r * 0.48)
            }
            Halo(i) => {
                if !tunnel {
                    continue;
                }
                let z = ((elapsed - FLY) as f32 * 0.085 + i as f32 * 2.75).rem_euclid(41.25) - 36.;
                t.translation = SKY
                    + vec3(
                        0.44 * (now + z * 0.17).cos(),
                        0.59 + 0.38 * (now + z * 0.17).sin(),
                        z,
                    );
                4.12 + 0.33 * (z * 0.61 + now).cos()
            }
            Stream(i) => {
                if !tunnel {
                    continue;
                }
                let f = i as f32;
                let z = ((elapsed - FLY) as f32 * 0.097 + f * 7.123).rem_euclid(40.) - 34.;
                let a = f * 2.4 + now * 0.22 + z * 0.09;
                let r = 3.15 + (f * 1.9).sin() * 0.56;
                t.translation = SKY + vec3(a.cos() * r, 0.6 + a.sin() * r, z);
                1.
            }
            Dust(i) => {
                if !tunnel || game.passage.dust & (1 << i) != 0 {
                    continue;
                }
                t.translation = star(i, elapsed);
                if !(SKY.z - 33. ..=SKY.z + 2.).contains(&t.translation.z) {
                    continue;
                }
                t.rotation = Quat::from_rotation_z(0.28 * (now * 3.).sin());
                1.
            }
            Wake(i) => {
                let Some(tick) = game.passage.pickup else {
                    continue;
                };
                let u = (game.tick - tick) as f32 / 68.;
                if !tunnel || u >= 1. {
                    continue;
                }
                let a = i as f32 * TAU / 12. + u;
                t.translation =
                    game.feet + vec3(u * a.cos() * 1.21, 0.7 + u * a.sin() * 1.21, 0.42);
                (u * PI).sin()
            }
            Flower(i) => {
                if !game.at_tree() || !game.passage.bloomed {
                    continue;
                }
                let age = game
                    .passage
                    .bloom_tick
                    .map_or(900., |start| (game.tick - start) as f32);
                let u = age - i as f32 * 6.;
                let pop = 0.26 * (PI * ease(u, 0., 65.)).sin();
                let grow = game.passage.first_bloom.map_or(1., |start| {
                    ease((game.tick - start) as f32 - i as f32 * 6., 0., 32.)
                });
                (grow + pop) * (0.94 + 0.07 * (now * 2.3 + i as f32).sin())
            }
            Core | Apple | Pad if !game.at_tree() => continue,
            Core => {
                t.rotation = Quat::from_rotation_x(-0.33);
                0.91 + 0.075 * (now * 3.7).sin()
            }
            Apple => {
                let d = game.feet.xz().distance(BACK.xz());
                t.translation =
                    BACK + Vec3::Y * ((1. - ease(d, 0.5, 1.68)) * 1.36 + 0.12 * (now * 2.6).sin());
                1.
            }
            Pad => 1. + 0.065 * (now * 2.45).sin(),
        };
        t.scale = Vec3::splat(size.max(0.001));
        *vis = Visibility::Inherited;
    }
}
