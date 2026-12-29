//! The arch, flight corridor and island share one scene and one camera.
//! The models come from art/insel and art/requisiten, sky and light in the air
//! from the modules sky and motes.
use super::*;
use crate::{glide, heart::ease, motes::Halo, portal::*};

#[derive(Component)]
pub(crate) enum PartFx {
    Gate,
    IslandSet,
    GardenScenery,
    /// Leonie's room. Its walls would look over the hills of the garden.
    Bedroom,
    Dust(usize),
    Flower(usize, f32),
    Core,
    Apple,
    /// Small islands and clouds drift around their place.
    Drift(Vec3, f32),
}
use PartFx::*;
fn group(k: &mut Kit, p: Vec3, fx: PartFx) -> Entity {
    let e = k.group("herzbaum", p);
    k.commands.entity(e).insert(fx);
    e
}
fn glow(k: &mut Kit, e: Entity, color: Vec3, size: f32, strength: f32) {
    k.commands.entity(e).insert(Halo {
        color,
        size,
        strength,
    });
}

pub(super) fn build(k: &mut Kit) {
    group(k, ARCH, Gate);
    k.prop("Wurzeltor", Transform::IDENTITY);
    for i in 0..DUST.len() {
        group(k, SKY, Dust(i));
        k.prop("Sternenstaub", Transform::from_scale(Vec3::splat(0.82)));
    }
    island(k);
    k.parent = None;
}

/// Ends of the branches in art/insel/build.py, mirrored to both sides
const TIPS: [(f32, f32); 7] = [
    (3.38, 3.82),
    (3.72, 3.02),
    (2.06, 5.01),
    (2.96, 4.80),
    (0.76, 5.35),
    (1.56, 5.48),
    (2.48, 3.86),
];
/// More clusters along the boughs: place and size
const INNER: [(f32, f32, f32, f32); 9] = [
    (2.62, 3.12, 0.10, 0.92),
    (3.10, 3.42, -0.28, 0.88),
    (2.14, 4.42, 0.22, 0.98),
    (1.12, 4.90, 0.26, 0.92),
    (1.74, 4.72, -0.24, 0.98),
    (2.62, 4.30, 0.30, 0.90),
    (1.98, 3.66, -0.30, 0.84),
    (0.28, 5.02, -0.22, 0.86),
    (3.30, 4.42, 0.08, 0.90),
];

/// End of a branch, `side` −1 left. The same swing as in the model
pub(crate) fn tip(side: f32, i: usize) -> Vec3 {
    let (x, y) = TIPS[i];
    vec3(x * side, y, 0.35 * (i as f32 * 2.1 + side).sin() * 1.47)
}
/// Model of the blossom with this number
pub(super) fn blossom(i: usize) -> &'static str {
    // Fussel is violet, so he carries a pink one and the blue one hangs beside it.
    let i = match i {
        crate::luna::MISSING => 7,
        7 => crate::luna::MISSING,
        i => i,
    };
    ["Herzblüte1", "Herzblüte2", "Herzblüte3"][(i * 2 + i / 5) % 3]
}

fn island(k: &mut Kit) {
    group(k, CENTER, IslandSet);
    for name in ["Inselboden", "Inselwiese", "Inselkristalle"] {
        k.prop(name, Transform::IDENTITY);
    }
    k.prop("Inselherzbaum", Transform::from_translation(TREE - CENTER));
    for (name, p, size, turn) in [
        // Far enough for the camera on its way around the tree
        ("Nebeninsel1", vec3(-14.2, 0.2, -13.4), 1.85, 0.5),
        ("Nebeninsel2", vec3(14.6, 0.6, -15.6), 1.98, -0.4),
        ("Nebeninsel3", vec3(-14.6, 5.0, -15.5), 1.7, 0.),
        ("Nebeninsel2", vec3(18.5, 5.6, -19.), 1.8, 2.),
        ("Nebeninsel1", vec3(3.6, 7.2, -30.), 1.9, 0.2),
        ("Nebeninsel3", vec3(10.8, -1.6, 4.6), 0.95, 1.),
        ("Nebeninsel2", vec3(-11.5, -1.2, 7.5), 1.1, 1.4),
    ] {
        group(k, CENTER + p, Drift(CENTER + p, 1.));
        k.prop(
            name,
            Transform::from_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(size)),
        );
    }
    for i in 0..26 {
        let a = i as f32 * 2.4;
        let far = 10.5 + 1.05 * i as f32;
        let p = vec3(
            far * a.cos(),
            -4.6 - 0.10 * far + 1.4 * (i as f32 * 1.7).sin(),
            far * a.sin(),
        );
        group(k, CENTER + p, Drift(CENTER + p, 2.2));
        k.prop(
            if i % 2 == 0 { "Wolke1" } else { "Wolke2" },
            Transform::from_rotation(Quat::from_rotation_y((i as f32 * 1.9).sin() * 0.7))
                .with_scale(Vec3::splat(1.5 + 0.07 * far)),
        );
    }
    let core = group(k, TREE + Vec3::Y * 3.1, Core);
    k.prop("Baumherz", Transform::from_scale(Vec3::splat(1.12)));
    glow(k, core, glide::ROSE, 1.9, 0.36);
    let mut n = 0;
    for side in [-1., 1.] {
        for i in 0..TIPS.len() {
            flower(k, n, tip(side, i), 1.12);
            n += 1;
        }
        for (x, y, z, size) in INNER {
            flower(k, n, vec3(x * side, y, z * side), size);
            n += 1;
        }
    }
    let pad = group(k, BACK, IslandSet);
    k.prop("Apfelring", Transform::IDENTITY);
    glow(k, pad, glide::GOLD, 1.6, 0.20);
    group(k, BACK, Apple);
    let apple = k.prop("Zauberapfel", Transform::from_xyz(0., 0.78, 0.));
    glow(k, apple, vec3(1., 0.35, 0.36), 1.2, 0.20);
}
fn flower(k: &mut Kit, i: usize, at: Vec3, size: f32) {
    group(k, TREE + at, Flower(i, size));
    k.prop(
        blossom(i),
        Transform::from_rotation(Quat::from_rotation_y(0.4 * (i as f32 * 2.3).sin())),
    );
}

