use super::*;
use crate::enchantment::Wonder;
use crate::garden::*;
use crate::heart::{self, ease};

const LEAF: u32 = 0x318d67;
const TIMBER: u32 = 0x995036;
const HONEY: u32 = 0xf6be68;
const COLOURS: [u32; 3] = [0xe74476, 0x378fe0, 0xff9637];

#[derive(Component)]
pub(crate) enum Motion {
    Bud(usize),
    Trail(usize, usize),
    Seal(usize),
    Stone,
    Petal(usize),
    Blossom(usize),
    Root(f32),
    Frog,
    Rabbit(Vec3),
    Carrot,
    Cat,
    Cup(Vec3),
    Butterfly(Vec3),
    Ring(usize),
}
pub(crate) fn animate(
    game: Res<Journey>,
    mut items: Query<(&Motion, &mut Transform, &mut Visibility), Without<Part>>,
) {
    if !game.outside() {
        return;
    }
    let g = &game.garden;
    let now = game.tick as f32 * 0.01;
    let age = |start: Option<u64>| start.map_or(0., |t| (game.tick - t) as f32 * 0.01);
    let bloom = |i: usize| ((age(g.lit[i]) - 0.82) * 3.6).clamp(0., 1.);
    let open = if g.complete(game.tick) {
        ((age(g.lit.into_iter().max().flatten()) - 1.10) * 1.6).clamp(0., 1.)
    } else {
        0.
    };
    let s = game
        .scene()
        .map_or(if game.awake() { 50. } else { 0. }, |t| t as f32 * 0.01);
    let flight = ease(s, 4.7, 9.);
    let wrist = heart::PLACE + Quat::from_rotation_y(0.93) * heart::WRIST;
    let stone = (STONE + Vec3::Y * (0.38 + 0.12 * (now * 2.7).sin())).lerp(wrist, flight)
        + Vec3::Y * (2.3 * flight * (1. - flight));
    for (part, mut t, mut vis) in &mut items {
        *vis = Visibility::Inherited;
        match *part {
            Motion::Bud(i) => {
                let f = bloom(i);
                t.scale = Vec3::splat(0.18 + 0.82 * f);
                t.rotation = Quat::from_rotation_z((1. - f) * 1.4);
            }
            Motion::Trail(i, n) => {
                let f = age(g.lit[i]) - n as f32 * 0.036;
                if !(0.0..=0.88).contains(&f) || g.lit[i].is_none() {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let u = f / 0.88;
                t.translation = CAPS[i].lerp(BUDS[i], u) + Vec3::Y * (0.1 + 6. * u * (1. - u));
            }
            Motion::Seal(i) => {
                if g.lit[i].is_none() {
                    *vis = Visibility::Hidden;
                }
                t.translation.y = CAPS[i].y + 0.03 + (age(g.lit[i]) * 7.).sin() * 0.02;
            }
            Motion::Root(side) => {
                t.translation.x = X + side * (0.39 + open * 1.46);
                t.rotation = Quat::from_rotation_z(-side * (0.55 + open * 0.87));
            }
            Motion::Stone => {
                if open <= 0. || s >= 9. {
                    *vis = Visibility::Hidden;
                }
                t.translation = stone;
                t.scale = Vec3::splat(open * (1. - 0.94 * flight));
                t.rotation = Quat::from_rotation_y((now * 2.).sin() * 0.57);
            }
            Motion::Ring(i) => {
                if open <= 0. || s >= 9. {
                    *vis = Visibility::Hidden;
                }
                let a = now * 1.6 + i as f32 * TAU / 10.;
                t.translation = stone
                    + Vec3::new(0.85 * a.cos(), 0.68 * a.sin(), a.sin() * 0.32) * (1. - flight);
            }
            Motion::Blossom(i) => {
                let start = 8.9 + i as f32 * 0.13;
                let wave = game.heart.pulse.map_or(0., |(tick, origin)| {
                    let distance = t.translation.xz().distance(origin.xz());
                    let radius = if game.magic.big { 5.5 } else { 3. };
                    if distance > radius {
                        return 0.;
                    }
                    let since = age(Some(tick)) - distance * 1.55 / radius;
                    (since.clamp(0., 0.6) * PI / 0.6).sin()
                });
                let scale = ease(s, start, start + 0.64) * (1. + wave * 0.68);
                if scale <= 0. {
                    *vis = Visibility::Hidden;
                }
                t.scale = Vec3::splat(scale);
                t.rotation = Quat::from_rotation_z(0.18 * (now * 2. + i as f32).sin());
            }
            Motion::Petal(i) => {
                if s < 8. {
                    *vis = Visibility::Hidden;
                }
                let a = i as f32 * 2.4;
                let u = (now * 0.19 + i as f32 * 0.061).fract();
                t.translation = at(
                    a.cos() * 2.2 + 0.33 * (now + a).sin(),
                    3.6 * (1. - u),
                    -2.1 + a.sin() * 1.14,
                );
                t.rotation = Quat::from_euler(EulerRot::XYZ, now + a, now, now * 1.6 + a);
            }
            Motion::Cat => {
                let f = (age(g.cat_start) / 3.3).min(1.);
                t.translation = LUNA
                    .lerp(at(-8.24, 0., 2.95), (f * 2.6).min(1.))
                    .lerp(at(-8.25, 0., -2.85), ((f - 0.39) * 1.64).max(0.));
                t.translation.y = 0.05 + 0.30 * (f * PI * 7.).sin().abs();
                t.rotation = Quat::from_rotation_y(
                    (game.feet.x - t.translation.x).atan2(game.feet.z - t.translation.z),
                );
            }
            Motion::Frog => {
                let f = age(g.frog_start);
                let u = (f / 0.55).min(1.) * (1. - ((f - 1.35) / 0.55).clamp(0., 1.));
                let spot = POND + Vec3::new(0., 0.12, 0.);
                t.translation =
                    spot.lerp(game.feet + Vec3::Y * 1.39, u) + Vec3::Y * (u * (1. - u) * 3.4);
            }
            Motion::Rabbit(base) => {
                let near = game.feet.xz().distance(base.xz()) < 2.6;
                let leap = if near {
                    (now * 5. + base.x).sin().abs()
                } else {
                    0.
                };
                t.translation = base + Vec3::new(0.16 * leap, 0.44 * leap, 0.);
                t.rotation = Quat::from_rotation_z(0.14 * leap);
            }
            Motion::Carrot => {
                let f = if game.awake() {
                    game.magic.age(Wonder::Roots, game.tick).unwrap_or(0) as f32 * 0.01
                } else {
                    age(g.carrot_start)
                };
                let up = ((f * 3.1).min(1.) * (1. - ((f - 1.35) * 2.8).clamp(0., 1.))).powi(2);
                t.translation.y = 0.14 + up * 1.48;
                // Keep the carrot beside the landing spot even for a centre hit.
                t.translation.x = CARROT.x
                    + if game.awake() && game.magic.impact.is_some_and(|(_, p)| p.x < CARROT.x) {
                        up * 0.94
                    } else if game.awake() {
                        -up * 0.94
                    } else {
                        0.
                    };
                t.rotation = Quat::from_rotation_z(up * 0.26 * (now * 8.).sin());
                t.scale = Vec3::splat(0.66 + up * 1.22);
            }
            Motion::Cup(base) => {
                let f = if game.awake() {
                    game.magic.age(Wonder::Picnic, game.tick).unwrap_or(0) as f32 * 0.01
                } else {
                    age(g.picnic_start)
                };
                let u = (f * PI / 1.7).min(PI).sin();
                t.translation = base + Vec3::new((PICNIC.x - base.x) * 0.7, 0.62, 0.) * u;
                t.rotation = Quat::from_rotation_z((PICNIC.x - base.x) * u * 0.7);
            }
            Motion::Butterfly(p) => {
                let rise = (2.6 - p.xz().distance(game.feet.xz())).max(0.);
                t.translation = p + Vec3::new(
                    0.47 * (now * 2. + p.z).sin(),
                    rise * 0.5 + 0.18 * (now * 3. + p.x).sin(),
                    0.,
                );
                t.scale.x = 0.3 + (now * 8. + p.x).sin().abs() * 0.7;
            }
        }
    }
}

fn object(k: &mut Kit, name: &'static str, at: Vec3, part: Motion) {
    let e = k.group(name, at);
    k.commands.entity(e).insert(part);
}
// The same cupped petal mesh is instanced by both sizes of animated flower.
// The central fold catches light from either side as the bloom opens.
pub(super) fn petal() -> Mesh {
    use bevy::{
        asset::RenderAssetUsages, mesh::Indices, render::render_resource::PrimitiveTopology,
    };
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for row in 0..=14 {
        let v = row as f32 / 14.;
        let width = (PI * v).sin().max(0.).powf(0.55) * (0.18 + 0.26 * v) + 0.002;
        for col in 0..=8 {
            let u = (col as f32 - 4.) / 4.;
            let z = 0.15 * v * v + 0.09 * u * u - 0.04 * (PI * v).sin();
            positions.push([
                u * width,
                0.06 + 0.91 * v - 0.06 * (1. - u.abs()) * v.powi(8),
                z,
            ]);
            let tint = 0.65 + 0.52 * v + 0.06 * (u * 11.).cos();
            colors.push([tint, tint, tint, 1.]);
            if col > 0 && row > 0 {
                let i = row * 9 + col;
                indices.extend_from_slice(&[i - 10, i - 9, i, i - 10, i, i - 1]);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

fn bloom(k: &mut Kit, p: Vec3, r: f32, c: u32) {
    let paint = k
        .petal_colors
        .entry(c)
        .or_insert_with(|| {
            k.paints.add(StandardMaterial {
                base_color: colour(c),
                perceptual_roughness: 0.89,
                cull_mode: None,
                double_sided: true,
                ..default()
            })
        })
        .clone();
    for j in 0..9 {
        let a = TAU * j as f32 / 9.;
        let size = r * (1. + 0.07 * (3. * a).sin());
        let e = k.form(
            k.petal.clone(),
            p,
            Vec3::splat(size),
            c,
            Quat::from_rotation_z(a) * Quat::from_rotation_x(0.11 * (5. * a).sin()),
        );
        k.commands.entity(e).insert(MeshMaterial3d(paint.clone()));
        let ray = vec3(-a.sin(), a.cos(), 0.);
        k.round(
            p + ray * 0.205 * r + Vec3::Z * 0.153 * r,
            r * 0.076,
            0xffdb73,
        );
    }
    k.oval(p + Vec3::Z * r * 0.084, vec3(0.39, 0.39, 0.26) * r, GOLD);
}
pub(super) fn build(k: &mut Kit) {
    k.parent = None;
    // The exported garden is centred at garden::X. These gameplay
    // colliders stay independent of the grass and the sculpted trunk.
    k.solid(at(0., -0.16, 0.), Vec3::new(20., 0.32, 16.));
    // Sunlit terrace and a small heart gate back to the bedroom.
    for i in 0..7 {
        k.block(
            at(0., 0.012, 5.3 + 0.36 * i as f32),
            Vec3::new(4.5, 0.048, 0.345),
            [0xe0a065, 0xf2bd80][i % 2],
        );
    }
    for s in [-1., 1.] {
        k.block(
            GATE + Vec3::new(s * 1.37, 0.44, 0.49),
            Vec3::new(0.25, 0.88, 0.25),
            WHITE,
        );
        k.round(GATE + Vec3::new(s * 1.37, 0.99, 0.49), 0.31, GOLD);
        k.heart(GATE + Vec3::new(s * 1.37, 0.51, 0.65), 0.26, PINK);
    }
    tree(k);
    corners(k);
    enchanted::build(k);
    super::lumies::build(k);
    k.parent = None;
}
fn tree(k: &mut Kit) {
    k.parent = None;
    k.solid(TREE, Vec3::new(1.63, 5.4, 1.52));
    for side in [-1., 1.] {
        let root = k.oval(
            STONE + Vec3::new(side * 0.39, -0.46, -0.4),
            Vec3::new(0.46, 1.64, 0.55),
            0xba693f,
        );
        k.commands.entity(root).insert(Motion::Root(side));
    }
    for (x, y, z) in [
        (-2.51, 3.1, 0.88),
        (-1.64, 3.54, 1.48),
        (-0.88, 2.88, 1.27),
        (0.14, 3.52, 1.44),
        (0.81, 2.93, 1.19),
        (1.49, 3.97, 1.47),
        (2.28, 3.16, 1.),
        (2.85, 3.78, 0.93),
        (-0.67, 4.32, 1.41),
    ] {
        let p = TREE + Vec3::new(x, y, z);
        k.heart(p, 0.47, 0xf64542);
        k.round(p - Vec3::Y * 0.03, 0.4, 0xe83940);
        k.round(p + Vec3::new(-0.083, 0.052, 0.16), 0.075, 0xffddb5);
        k.roll(
            p + Vec3::new(0.08, 0.233, 0.),
            Vec3::new(0.12, 0.24, 0.08),
            LEAF,
            -0.95,
        );
    }
    for (i, p) in CAPS.into_iter().enumerate() {
        k.parent = None;
        let seal = k.oval(p, Vec3::new(0.74, 0.085, 0.74), GOLD);
        k.commands.entity(seal).insert(Motion::Seal(i));
        for n in 0..7 {
            let star = k.round(
                p,
                0.195 - n as f32 * 0.018,
                if n % 2 == 0 { GOLD } else { COLOURS[i] },
            );
            k.commands.entity(star).insert(Motion::Trail(i, n));
        }
        let base = BUDS[i] - Vec3::Y * 0.22;
        k.oval(base, vec3(0.07, 0.54, 0.07), LEAF);
        for sign in [-1., 1.] {
            let at = base + vec3(0.14 * sign, -0.01, 0.);
            k.roll(at, vec3(0.17, 0.42, 0.1), LEAF, -sign * 0.98);
            k.roll(
                at + Vec3::Z * 0.05,
                vec3(0.012, 0.34, 0.012),
                0x92be60,
                -sign * 0.98,
            );
        }
        object(k, "garden.bud", BUDS[i], Motion::Bud(i));
        bloom(k, Vec3::ZERO, 0.5, COLOURS[i]);
    }
    for i in 0..14 {
        let a = i as f32 * TAU / 14.;
        object(
            k,
            "garden.heartflowers",
            at(a.cos() * 1.96, 0.19, -1.7 + a.sin() * 1.02),
            Motion::Blossom(i),
        );
        bloom(k, Vec3::ZERO, 0.22, [PINK, PETAL, WHITE][i % 3]);
    }
    k.parent = None;
    for i in 0..32 {
        let petal = k.oval(
            STONE,
            Vec3::new(0.064, 0.115, 0.025),
            [PETAL, PINK, WHITE][i % 3],
        );
        k.commands.entity(petal).insert(Motion::Petal(i));
    }
    object(k, "garden.herzstein", STONE, Motion::Stone);
    k.heart(Vec3::ZERO, 1.33, GOLD);
    k.heart(Vec3::Z * 0.063, 1.15, 0x64befb);
    k.heart(Vec3::Z * 0.14, 0.83, PINK);
    k.round(Vec3::new(-0.13, 0.12, 0.21), 0.107, WHITE);
    k.parent = None;
    for i in 0..10 {
        let e = k.round(STONE, 0.088, if i % 2 == 0 { WHITE } else { GOLD });
        k.commands.entity(e).insert(Motion::Ring(i));
    }
}

fn corners(k: &mut Kit) {
    // Shed, hedgerow and the hidden route behind it.
    k.solid(SHED, Vec3::new(3.12, 4.9, 2.35));
    k.block(SHED + Vec3::Y, Vec3::new(3., 2., 2.31), 0x51b9c3);
    for s in [-1., 1.] {
        k.form(
            k.cube.clone(),
            SHED + Vec3::new(s * 0.87, 2.27, 0.),
            Vec3::new(2.1, 0.22, 2.94),
            0xc43e62,
            Quat::from_rotation_z(-s * 0.45),
        );
        k.block(
            SHED + Vec3::new(s * 1.42, 1., 1.16),
            Vec3::new(0.15, 2., 0.17),
            WHITE,
        );
    }
    k.block(
        SHED + Vec3::new(0., 2.1, 0.),
        Vec3::new(1.6, 0.5, 2.3),
        0x51b9c3,
    );
    k.block(
        SHED + Vec3::new(0., 0.82, 1.19),
        Vec3::new(1.18, 1.65, 0.1),
        HONEY,
    );
    k.heart(SHED + Vec3::new(0., 1.19, 1.29), 0.45, BERRY);
    for j in 0..5 {
        k.oval(
            at(-7.3 + j as f32 * 0.59, 0., 2.),
            Vec3::new(1.26, 1.49, 1.12),
            LEAF,
        );
    }
    k.solid(at(-6.12, 0.33, 2.), Vec3::new(3.22, 0.66, 0.72));
    for i in 0..9 {
        k.oval(
            at(-8.37 + 0.14 * (i % 2) as f32, 0.01, 2.77 - i as f32 * 0.63),
            Vec3::new(0.55, 0.07, 0.42),
            0xffd69a,
        );
    }
    object(k, "garden.luna", LUNA, Motion::Cat);
    k.oval(Vec3::Y * 0.35, Vec3::new(0.59, 0.71, 0.77), 0x272339);
    k.round(Vec3::new(0., 0.77, 0.19), 0.76, 0x28213c);
    k.roll(
        Vec3::new(0.34, 0.48, -0.27),
        Vec3::new(0.154, 1., 0.15),
        0x28213c,
        -0.45,
    );
    for s in [-1., 1.] {
        k.form(
            k.cone.clone(),
            Vec3::new(s * 0.237, 1.076, 0.16),
            Vec3::new(0.29, 0.39, 0.29),
            0x28213c,
            Quat::IDENTITY,
        );
        k.round(Vec3::new(s * 0.147, 0.804, 0.52), 0.147, 0xa0ffe4);
        k.round(Vec3::new(s * 0.147, 0.804, 0.571), 0.077, INK);
    }
    k.round(Vec3::new(0., 0.697, 0.57), 0.09, PETAL);
    k.heart(Vec3::new(0., 0.36, 0.425), 0.19, GOLD);
    k.parent = None;
    k.oval(POND, Vec3::new(5.04, 0.099, 3.96), 0xffebad);
    k.oval(
        POND + Vec3::Y * 0.04,
        Vec3::new(4.65, 0.095, 3.73),
        0x43c5dd,
    );
    for offset in [
        Vec3::ZERO,
        Vec3::new(1.23, 0., 0.6),
        Vec3::new(-1., 0., -0.8),
    ] {
        let p = POND + offset + Vec3::Y * 0.104;
        k.oval(p, Vec3::new(0.95, 0.047, 0.76), LEAF);
        if offset != Vec3::ZERO {
            bloom(k, p + Vec3::Y * 0.16, 0.27, PETAL);
        }
    }
    object(k, "garden.frog", POND, Motion::Frog);
    k.oval(Vec3::Y * 0.21, Vec3::new(0.65, 0.44, 0.53), 0x8acb31);
    for s in [-1., 1.] {
        k.round(Vec3::new(s * 0.152, 0.385, 0.09), 0.211, WHITE);
        k.round(Vec3::new(s * 0.152, 0.388, 0.17), 0.104, INK);
        k.oval(
            Vec3::new(s * 0.27, 0.076, 0.13),
            Vec3::new(0.28, 0.16, 0.31),
            0x5ba937,
        );
    }
    k.parent = None;
    k.block(CARROT, Vec3::new(2.66, 0.14, 1.94), TIMBER);
    for i in 0..6 {
        let p = CARROT
            + Vec3::new(
                0.84 * (i % 3) as f32 - 0.84,
                0.13,
                if i < 3 { 0.64 } else { -0.64 },
            );
        k.round(p, 0.32, 0xff8a30);
        k.roll(p + Vec3::Y * 0.23, Vec3::new(0.17, 0.4, 0.21), LEAF, 0.35);
    }
    object(k, "garden.carrot", CARROT, Motion::Carrot);
    k.form(
        k.cone.clone(),
        Vec3::ZERO,
        Vec3::new(0.7, 1.51, 0.7),
        0xff8327,
        Quat::from_rotation_z(PI),
    );
    for s in [-1., 0., 1.] {
        k.roll(
            Vec3::new(s * 0.21, 0.99, 0.),
            Vec3::new(0.25, 0.83, 0.21),
            LEAF,
            -s * 0.54,
        );
    }
    for s in [-1., 1.] {
        let p = at(6.6 + s * 0.88, 0.025, -2.61 + s * 0.49);
        object(k, "garden.rabbit", p, Motion::Rabbit(p));
        k.round(Vec3::Y * 0.28, 0.56, WHITE);
        k.round(Vec3::new(0., 0.46, 0.15), 0.48, WHITE);
        for side in [-1., 1.] {
            k.roll(
                Vec3::new(side * 0.122, 0.8, 0.11),
                Vec3::new(0.155, 0.54, 0.12),
                WHITE,
                -side * 0.26,
            );
            k.round(Vec3::new(side * 0.086, 0.5, 0.36), 0.071, INK);
        }
        k.round(Vec3::new(0., 0.433, 0.394), 0.061, PINK);
        enchanted::hat(k, s);
        let p = p + Vec3::new(s * 0.14, 0.96, -0.36);
        object(k, "garden.meadow", p, Motion::Butterfly(p));
        k.butterfly(Vec3::ZERO, 0.31);
    }
    k.parent = None;
    for n in 0..24 {
        k.block(
            PICNIC
                + Vec3::new(
                    (n % 6) as f32 * 0.52 - 1.3,
                    0.031,
                    (n / 6) as f32 * 0.52 - 0.78,
                ),
            Vec3::new(0.52, 0.061, 0.52),
            if (n + n / 6) % 2 == 0 { PETAL } else { WHITE },
        );
    }
    k.oval(
        PICNIC + Vec3::Y * 0.14,
        Vec3::new(0.81, 0.15, 0.81),
        0x84b9ee,
    );
    k.round(PICNIC + Vec3::Y * 0.23, 0.34, 0xf17637);
    for s in [-1., 1.] {
        let p = PICNIC + Vec3::new(s * 0.84, 0.236, 0.);
        object(k, "garden.cup", p, Motion::Cup(p));
        k.form(
            k.disc.clone(),
            Vec3::ZERO,
            Vec3::new(0.42, 0.33, 0.42),
            if s > 0. { PINK } else { MINT },
            Quat::IDENTITY,
        );
        k.oval(Vec3::Y * 0.172, Vec3::new(0.35, 0.025, 0.35), TIMBER);
        k.round(Vec3::X * s * 0.22, 0.18, WHITE);
    }
}
