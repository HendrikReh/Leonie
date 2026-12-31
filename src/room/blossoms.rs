//! The way up the Heart Tree: blossoms to jump on and the nest, in simple shapes.
//! The logic is in climb.rs, the branches above them are in crown.rs.
use super::*;
use crate::{climb::*, heart::ease, motes::Halo};

/// One of the blossoms, counted from the grass
#[derive(Component)]
pub(crate) struct Bloom(usize);

pub(super) fn build(k: &mut Kit) {
    for i in 0..COUNT {
        let Perch { at, size } = perch(i);
        let e = k.group("herzbaum.stufe", at);
        k.commands.entity(e).insert((
            Bloom(i),
            Halo {
                color: glide::GOLD,
                size: size * 1.9,
                strength: 0.,
            },
        ));
        k.stuff = "filz";
        if i == TOP {
            nest(k, size);
            continue;
        }
        let (petals, colour) = match i {
            REST => (10, MINT),
            i if i > TOP => (6, PETAL),
            _ => (8, WHITE),
        };
        for n in 0..petals {
            let turn = Quat::from_rotation_y(n as f32 * TAU / petals as f32);
            let long = size * 0.62;
            k.form(
                k.ball.clone(),
                turn * vec3(0., -0.035, size - long * 0.5),
                vec3(size * 5.4 / petals as f32, 0.09, long),
                colour,
                turn * Quat::from_rotation_x(-0.10),
            );
        }
        k.oval(
            vec3(0., -0.06, 0.),
            vec3(size * 1.15, 0.13, size * 1.15),
            if i == REST { WHITE } else { GOLD },
        );
        k.oval(
            vec3(0., -0.20, 0.),
            vec3(size * 0.8, 0.30, size * 0.8),
            0x4f9d86,
        );
    }
    k.stuff = "filz";
    k.parent = None;
}

fn nest(k: &mut Kit, size: f32) {
    k.stuff = "rinde";
    for n in 0..14 {
        let turn = Quat::from_rotation_y(n as f32 * TAU / 14.);
        k.form(
            k.ball.clone(),
            turn * vec3(0., -0.02, size),
            vec3(0.95, 0.24, 0.26),
            if n % 2 == 0 { 0xa9777d } else { 0xc79a94 },
            turn * Quat::from_rotation_z(0.16),
        );
    }
    k.stuff = "filz";
    k.oval(
        vec3(0., -0.10, 0.),
        vec3(size * 2.05, 0.22, size * 2.05),
        PETAL,
    );
}

pub(crate) fn animate(
    mut active: Local<Option<bool>>,
    game: Res<Journey>,
    menu: Res<crate::Menu>,
    mut items: Query<(&Bloom, &mut Transform, &mut Visibility, &mut Halo)>,
) {
    // The start screen gives nothing away.
    let here = game.at_tree() && !menu.at_title();
    if active.replace(here) == Some(false) && !here {
        return;
    }
    let now = game.tick as f32 * 0.01;
    let next = game.climb.next();
    for (&Bloom(i), mut t, mut visible, mut halo) in &mut items {
        let open = game.opened(i);
        let shown = here && open > 0.001;
        visible.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        let pop = 1. + 0.22 * (PI * open).sin();
        t.translation = perch(i).at + Vec3::Y * game.dip(i);
        t.scale = Vec3::splat((open * pop).max(0.001));
        let calls = next == Some(i) && game.passage.island() && !game.acting() && !game.rising();
        // Close by, the light would cover her face.
        let near = ease(game.player.feet.distance(perch(i).at), 1., 2.6);
        let goal = if calls {
            (0.85 + 0.25 * (now * 3.2).sin()) * (0.25 + 0.75 * near)
        } else {
            0.
        };
        halo.strength += (goal - halo.strength) * 0.08;
    }
}