pub(crate) fn animate(
    game: Res<Journey>,
    menu: Res<crate::Menu>,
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
    } else if game.passage.glade {
        0x5f9f8c
    } else {
        0xffd5bd
    });
    let island = game.at_tree() && !tunnel;
    for (fx, mut t, mut vis) in &mut items {
        let shown = match *fx {
            // The way back has no meaning on the start screen.
            Apple => island && !menu.at_title(),
            // Somebody has taken this one along.
            Flower(crate::luna::MISSING, _) => island && !game.blossom_gone(),
            IslandSet | Drift(..) | Core | Flower(..) => island,
            GardenScenery => {
                (game.outside() || game.in_home()) && !tunnel && !island && !game.passage.glade
            }
            Bedroom => !game.outside(),
            Gate => gate > 0. && !tunnel && !island,
            Dust(i) => tunnel && game.passage.dust & (1 << i) == 0,
        };
        vis.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        match *fx {
            IslandSet | GardenScenery | Bedroom => {}
            Gate => t.scale = vec3(0.65 + 0.35 * gate, gate, gate).max(Vec3::splat(0.001)),
            Drift(home, far) => {
                let a = now * 0.23 + home.x * 0.7;
                t.translation =
                    home + vec3((a * 0.6).sin() * 0.5, 0.20 * a.sin(), (a * 0.5).cos() * 0.4) * far;
            }
            Dust(i) => {
                t.translation = star(i, elapsed);
                t.rotation = Quat::from_rotation_y(0.55 * (now * 1.6 + i as f32).sin())
                    * Quat::from_rotation_z(0.28 * (now * 3.).sin());
                t.scale = Vec3::splat(1. + 0.05 * (now * 5. + i as f32).sin());
                let depth = t.translation.z - SKY.z;
                if !(-40. ..=3.).contains(&depth) {
                    vis.set_if_neq(Visibility::Hidden);
                }
            }
            Flower(i, size) => {
                let age = game
                    .passage
                    .bloom_tick
                    .map_or(900., |start| (game.tick - start) as f32);
                let wait = i as f32 * 3.;
                let pop = 0.26 * (PI * ease(age - wait, 0., 65.)).sin();
                let grow = match game.passage.first_bloom {
                    _ if !game.passage.bloomed => 0.,
                    Some(start) => ease((game.tick - start) as f32 - wait, 0., 48.),
                    None => 1.,
                };
                // Small buds wait on the branches for the first wave.
                let bud = 0.30 + 0.025 * (now * 1.7 + i as f32).sin();
                let swell = 1. + 0.022 * (now * 1.3 + i as f32 * 0.9).sin();
                let open = bud + (1. - bud) * grow;
                t.scale = Vec3::splat(size * (open * swell + pop * grow));
                t.rotation = Quat::from_rotation_z(0.05 * (now * 0.9 + i as f32 * 0.6).sin())
                    * Quat::from_rotation_y((1. - grow) * 2.2);
            }
            Core => {
                let beat = (now * 1.15).fract();
                let thump = |at: f32| (-((beat - at) / 0.07).powi(2)).exp();
                t.rotation =
                    Quat::from_rotation_x(-0.18) * Quat::from_rotation_y(0.42 * (now * 0.8).sin());
                t.scale = Vec3::splat(0.96 + 0.10 * thump(0.16) + 0.06 * thump(0.36));
            }
            Apple => {
                let d = game.feet.xz().distance(BACK.xz());
                t.translation =
                    BACK + Vec3::Y * ((1. - ease(d, 0.5, 1.68)) * 1.36 + 0.12 * (now * 2.6).sin());
                t.rotation = Quat::from_rotation_y(now * 0.7);
            }
        }
    }
}
