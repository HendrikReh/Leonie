//! Little performances that only appear after the awakening.
use super::*;
use crate::{
    enchantment::{Wonder::*, *},
    garden::*,
    heart::ease,
};

#[derive(Component)]
pub(crate) enum Effect {
    Flower,
    Face(usize),
    Bubble(usize),
    Crown(Wonder),
    Beacon(Wonder),
    Sign(f32),
    Hatch,
    Spark(usize),
    Hat,
    Landing(usize),
    Aim,
    Spring(usize),
    Tea,
}
fn group(k: &mut Kit, at: Vec3, effect: Effect) {
    let e = k.group("garden.magic", at);
    k.commands.entity(e).insert(effect);
}
fn glow(k: &mut Kit, e: Entity, colour_hex: u32) {
    let light = k.paints.add(StandardMaterial {
        base_color: colour(colour_hex),
        unlit: true,
        ..default()
    });
    k.commands.entity(e).insert(MeshMaterial3d(light));
}

pub(super) fn hat(k: &mut Kit, side: f32) {
    let rabbit = k.parent.unwrap();
    group(k, Vec3::Y * 0.75, Effect::Hat);
    k.commands.entity(k.parent.unwrap()).insert(ChildOf(rabbit));
    let c = if side > 0. { 0x8364ef } else { PINK };
    k.oval(Vec3::ZERO, vec3(0.82, 0.09, 0.67), c);
    k.form(
        k.disc.clone(),
        Vec3::Y * 0.14,
        vec3(0.48, 0.28, 0.5),
        c,
        Quat::IDENTITY,
    );
    k.form(
        k.disc.clone(),
        Vec3::Y * 0.08,
        vec3(0.5, 0.075, 0.51),
        GOLD,
        Quat::IDENTITY,
    );
    k.heart(vec3(-0.07, 0.1, 0.25), 0.17, WHITE);
    k.parent = Some(rabbit);
}

