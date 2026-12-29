//! The way up the Heart Tree in simple shapes, for trying out the climb. The
//! logic is in climb.rs, the models from Blender follow in a later step.
use super::*;
use crate::{climb::*, heart::ease, motes::Halo, portal::TREE};

#[derive(Component)]
pub(crate) enum Bloom {
    Step(usize),
    /// One of the grey branches, a bough for every kingdom
    Bough,
    /// The green bud on the first of them
    Bud,
}

/// Ends of the grey branches above the crown, the first one carries the bud.
const BOUGHS: [Vec3; 6] = [
    vec3(1.55, 8.25, 0.15),
    vec3(-1.55, 8.45, -0.15),
    vec3(2.75, 7.95, -0.25),
    vec3(-2.75, 8.05, -0.25),
    vec3(3.75, 7.25, -0.1),
    vec3(-3.75, 7.35, -0.1),
];
const GREY: u32 = 0x8f8799;

pub(super) fn build(k: &mut Kit) {
    for i in 0..COUNT {
        let Perch { at, size } = perch(i);
        let e = k.group("herzbaum.stufe", at);
        k.commands.entity(e).insert((
            Bloom::Step(i),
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
    for (i, tip) in BOUGHS.into_iter().enumerate() {
        let e = k.group("herzbaum.ast", TREE);
        k.commands.entity(e).insert(Bloom::Bough);
        k.stuff = "rinde";
        let from = vec3(tip.x * 0.22, 5.75, -0.1);
        let bend = vec3(tip.x * 0.62, from.y + (tip.y - from.y) * 0.42, tip.z);
        let mut last = from;
        for n in 1..=6 {
            let u = n as f32 / 6.;
            let p = from.lerp(bend, u).lerp(bend.lerp(tip, u), u);
            let way = p - last;
            let thick = 0.25 - 0.16 * u;
            k.form(
                k.ball.clone(),
                last + way * 0.5,
                vec3(thick, way.length() * 1.5, thick),
                GREY,
                Quat::from_rotation_arc(Vec3::Y, way.normalize()),
            );
            last = p;
        }
        if i > 0 {
            k.oval(tip + Vec3::Y * 0.12, vec3(0.27, 0.40, 0.27), GREY);
        }
    }
    let e = k.group("herzbaum.knospe", TREE + BOUGHS[0] + Vec3::Y * 0.2);
    k.commands.entity(e).insert((
        Bloom::Bud,
        Halo {
            color: glide::MINT,
            size: 1.5,
            strength: 0.5,
        },
    ));
    let bud = k.oval(Vec3::ZERO, vec3(0.44, 0.66, 0.44), 0x52c98a);
    k.light(bud, 0x52c98a, 1.2);
    k.stuff = "blatt";
    for n in 0..4 {
        let turn = Quat::from_rotation_y(n as f32 * TAU / 4.);
        k.form(
            k.ball.clone(),
            turn * vec3(0., -0.15, 0.17),
            vec3(0.27, 0.44, 0.07),
            0x3f8f5f,
            turn * Quat::from_rotation_x(0.28),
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
    game: Res<Journey>,
    menu: Res<crate::Menu>,
    mut items: Query<(&Bloom, &mut Transform, &mut Visibility, Option<&mut Halo>)>,
) {
    // The start screen gives nothing away.
    let here = game.at_tree() && !menu.at_title();
    let now = game.tick as f32 * 0.01;
    let next = game.climb.next();
    for (bloom, mut t, mut visible, halo) in &mut items {
        let open = match *bloom {
            Bloom::Step(i) => game.opened(i),
            Bloom::Bough | Bloom::Bud => game.boughs(),
        };
        let shown = here && open > 0.001;
        visible.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        match *bloom {
            Bloom::Step(i) => {
                let pop = 1. + 0.22 * (PI * open).sin();
                t.translation = perch(i).at + Vec3::Y * game.dip(i);
                t.scale = Vec3::splat((open * pop).max(0.001));
                if let Some(mut halo) = halo {
                    let calls = next == Some(i) && game.passage.island && game.meeting().is_none();
                    // Close by, the light would cover her face.
                    let near = ease(game.feet.distance(perch(i).at), 1., 2.6);
                    let goal = if calls {
                        (0.85 + 0.25 * (now * 3.2).sin()) * (0.25 + 0.75 * near)
                    } else {
                        0.
                    };
                    halo.strength += (goal - halo.strength) * 0.08;
                }
            }
            Bloom::Bough => t.scale = vec3(1., ease(open, 0., 1.).max(0.001), 1.),
            Bloom::Bud => {
                let beat = 1. + 0.05 * (now * 2.1).sin();
                t.scale = Vec3::splat((open * beat).max(0.001));
            }
        }
    }
}
