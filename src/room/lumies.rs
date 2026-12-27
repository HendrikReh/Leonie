//! A sleeping flower, a flying fish and a tiny button sprite.
use super::*;
use crate::{
    enchantment::DOOR,
    garden::{POND, TREE},
    heart::ease,
    lumies::{BUBBLE, Lumie, Lumie::*, TRIO},
};

const AQUA: u32 = 0x44e1fa;
const LILAC: u32 = 0xb293ff;

#[derive(Component)]
pub(crate) enum Effect {
    House,
    Glass,
    Ring,
    Friend(Lumie),
    Eyes(Lumie),
    Glint(usize),
    Burst(Lumie, usize),
    Ripple(usize),
}

fn root(k: &mut Kit, at: Vec3, effect: Effect) -> Entity {
    let id = k.group("garden.lumies", at);
    k.commands.entity(id).insert(effect);
    id
}

pub(super) fn build(k: &mut Kit) {
    // The birdhouse is scenery outside the jumping lane.
    root(k, BUBBLE + vec3(0., 0.17, -0.87), Effect::House);
    k.block(vec3(0., -0.91, 0.), vec3(0.13, 1.66, 0.14), 0x935434);
    k.block(Vec3::ZERO, vec3(1.02, 1.07, 0.73), 0xffbd54);
    k.block(vec3(0., -0.5, 0.15), vec3(1.3, 0.13, 1.16), 0x9b483b);
    for s in [-1., 1.] {
        k.form(
            k.cube.clone(),
            vec3(s * 0.34, 0.62, 0.),
            vec3(0.88, 0.13, 1.07),
            0x167695,
            Quat::from_rotation_z(-s * 0.51),
        );
        k.round(vec3(s * 0.41, -0.28, 0.36), 0.11, WHITE);
    }
    k.round(Vec3::Y * 0.5, 0.73, GOLD);
    k.oval(vec3(0., 0.11, 0.36), vec3(0.68, 0.68, 0.13), WHITE);
    k.oval(vec3(0., 0.11, 0.405), vec3(0.55, 0.55, 0.12), INK);
    k.heart(vec3(0., 0.64, 0.47), 0.29, PINK);

    root(k, BUBBLE, Effect::Glass);
    let glass = k.paints.add(StandardMaterial {
        base_color: Color::srgba(0.62, 0.94, 1., 0.14),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.14,
        ..default()
    });
    let shell = k.round(Vec3::ZERO, 1.34, WHITE);
    k.commands
        .entity(shell)
        .insert((MeshMaterial3d(glass), bevy::light::NotShadowCaster));
    k.roll(vec3(-0.31, 0.43, 0.39), vec3(0.28, 0.11, 0.08), WHITE, 0.53);
    k.round(vec3(-0.49, 0.29, 0.35), 0.112, WHITE);
    k.round(vec3(0.42, -0.22, 0.46), 0.083, WHITE);
    root(k, BUBBLE, Effect::Ring);
    for n in 0..18 {
        let a = TAU * n as f32 / 18.;
        k.round(
            vec3(a.cos(), a.sin(), 0.) * 0.76,
            if n % 3 == 0 { 0.12 } else { 0.064 },
            if n % 2 == 0 { GOLD } else { WHITE },
        );
    }
    for i in 0..13 {
        root(k, TREE, Effect::Glint(i));
        for a in [0., PI / 2.] {
            k.roll(
                Vec3::ZERO,
                vec3(0.07, 0.27, 0.09),
                if i % 2 == 0 { GOLD } else { WHITE },
                a,
            );
        }
    }
    for i in 0..3 {
        root(k, POND, Effect::Ripple(i));
        k.round(Vec3::ZERO, 0.15, AQUA);
        k.round(vec3(-0.03, 0.04, 0.053), 0.055, WHITE);
    }
    for who in TRIO {
        sprite(k, who);
        for i in 0..12 {
            root(k, Vec3::ZERO, Effect::Burst(who, i));
            k.heart(Vec3::ZERO, 0.16, [GOLD, WHITE, PINK, AQUA][i % 4]);
        }
    }
    k.parent = None;
}

