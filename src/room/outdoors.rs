use super::*;
use crate::enchantment::Wonder;
use crate::garden::*;
use crate::{
    glide,
    heart::{self, ease},
    motes::Halo,
};

const COLOURS: [u32; 3] = [0xe74476, 0x378fe0, 0xff9637];
/// Axle of the sails in art/garten/build.py
const MILL: Vec3 = at(-9.5, 9.9, -31.1);
const LIGHTS: [Vec3; 3] = [
    vec3(1., 0.30, 0.52),
    vec3(0.32, 0.66, 1.),
    vec3(1., 0.62, 0.22),
];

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
    /// Turns with the wind: speed and phase
    Spin(f32, f32),
    Swing(f32),
}
pub(crate) fn animate(
    game: Res<Journey>,
    mut items: Query<(&Motion, &mut Transform, &mut Visibility), Without<Part>>,
) {
    if !matches!(
        game.location().place,
        crate::location::Place::Garden | crate::location::Place::Home
    ) {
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
                let wave = game.heart.pulse.map_or(0., |wave| {
                    let distance = t.translation.xz().distance(wave.origin.xz());
                    let radius = wave.mode.radius;
                    if distance > radius {
                        return 0.;
                    }
                    let since =
                        age(Some(wave.start)) - distance * (wave.duration as f32 * 0.01) / radius;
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
            // She has moved to the Heart Tree.
            Motion::Cat if game.passage.luna => *vis = Visibility::Hidden,
            Motion::Cat => {
                let f = (age(g.cat_start) / 3.3).min(1.);
                t.translation = LUNA
                    .lerp(at(-8.24, 0., 2.95), (f * 2.6).min(1.))
                    .lerp(at(-8.25, 0., -2.85), ((f - 0.39) * 1.64).max(0.));
                t.translation.y = 0.05 + 0.30 * (f * PI * 7.).sin().abs();
                t.rotation = Quat::from_rotation_y(
                    (game.player.feet.x - t.translation.x)
                        .atan2(game.player.feet.z - t.translation.z),
                );
            }
            Motion::Frog => {
                let f = age(g.frog_start);
                let u = (f / 0.55).min(1.) * (1. - ((f - 1.35) / 0.55).clamp(0., 1.));
                let spot = POND + Vec3::new(0., 0.12, 0.);
                t.translation = spot.lerp(game.player.feet + Vec3::Y * 1.39, u)
                    + Vec3::Y * (u * (1. - u) * 3.4);
            }
            Motion::Rabbit(base) => {
                let near = game.player.feet.xz().distance(base.xz()) < 2.6;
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
            Motion::Spin(speed, phase) => {
                let gust = 0.6 * (now * 0.31 + phase).sin() / 0.31;
                t.rotation = Quat::from_rotation_z(-speed * (now + gust) + phase);
            }
            Motion::Swing(phase) => {
                let a = 0.13 + 0.07 * (now * 0.23 + phase).sin();
                t.rotation = Quat::from_rotation_x(a * (now * 1.75 + phase).sin())
                    * Quat::from_rotation_z(0.03 * (now * 0.9 + phase).sin());
            }
            Motion::Butterfly(p) => {
                let rise = (2.6 - p.xz().distance(game.player.feet.xz())).max(0.);
                t.translation = p + Vec3::new(
                    0.47 * (now * 2. + p.z).sin(),
                    rise * 0.5 + 0.18 * (now * 3. + p.x).sin(),
                    0.16 * (now * 1.3 + p.z).cos(),
                );
                t.rotation = Quat::from_rotation_z(0.25 * (now * 1.7 + p.x).sin())
                    * Quat::from_rotation_x(-0.35);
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

fn glow(k: &mut Kit, e: Entity, color: Vec3, size: f32, strength: f32) {
    k.commands.entity(e).insert(Halo {
        color,
        size,
        strength,
    });
}
pub(super) fn build(k: &mut Kit) {
    k.parent = None;
    // The exported garden is centred at garden::ORIGIN. These gameplay
    // colliders stay independent of the grass and the sculpted trunk.
    for &(p, size) in GARDEN_SOLIDS {
        k.solid(p, size);
    }
    k.area = Some(
        k.commands
            .spawn((
                Name::new("garden.props"),
                Transform::IDENTITY,
                Visibility::Inherited,
                passage::PartFx::GardenScenery,
            ))
            .id(),
    );
    tree(k);
    corners(k);
    k.area = None;
    enchanted::build(k);
    super::lumies::build(k);
    k.parent = None;
}
fn tree(k: &mut Kit) {
    k.parent = None;
    for (side, name) in [(-1., "WurzelL"), (1., "WurzelR")] {
        let root = k.prop(
            name,
            Transform::from_translation(STONE + Vec3::new(side * 0.39, -0.46, -0.4)),
        );
        k.commands.entity(root).insert(Motion::Root(side));
    }
    for (i, (x, y, z)) in [
        (-2.51, 3.1, 0.88),
        (-1.64, 3.54, 1.48),
        (-0.88, 2.88, 1.27),
        (0.14, 3.52, 1.44),
        (0.81, 2.93, 1.19),
        (1.49, 3.97, 1.47),
        (2.28, 3.16, 1.),
        (2.85, 3.78, 0.93),
        (-0.67, 4.32, 1.41),
    ]
    .into_iter()
    .enumerate()
    {
        k.prop(
            "Apfel",
            Transform::from_translation(TREE + Vec3::new(x, y, z + 0.12))
                .with_rotation(Quat::from_euler(EulerRot::YXZ, i as f32 * 2.1, 0.12, 0.1)),
        );
    }
    let names = ["BlüteRot", "BlüteBlau", "BlüteGelb"];
    for (i, p) in CAPS.into_iter().enumerate() {
        k.parent = None;
        let seal = k.form(
            k.ring.clone(),
            p,
            Vec3::new(0.44, 0.35, 0.44),
            COLOURS[i],
            Quat::IDENTITY,
        );
        k.light(seal, COLOURS[i], 2.2);
        glow(k, seal, LIGHTS[i], 1.05, 0.42);
        k.commands.entity(seal).insert(Motion::Seal(i));
        for n in 0..7 {
            let size = 0.195 - n as f32 * 0.018;
            let star = k.round(p, size * 0.55, WHITE);
            k.light(star, COLOURS[i], 2.6);
            glow(k, star, LIGHTS[i], size * 2.6, 0.75);
            k.commands.entity(star).insert(Motion::Trail(i, n));
        }
        k.prop("Blütenstiel", Transform::from_translation(BUDS[i]));
        object(k, "garden.bud", BUDS[i], Motion::Bud(i));
        k.prop(names[i], Transform::IDENTITY);
    }
    for i in 0..14 {
        let a = i as f32 * TAU / 14.;
        object(
            k,
            "garden.heartflowers",
            at(a.cos() * 1.96, 0.19, -1.7 + a.sin() * 1.02),
            Motion::Blossom(i),
        );
        k.prop(
            ["BlütePink", "BlüteRosa", "BlüteWeiß"][i % 3],
            Transform::from_rotation(Quat::from_rotation_x(-0.35)).with_scale(Vec3::splat(0.46)),
        );
    }
    k.parent = None;
    k.stuff = "blüte";
    for i in 0..32 {
        let petal = k.form(
            k.petal.clone(),
            STONE,
            Vec3::splat(0.17),
            [PETAL, PINK, WHITE][i % 3],
            Quat::IDENTITY,
        );
        k.commands.entity(petal).insert(Motion::Petal(i));
    }
    k.stuff = "filz";
    let stone = k.group("garden.herzstein", STONE);
    k.commands.entity(stone).insert(Motion::Stone);
    k.prop("Herzstein", Transform::from_scale(Vec3::splat(1.1)));
    glow(k, stone, vec3(0.45, 0.70, 1.), 2.3, 0.62);
    k.parent = None;
    for i in 0..10 {
        let e = k.round(STONE, 0.055, WHITE);
        k.light(e, if i % 2 == 0 { WHITE } else { GOLD }, 2.6);
        glow(k, e, [glide::PEARL, glide::GOLD][i % 2], 0.30, 0.7);
        k.commands.entity(e).insert(Motion::Ring(i));
    }
}

fn corners(k: &mut Kit) {
    // Shed, hedgerow and the hidden route behind it are part of the scenery.
    object(k, "garden.luna", LUNA, Motion::Cat);
    k.prop("Luna", Transform::IDENTITY);
    k.parent = None;
    for (n, offset) in [
        Vec3::ZERO,
        Vec3::new(1.23, 0., 0.6),
        Vec3::new(-1., 0., -0.8),
        Vec3::new(1.55, 0., -0.35),
        Vec3::new(-0.35, 0., 1.25),
    ]
    .into_iter()
    .enumerate()
    {
        let p = POND + offset + Vec3::Y * 0.104;
        let size = if n < 3 { 1. } else { 0.62 };
        k.prop(
            "Seerosenblatt",
            Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_y(n as f32 * 2.2))
                .with_scale(Vec3::splat(size)),
        );
        if n == 1 || n == 2 {
            k.prop(
                "Seerose",
                Transform::from_translation(p + Vec3::Y * 0.03).with_scale(Vec3::splat(0.95)),
            );
        }
    }
    object(k, "garden.frog", POND, Motion::Frog);
    k.prop("Frosch", Transform::IDENTITY);
    k.parent = None;
    k.prop("Beet", Transform::from_translation(CARROT));
    object(k, "garden.carrot", CARROT, Motion::Carrot);
    k.prop("Karotte", Transform::IDENTITY);
    for s in [-1., 1.] {
        let p = at(6.6 + s * 0.88, 0.025, -2.61 + s * 0.49);
        object(k, "garden.rabbit", p, Motion::Rabbit(p));
        k.prop(
            "Hase",
            Transform::from_rotation(Quat::from_rotation_y(-s * 0.35)),
        );
        enchanted::hat(k, s);
        let p = p + Vec3::new(s * 0.14, 0.96, -0.36);
        object(k, "garden.meadow", p, Motion::Butterfly(p));
        k.butterfly(if s > 0. { "FalterBlau" } else { "FalterGelb" }, 0.31);
    }
    // The wind plays with the mill, the pinwheels, the swing and the bunting.
    object(k, "garden.mill", MILL, Motion::Spin(0.55, 0.));
    k.prop("Mühlrad", Transform::IDENTITY);
    for (i, (x, z)) in [
        (-8.15, 1.35),
        (-4.95, -0.75),
        (-7.85, -0.95),
        (3.2, 6.1),
        (6.95, 5.85),
    ]
    .into_iter()
    .enumerate()
    {
        let p = at(x, 0.75, z);
        k.parent = None;
        k.prop("Windradstab", Transform::from_translation(p));
        object(
            k,
            "garden.pinwheel",
            p,
            Motion::Spin(3.2 + i as f32 * 0.4, i as f32),
        );
        k.prop(["Windrad1", "Windrad2"][i % 2], Transform::IDENTITY);
    }
    object(
        k,
        "garden.swing",
        TREE + vec3(2.62, 2.72, 0.62),
        Motion::Swing(0.),
    );
    k.prop("Schaukel", Transform::IDENTITY);
    // More butterflies visit the flowers.
    for (i, (x, z)) in [
        (-2.4, 2.9),
        (2.7, 3.6),
        (-5.6, -1.6),
        (3.9, -3.4),
        (-1.9, -0.4),
    ]
    .into_iter()
    .enumerate()
    {
        let p = at(x, 0.85 + 0.12 * (i % 3) as f32, z);
        object(k, "garden.meadow", p, Motion::Butterfly(p));
        k.butterfly(["FalterRosa", "FalterGelb", "FalterBlau"][i % 3], 0.26);
    }
    // Two of them live in the roses of the arch.
    for (i, x) in [9.5, 11.3].into_iter().enumerate() {
        let p = at(x, 1.7 + 0.4 * i as f32, -0.4 - 0.9 * i as f32);
        object(k, "garden.meadow", p, Motion::Butterfly(p));
        k.butterfly(["FalterBlau", "FalterRosa"][i], 0.28);
    }
    k.parent = None;
    k.prop("Picknick", Transform::from_translation(PICNIC));
    for s in [-1., 1.] {
        let p = PICNIC + Vec3::new(s * 0.84, 0.236, 0.);
        object(k, "garden.cup", p, Motion::Cup(p));
        k.prop(
            if s > 0. { "TassePink" } else { "TasseMint" },
            Transform::IDENTITY,
        );
    }
}