pub(super) fn build(k: &mut Kit) {
    group(k, FLOWER, Effect::Flower);
    k.oval(Vec3::Y * 0.16, vec3(0.19, 0.36, 0.19), MINT);
    for i in 0..9 {
        let a = i as f32 * TAU / 9.;
        k.form(
            k.ball.clone(),
            vec3(a.sin() * 0.32, 0.28, a.cos() * 0.32),
            vec3(0.29, 0.16, 0.59),
            if i % 2 == 0 { PINK } else { PETAL },
            Quat::from_rotation_y(a) * Quat::from_rotation_x(-0.3),
        );
    }
    k.oval(Vec3::Y * 0.28, vec3(0.53, 0.23, 0.53), GOLD);
    for (i, p) in BUDS.into_iter().enumerate() {
        group(k, p + Vec3::Z * 0.24, Effect::Face(i));
        for s in [-1., 1.] {
            k.round(vec3(s * 0.071, 0.067, 0.), 0.042, INK);
        }
        k.oval(vec3(0., -0.042, 0.), vec3(0.086, 0.1, 0.035), BERRY);
    }
    let glass = k.paints.add(StandardMaterial {
        base_color: Color::srgba(0.56, 0.93, 1., 0.38),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.09,
        ..default()
    });
    for i in 0..13 {
        group(k, POND, Effect::Bubble(i));
        let sphere = k.round(Vec3::ZERO, 1., 0x99ccff);
        k.commands
            .entity(sphere)
            .insert((MeshMaterial3d(glass.clone()), bevy::light::NotShadowCaster));
        let shine = k.oval(vec3(-0.21, 0.31, 0.32), vec3(0.21, 0.11, 0.08), WHITE);
        glow(k, shine, WHITE);
        k.round(vec3(-0.34, 0.16, 0.33), 0.085, WHITE);
        k.heart(
            vec3(0., 0., 0.22),
            0.38,
            if i % 2 == 0 { PETAL } else { GOLD },
        );
    }
    group(k, DOOR, Effect::Hatch);
    for (z, d, c) in [(0., 0.81, GOLD), (0.04, 0.67, 0x563460), (0.08, 0.53, INK)] {
        k.oval(vec3(0., 0.29, z), vec3(d, d, 0.12), c);
    }
    for side in [-1., 1.] {
        group(k, DOOR + vec3(side * 0.97, 1., 0.), Effect::Sign(side));
        k.heart(Vec3::ZERO, 0.43, GOLD);
        k.heart(Vec3::Z * 0.043, 0.33, PINK);
        for n in 0..9 {
            let a = n as f32 * TAU / 9.;
            k.round(vec3(a.cos(), a.sin(), 0.) * 0.38, 0.07, WHITE);
        }
    }
    group(k, PICNIC, Effect::Tea);
    k.heart(Vec3::ZERO, 0.47, PINK);
    for side in [-1., 1.] {
        k.heart(vec3(side * 0.38, 0.18, 0.), 0.22, WHITE);
    }
    for (i, w) in ALL.into_iter().enumerate() {
        let x = (i as f32 - 3.) * 0.52;
        group(
            k,
            TREE + vec3(x, 1.69 + x * x * 0.16, 1.39),
            Effect::Crown(w),
        );
        let jewel = k.round(Vec3::ZERO, 0.45, 0x712e51);
        glow(k, jewel, 0xffcb58);
        k.heart(
            Vec3::Z * 0.22,
            0.32,
            if i % 2 == 0 { PINK } else { 0x4abef6 },
        );
        k.round(vec3(-0.07, 0.047, 0.26), 0.055, WHITE);
        group(k, w.point(), Effect::Beacon(w));
        k.heart(Vec3::ZERO, 0.34, GOLD);
        k.heart(Vec3::Z * 0.035, 0.25, PINK);
        for side in [-1., 1.] {
            k.roll(
                vec3(side * 0.21, 0.06, 0.),
                vec3(0.18, 0.09, 0.07),
                WHITE,
                side * 0.55,
            );
        }
    }
    group(k, Vec3::ZERO, Effect::Aim);
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let e = k.round(vec3(a.cos(), 0., a.sin()) * 0.74, 0.086, GOLD);
        glow(k, e, if i % 2 == 0 { 0xffe691 } else { 0xff9bdb });
    }
    for (i, p) in CAPS.into_iter().enumerate() {
        group(k, p, Effect::Spring(i));
        for n in 0..3 {
            for side in [-1., 1.] {
                k.roll(
                    vec3(side * 0.065, n as f32 * 0.16, 0.),
                    vec3(0.18, 0.06, 0.05),
                    WHITE,
                    -side * 0.55,
                );
            }
        }
    }
    for i in 0..14 {
        group(k, Vec3::ZERO, Effect::Landing(i));
        k.round(Vec3::ZERO, 0.14, if i % 2 == 0 { WHITE } else { GOLD });
        group(k, Vec3::ZERO, Effect::Spark(i));
        k.heart(Vec3::ZERO, 0.18, [PETAL, PINK, 0x67dbff, GOLD][i % 4]);
    }
    k.parent = None;
}