fn sprite(k: &mut Kit, who: Lumie) {
    let body = root(k, Vec3::ZERO, Effect::Friend(who));
    let c = match who {
        Fips => GOLD,
        Blubbi => AQUA,
        Knoepfchen => LILAC,
    };
    k.oval(Vec3::ZERO, vec3(0.64, 0.63, 0.53), c);
    k.oval(vec3(0., -0.02, 0.102), vec3(0.56, 0.49, 0.37), WHITE);
    for s in [-1., 1.] {
        k.oval(
            vec3(s * 0.167, -0.046, 0.25),
            vec3(0.077, 0.047, 0.032),
            PETAL,
        );
        k.oval(vec3(s * 0.116, -0.28, 0.063), vec3(0.16, 0.115, 0.18), c);
        k.roll(
            vec3(s * 0.327, 0.019, 0.),
            vec3(0.215, 0.107, 0.128),
            c,
            s * 0.52,
        );
    }
    k.oval(vec3(0., -0.083, 0.285), vec3(0.082, 0.048, 0.035), BERRY);
    match who {
        Fips => {
            for i in 0..9 {
                let a = TAU * i as f32 / 9.;
                k.form(
                    k.ball.clone(),
                    vec3(a.cos() * 0.227, 0.26, a.sin() * 0.208),
                    vec3(0.37, 0.114, 0.188),
                    PINK,
                    Quat::from_rotation_y(-a),
                );
            }
            k.oval(Vec3::Y * 0.317, vec3(0.4, 0.17, 0.41), GOLD);
            k.roll(vec3(0.088, 0.44, 0.), vec3(0.25, 0.103, 0.12), MINT, 0.58);
        }
        Blubbi => {
            for s in [-1., 1.] {
                k.roll(
                    vec3(s * 0.081, 0.353, 0.),
                    vec3(0.15, 0.27, 0.12),
                    0x368fd8,
                    -s * 0.75,
                );
                k.roll(
                    vec3(s * 0.364, 0.08, -0.037),
                    vec3(0.27, 0.12, 0.09),
                    0x368fd8,
                    s * 0.74,
                );
            }
            k.round(vec3(-0.17, 0.41, 0.1), 0.096, WHITE);
        }
        Knoepfchen => {
            for s in [-1., 1.] {
                k.roll(
                    vec3(s * 0.16, 0.291, 0.),
                    vec3(0.183, 0.32, 0.14),
                    LILAC,
                    -s * 0.41,
                );
            }
            k.oval(vec3(0., 0.255, 0.173), vec3(0.35, 0.35, 0.11), BERRY);
            k.oval(vec3(0., 0.255, 0.201), vec3(0.29, 0.29, 0.1), PINK);
            for s in [-1., 1.] {
                for h in [-1., 1.] {
                    k.round(vec3(s * 0.046, 0.255 + h * 0.046, 0.246), 0.042, INK);
                }
            }
        }
    }
    let eyes = root(k, vec3(0., 0.032, 0.273), Effect::Eyes(who));
    k.commands.entity(eyes).insert(ChildOf(body));
    for s in [-1., 1.] {
        k.oval(Vec3::X * s * 0.102, vec3(0.067, 0.104, 0.054), INK);
        k.round(vec3(s * 0.102 - 0.011, 0.018, 0.024), 0.021, WHITE);
    }
}

fn source(who: Lumie) -> Vec3 {
    match who {
        Fips => BUBBLE,
        Blubbi => POND + vec3(-1.04, -0.12, 0.47),
        Knoepfchen => DOOR + vec3(0., 0.29, 0.17),
    }
}

