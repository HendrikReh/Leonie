//! A sleeping flower, a flying fish and a tiny button sprite.
use super::*;
use crate::{
    enchantment::DOOR,
    garden::{POND, TREE},
    glide,
    heart::ease,
    lumies::{BUBBLE, Lumie, Lumie::*, TRIO},
    motes::{Halo, Soap},
    props::Asleep,
};

const AQUA: u32 = 0x44e1fa;

#[derive(Component)]
pub(crate) enum Effect {
    House,
    Glass,
    Ring,
    Friend(Lumie),
    Glint(usize),
    Burst(Lumie, usize),
    Ripple(usize),
}

#[derive(Component)]
pub(crate) struct Sleeper(Lumie);

fn root(k: &mut Kit, at: Vec3, effect: Effect) -> Entity {
    let id = k.group("garden.lumies", at);
    k.commands.entity(id).insert(effect);
    id
}

pub(super) fn build(k: &mut Kit) {
    // The birdhouse is scenery outside the jumping lane.
    root(k, BUBBLE + vec3(0., 0.17, -0.87), Effect::House);
    k.prop("Vogelhaus", Transform::IDENTITY);
    let shell = root(k, BUBBLE, Effect::Glass);
    k.commands.entity(shell).insert(Soap(0.67));
    root(k, BUBBLE, Effect::Ring);
    for n in 0..18 {
        let a = TAU * n as f32 / 18.;
        let e = k.round(
            vec3(a.cos(), a.sin(), 0.) * 0.76,
            if n % 3 == 0 { 0.09 } else { 0.05 },
            GOLD,
        );
        k.light(e, if n % 2 == 0 { GOLD } else { WHITE }, 2.2);
        k.commands.entity(e).insert(Halo {
            color: glide::GOLD,
            size: 0.24,
            strength: 0.5,
        });
    }
    for i in 0..13 {
        root(k, TREE, Effect::Glint(i));
        k.prop("Sternchen", Transform::from_scale(Vec3::splat(0.55)));
        k.commands.entity(k.parent.unwrap()).insert(Halo {
            color: glide::GOLD,
            size: 0.45,
            strength: 0.5,
        });
    }
    for i in 0..3 {
        root(k, POND, Effect::Ripple(i));
        k.commands.entity(k.parent.unwrap()).insert(Soap(0.10));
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
    root(k, Vec3::ZERO, Effect::Friend(who));
    let name = match who {
        Fips => "Fips",
        Blubbi => "Blubbi",
        Knoepfchen => "Knöpfchen",
    };
    let body = k.prop(name, Transform::IDENTITY);
    k.commands.entity(body).insert(Sleeper(who));
}

/// Fips dreams in the bubble until somebody wakes him.
pub(crate) fn doze(
    mut commands: Commands,
    game: Res<Journey>,
    sleepers: Query<(Entity, &Sleeper, Has<Asleep>)>,
) {
    for (entity, who, asleep) in &sleepers {
        let wants = who.0 == Fips && !game.lumies.has(Fips);
        if wants && !asleep {
            commands.entity(entity).insert(Asleep);
        } else if asleep && !wants {
            commands.entity(entity).remove::<Asleep>();
        }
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
    frame: Res<crate::clock::Frame>,
    actors: Query<(&Part, &Transform), Without<Effect>>,
    mut items: Query<(&Effect, &mut Transform, &mut Visibility)>,
) {
    let Some(ina) = actors
        .iter()
        .find_map(|(part, t)| matches!(part, Part::Friend(Toy::Ina, _)).then_some(t))
    else {
        return;
    };
    let ahead = frame.fraction();
    let now = (game.tick as f32 + ahead) * 0.01;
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
            && !(game.outside() && game.awake() && matches!(effect, Effect::Friend(_)))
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
            Effect::Burst(who, i) => {
                // Reuse the rescue hearts for a single circle around all three friends.
                if let Some(elapsed) = rescued.celebration(game.tick) {
                    let u = elapsed as f32 / 255.;
                    let a = (3 * i + who as usize) as f32 * TAU / 36. + u * 2.7;
                    t.translation = game.player.feet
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
                    let lodging = game.lodging(who, ahead);
                    let home = lodging.map_or(0., |l| l.share);
                    let dest = match who {
                        Fips => {
                            size = 1. - u + u * 0.64 * ina.scale.y;
                            let perch = ina.transform_point(Vec3::Y * 0.496);
                            size += 0.18 * game.arch_open();
                            game.fips_position(perch, ahead)
                        }
                        Blubbi | Knoepfchen => {
                            // The wave lifts Knöpfchen at once and Blubbi a moment later.
                            let (late, long, high) = if who == Blubbi {
                                (38., 120., 0.42)
                            } else {
                                (0., 62., 0.62)
                            };
                            let hop = game.heart.pulse.map_or(0., |wave| {
                                let t = (game.tick - wave.start) as f32 + ahead - late;
                                (PI * (t / long).clamp(0., 1.)).sin()
                            });
                            size = ease(age(who), delay, delay + 0.33) * (0.81 + 0.33 * arc);
                            game.lumie_position(who, ahead) + Vec3::Y * high * hop * (1. - home)
                        }
                    };
                    t.translation = (source(who) + bob).lerp(dest, u) + Vec3::Y * arc * 1.23;
                    size += (lodging.map_or(size, |l| l.size) - size) * home;
                    // Blubbi rolls like a boat, Knöpfchen leans into his darts and
                    // trembles, Fips only rocks a little.
                    let v = game.flock.speed(who) * (1. - home);
                    let lean = match who {
                        Blubbi => 0.13 * (now * 1.7).sin() - 0.10 * v.x.clamp(-2., 2.),
                        Knoepfchen => 0.05 * (now * 11.).sin() - 0.12 * v.x.clamp(-4., 4.),
                        Fips => 0.09 * (now * 2.3).sin(),
                    };
                    let gaze = game.lumie_gaze(who, ahead) * u;
                    let gaze = lodging.map_or(gaze, |l| crate::luna::turn(gaze, l.yaw, l.share));
                    t.rotation = Quat::from_rotation_y(gaze)
                        * t.rotation
                        * Quat::from_rotation_z(lean + u * TAU);
                }
            }
        }
        if size > 0.001 {
            t.scale = Vec3::splat(size);
            *vis = Visibility::Inherited;
        }
    }
}