pub(crate) fn animate(
    game: Res<Journey>,
    mut items: Query<(&Effect, &mut Transform, &mut Visibility)>,
) {
    let m = &game.magic;
    let now = game.tick as f32 * 0.01;
    let age = |w| m.age(w, game.tick).map_or(100., |t| t as f32 * 0.01);
    let dance = age(Flowers);
    let target = game.aim(game.magic.press.is_some());
    for (e, mut t, mut vis) in &mut items {
        *vis = Visibility::Hidden;
        if !game.enchanted() {
            continue;
        }
        let mut size = 1.;
        match *e {
            Effect::Flower => {
                let dip = (ease(dance, 0.26, 0.74) - ease(dance, 0.74, 0.9)) * 0.49;
                t.scale = vec3(1. + dip * 0.5, 1. - dip, 1. + dip * 0.5);
                t.rotation = Quat::from_rotation_y(now * 0.62);
                *vis = Visibility::Inherited;
                continue;
            }
            Effect::Face(i) => {
                let u = (dance - i as f32 * 0.67).clamp(0., 0.65);
                size = 0.81 + 0.38 * (u * PI / 0.65).sin();
            }
            Effect::Hat => {
                if !m.knows(Hats) {
                    continue;
                }
                let u = age(Hats);
                size = ease(u, 0., 0.37);
                t.translation.y = 0.72 + 0.8 * (1. - u).max(0.) * (u * 6.).sin().abs();
                t.rotation = Quat::from_rotation_z(0.16 + u.min(1.) * TAU);
            }
            Effect::Bubble(i) => {
                let phase = i as f32 * 2.4;
                let u = (i as f32 * 0.37 + now * 0.26).fract();
                let pop = age(Bubbles);
                let burst = if pop < 1.6 {
                    (PI * pop / 1.6).sin()
                } else {
                    0.
                };
                let radius = 1.28 + 0.32 * (phase + now).cos() + burst;
                t.translation = POND
                    + vec3(
                        phase.cos() * radius,
                        0.22 + 1.68 * u + 0.66 * burst,
                        phase.sin() * radius * 0.86,
                    );
                size = (0.25 + 0.28 * (phase.sin().abs()) + 0.31 * burst) * (PI * u).sin().sqrt();
            }
            Effect::Crown(w) => {
                let x = (w as usize as f32 - 3.) * 0.52;
                t.translation.y = 1.69 + x * x * 0.16 + game.arch_open() * (1.17 - x * x * 0.31);
                t.translation.z = TREE.z + 1.39 + game.arch_open() * 0.32;
                if !m.knows(w) {
                    continue;
                }
                size = 1. + 0.10 * (now * 3. + t.translation.x * 4.).sin();
                if let Some(tick) = m.finale(game.tick) {
                    let u = (tick as f32 * 0.01 - w as usize as f32 * 0.12).max(0.);
                    size += 0.35 * (u * 5.).sin().max(0.).powi(3);
                }
                t.rotation = Quat::from_rotation_x(-0.36);
            }
            Effect::Sign(side) => {
                if !m.knows(Door) || age(Door) < 1.17 {
                    continue;
                }
                size = ease(age(Door), 1.17, 1.69);
                t.rotation = Quat::from_rotation_z(side * 0.27 * (now * 3.).sin());
            }
            Effect::Hatch => {}
            Effect::Spark(i) => {
                if let Some(tick) = m.finale(game.tick).filter(|age| *age > 160) {
                    let u = ((tick - 160) as f32 * 0.004 + i as f32 * 0.071).fract();
                    let a = i as f32 * 2.4;
                    t.translation = game.feet + vec3(2.2 * a.cos(), 3.4 * u, 1.35 * a.sin());
                    size = (u * PI).sin();
                    t.rotation = Quat::from_rotation_z(a.sin() * 0.32);
                    t.scale = Vec3::splat(size.max(0.001));
                    *vis = Visibility::Inherited;
                    continue;
                }
                let Some((w, elapsed)) = m.recent(game.tick) else {
                    continue;
                };
                let u = elapsed as f32 / 160.;
                let a = i as f32 * TAU / 14. + u * 2.;
                let source = if w == Spring {
                    CAPS[m.sprung_from]
                } else {
                    w.point()
                };
                t.translation = source
                    + vec3(
                        u * a.cos() * 1.7,
                        0.34 + 2.6 * u + 0.28 * (a * 3.).sin(),
                        u * a.sin() * 1.7,
                    );
                size = (PI * u).sin();
            }
            Effect::Beacon(w) => {
                if m.knows(w) || game.passage.start.is_some() {
                    continue;
                }
                t.translation.y = if w == Spring { 2.1 } else { 1.49 }
                    + 0.11 * (now * 3. + w as usize as f32).sin();
                t.rotation = Quat::from_rotation_x(-0.44);
            }
            Effect::Landing(i) => {
                let Some((tick, p)) = m.impact else {
                    continue;
                };
                let u = (game.tick - tick) as f32 / 62.;
                if u >= 1. {
                    continue;
                }
                let a = i as f32 * TAU / 14.;
                t.translation = p + vec3(
                    u * a.cos() * 1.7,
                    0.08 + 1.5 * u * (1. - u),
                    u * a.sin() * 1.7,
                );
                size = 1. - u;
            }
            Effect::Aim => {
                if game.passage.start.is_some() || game.aim_fips(game.magic.press.is_some()) {
                    continue;
                }
                let Some(w) = target else {
                    continue;
                };
                if game.friends.held.is_some() || game.goal == Goal::Hug {
                    continue;
                }
                t.translation = w.point() + Vec3::Y * 0.12;
                size = if w == Hats { 1.9 } else { 1. };
                t.rotation = Quat::from_rotation_y(now * 1.6);
            }
            Effect::Spring(i) => {
                let u = (now * 1.85 + i as f32 * 0.32).fract();
                t.translation.y = CAPS[i].y + 0.15 + u * 0.42;
                size = (u * PI).sin();
            }
            Effect::Tea => {
                let u = age(Picnic);
                if u > 4. {
                    continue;
                }
                t.translation.y = 0.52 + u * 0.43;
                size = (u * PI / 4.).sin();
            }
        }
        if size > 0.001 {
            t.scale = Vec3::splat(size);
            *vis = Visibility::Inherited;
        }
    }
}