// Read Ina's rendered transform after present() so Fips rides even the
// small bob of her steps and shrinks with her in the shed doorway.
pub(crate) fn animate(
    game: Res<Journey>,
    actors: Query<(&Part, &Transform), Without<Effect>>,
    mut items: Query<(&Effect, &mut Transform, &mut Visibility)>,
) {
    let Some(ina) = actors
        .iter()
        .find_map(|(part, t)| matches!(part, Part::Friend(Toy::Ina, _)).then_some(t))
    else {
        return;
    };
    let now = game.tick as f32 * 0.01;
    let rescued = &game.lumies;
    let age = |who| {
        rescued
            .age(who, game.tick)
            .map_or(100., |t| t as f32 * 0.01)
    };
    let bob = Vec3::Y * (0.075 * (now * 2.7).sin());
    let aim = game.aim_fips(game.magic.press.is_some())
        && game.friends.held.is_none()
        && game.goal != Goal::Hug;
    for (effect, mut t, mut vis) in &mut items {
        *vis = Visibility::Hidden;
        if !game.enchanted()
            && !(game.outside()
                && game.awake()
                && matches!(effect, Effect::Friend(_) | Effect::Eyes(_)))
        {
            continue;
        }
        let mut size = 1.;
        match *effect {
            Effect::House => {}
            Effect::Glass => {
                if rescued.has(Fips) {
                    if age(Fips) > 0.26 {
                        continue;
                    }
                    size = 1. + 0.29 * ease(age(Fips), 0., 0.26);
                }
                t.translation = BUBBLE + bob;
            }
            Effect::Ring => {
                if !aim {
                    continue;
                }
                t.translation = BUBBLE + bob;
                t.rotation = Quat::from_rotation_x(-0.48) * Quat::from_rotation_z(now * 1.35);
                size = 1. + 0.06 * (now * 4.).sin();
            }
            Effect::Ripple(i) => {
                if rescued.has(Blubbi) {
                    continue;
                }
                let u = (now * 0.61 + i as f32 / 3.).fract();
                t.translation =
                    source(Blubbi) + vec3(0.13 * (now * 4. + i as f32).sin(), 0.24 + u * 0.87, 0.);
                size = (u * PI).sin();
            }
            Effect::Glint(i) => {
                if !rescued.portal_ready() {
                    continue;
                }
                let a = PI * i as f32 / 12.;
                t.translation = TREE + vec3(1.89 * a.cos(), 0.53 + 2.06 * a.sin(), 1.19);
                size = ease(age(Fips), 1.3, 2.4) * (0.98 + 0.54 * (now * 3.1 - a * 4.).sin());
                t.rotation = Quat::from_rotation_z(now * 0.57 + a);
            }
            Effect::Eyes(who) => {
                let asleep = who == Fips && !rescued.has(who);
                t.scale.y = if asleep || (now + who as usize as f32 * 1.7) % 3.41 < 0.13 {
                    0.13
                } else {
                    1.
                };
                *vis = Visibility::Inherited;
                continue;
            }
            Effect::Burst(who, i) => {
                // Reuse the rescue hearts for a single circle around all three friends.
                if let Some(elapsed) = rescued.celebration(game.tick) {
                    let u = elapsed as f32 / 255.;
                    let a = (3 * i + who as usize) as f32 * TAU / 36. + u * 2.7;
                    t.translation = game.feet
                        + vec3(
                            2.04 * a.cos(),
                            0.45 + u * 1.93 + 0.29 * (3. * a).sin(),
                            1.14 * a.sin(),
                        );
                    size = (u * PI).sin().sqrt();
                    t.rotation = Quat::from_rotation_x(-0.4);
                    t.scale = Vec3::splat(size.max(0.001));
                    *vis = Visibility::Inherited;
                    continue;
                }
                let delay = if who == Knoepfchen { 1.63 } else { 0.23 };
                let u = (age(who) - delay) / 1.07;
                if !(0. ..1.).contains(&u) {
                    continue;
                }
                let a = TAU * i as f32 / 12. + u * 0.44;
                t.translation = source(who) + vec3(a.cos() * 1.34, 1.34 * a.sin() + 0.85, 0.52) * u;
                size = (PI * u).sin();
            }
            Effect::Friend(who) => {
                t.rotation = Quat::from_rotation_x(-0.38);
                if !rescued.has(who) {
                    match who {
                        Fips => {
                            t.translation = BUBBLE + bob;
                            t.rotation *= Quat::from_rotation_z(-0.28);
                        }
                        Blubbi => {
                            t.translation =
                                source(who) + Vec3::Y * (0.17 + 0.14 * (now * 2.).sin());
                            size = 0.82;
                        }
                        Knoepfchen => continue,
                    }
                } else {
                    let delay = if who == Knoepfchen { 1.63 } else { 0.21 };
                    let u = ease(age(who), delay, delay + 1.06);
                    let arc = 4. * u * (1. - u);
                    let dest = match who {
                        Fips => {
                            size = 1. - u + u * 0.64 * ina.scale.y;
                            let perch = ina.transform_point(Vec3::Y * 0.496);
                            size += 0.18 * game.arch_open();
                            game.fips_position(perch)
                        }
                        Blubbi | Knoepfchen => {
                            let side = if who == Blubbi { -1. } else { 1. };
                            let phase = now * 2.7 + side * 1.48;
                            let hop = game.heart.pulse.map_or(0., |(start, _)| {
                                (PI * ((game.tick - start) as f32 / 85.).min(1.)).sin()
                            });
                            size = ease(age(who), delay, delay + 0.33) * (0.81 + 0.33 * arc);
                            game.feet
                                + vec3(
                                    side * (1.33 + 0.14 * phase.cos()),
                                    1.31 + 0.13 * phase.sin() + 0.54 * hop,
                                    -0.14,
                                )
                        }
                    };
                    t.translation = (source(who) + bob).lerp(dest, u) + Vec3::Y * arc * 1.23;
                    t.rotation *= Quat::from_rotation_z(
                        0.14 * (now * 3.6 + who as usize as f32).sin() + u * TAU,
                    );
                }
            }
        }
        if size > 0.001 {
            t.scale = Vec3::splat(size);
            *vis = Visibility::Inherited;
        }
    }
}
