//! The six branches above the crown, the bud that becomes the gate, the homes of
//! the Lumies and the warm wind. Where and how far is decided in gate.rs and
//! homes.rs, the models come from art/insel/krone.py.
use super::*;
use crate::{
    gate::{PETALS, WIND},
    heart::ease,
    homes::{BUBBLE, DOOR, DOOR_YAW, HOUSE, HOUSE_SIZE, HOUSE_YAW, NEST},
    lumies::Lumie,
    motes::{Halo, Soap},
    portal::TREE,
};

/// Where the branches leave the crown
const ROOT: Vec3 = vec3(0., 4., -0.05);
const GREY: [&str; 6] = [
    "Grauast1", "Grauast2", "Grauast3", "Grauast4", "Grauast5", "Grauast6",
];
/// Tufts of leaves on the first branch and where they grow
const LEAVES: [(&str, Vec3); 5] = [
    ("Waldlaub1", vec3(1.47, 5.76, -0.64)),
    ("Waldlaub2", vec3(1.85, 6.40, -0.95)),
    ("Waldlaub3", vec3(2.05, 7.14, -1.16)),
    ("Waldlaub4", vec3(1.90, 7.90, -1.27)),
    ("Waldlaub5", vec3(1.32, 8.41, -1.25)),
];
/// Beginning of the twig that carries the house, on the trunk
const TWIG: Vec3 = vec3(-1.28, 3.02, 0.02);

#[derive(Component)]
pub(crate) enum Piece {
    Grey(usize),
    /// The first branch once it is awake
    Awake,
    Leaves(usize),
    Bud,
    Petal(usize, usize),
    /// The green knob where the closed petals meet
    Knob,
    /// The wreath, and the look into the wood behind it
    Wreath,
    Twig,
    House,
    Nest,
    Bubble,
    Door,
    Leaf,
    Ring,
}

fn glow(color: Vec3, size: f32) -> Halo {
    Halo {
        color,
        size,
        strength: 0.,
    }
}

pub(super) fn build(k: &mut Kit) {
    let root = |k: &mut Kit, piece: Piece, at: Vec3, yaw: f32, size: f32| {
        let e = k.group("herzbaum.krone", at);
        k.commands.entity(e).insert((
            piece,
            Visibility::Hidden,
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(size)),
        ));
        e
    };
    for (i, name) in GREY.into_iter().enumerate() {
        root(k, Piece::Grey(i), TREE, 0., 1.);
        k.prop(name, Transform::IDENTITY);
    }
    root(k, Piece::Awake, TREE, 0., 1.);
    k.prop("Waldast", Transform::IDENTITY);
    for (i, (name, at)) in LEAVES.into_iter().enumerate() {
        root(k, Piece::Leaves(i), TREE + at, 0., 1.);
        k.prop(name, Transform::IDENTITY);
    }

    let e = root(k, Piece::Bud, TREE, 0., 1.);
    k.commands.entity(e).insert(glow(glide::MINT, 1.7));
    for (ring, name) in ["Torblatt1", "Torblatt2", "Torkelch"]
        .into_iter()
        .enumerate()
    {
        for i in 0..PETALS[ring] {
            let e = k.prop(name, Transform::IDENTITY);
            k.commands.entity(e).insert(Piece::Petal(ring, i));
        }
    }
    k.stuff = "blatt";
    let e = k.oval(Vec3::ZERO, Vec3::ONE, 0x2f8a5c);
    k.commands.entity(e).insert(Piece::Knob);
    k.stuff = "filz";
    for name in ["Torkranz", "Torblick"] {
        let e = k.prop(name, Transform::IDENTITY);
        k.commands.entity(e).insert(Piece::Wreath);
    }

    root(k, Piece::Twig, TREE + TWIG, 0., 1.);
    k.prop("Hausast", Transform::IDENTITY);
    root(k, Piece::House, HOUSE, HOUSE_YAW, HOUSE_SIZE);
    k.prop("Blumenhaus", Transform::IDENTITY);
    root(k, Piece::Nest, NEST, 0.3, 1.15);
    k.prop("Taunest", Transform::IDENTITY);
    let e = root(k, Piece::Bubble, NEST + Vec3::Y * BUBBLE, 0., 1.);
    k.commands.entity(e).insert(Soap(0.46));
    let e = root(k, Piece::Door, DOOR, DOOR_YAW, 1.);
    k.commands.entity(e).insert(glow(glide::GOLD, 0.8));
    k.prop("Stammtür", Transform::IDENTITY);
    let e = k.prop("Stammtürblatt", Transform::from_xyz(-0.2, 0., 0.03));
    k.commands.entity(e).insert(Piece::Leaf);

    // Small blossoms on the grass mark the warm wind.
    root(k, Piece::Ring, WIND, 0., 1.);
    for i in 0..12 {
        let turn = Quat::from_rotation_y(i as f32 * TAU / 12.);
        let name = ["BlüteGelb", "BlüteWeiß"][i % 2];
        let size = 0.40 - 0.08 * (i % 2) as f32;
        k.prop(
            name,
            Transform::from_translation(turn * vec3(0., 0.14, 0.86))
                .with_rotation(turn * Quat::from_rotation_x(-0.95))
                .with_scale(Vec3::splat(size)),
        );
    }
    k.parent = None;
}

pub(crate) fn animate(
    mut active: Local<Option<bool>>,
    game: Res<Journey>,
    menu: Res<crate::Menu>,
    frame: Res<crate::clock::Frame>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility, Option<&mut Halo>)>,
) {
    // The start screen gives nothing away.
    let here = game.at_tree() && !menu.at_title();
    if active.replace(here) == Some(false) && !here {
        return;
    }
    let ahead = frame.story_fraction();
    let now = (game.tick as f32 + ahead) * 0.01;
    let (grown, green) = (game.boughs(), game.greening(ahead));
    let (places, wood) = (game.places(), game.wood(ahead));
    let pop = |u: f32| u * (1. + 0.20 * (PI * u).sin());
    for (piece, mut t, mut visible, halo) in &mut pieces {
        // How far it has grown. The petals belong to their frame.
        let share = match *piece {
            Piece::Petal(ring, i) => {
                *t = game.petal(ring, i, ahead);
                continue;
            }
            Piece::Grey(0) if green > 0.3 => 0.,
            Piece::Grey(i) => {
                let u = ease(grown, 0.08 * i as f32, 0.6 + 0.08 * i as f32);
                let u = u.max(0.001);
                t.translation = TREE + ROOT * (1. - u);
                t.scale = vec3(0.4 + 0.6 * u, u, 0.4 + 0.6 * u);
                u - 0.001
            }
            Piece::Awake => ease(green, 0.299, 0.301),
            // The green runs down from the blossom.
            Piece::Leaves(i) => {
                let late = 0.30 + 0.11 * (LEAVES.len() - 1 - i) as f32;
                let u = pop(ease(green, late, late + 0.26));
                t.scale = Vec3::splat(u.max(0.001));
                u
            }
            Piece::Bud => {
                *t = game.bud_frame(ahead);
                t.scale *= grown.max(0.001);
                if let Some(mut halo) = halo {
                    // Open it shines from within, closed only a little.
                    let calm = 0.13 + 0.03 * (now * 2.1).sin();
                    let felt = game
                        .opening()
                        .map_or(0., |t| ease(t as f32, 20., 130.) * (1. - wood));
                    halo.strength =
                        (calm + 0.36 * game.glimmer(ahead).max(felt)) * (1. - wood) + 0.13 * wood;
                    halo.size = 1.2 + 0.5 * felt + 1.7 * wood;
                }
                grown
            }
            Piece::Knob => {
                let shut = (1. - ease(wood, 0., 0.5)).max(0.001);
                t.translation = Vec3::Z * 0.03;
                t.scale = vec3(0.33, 0.33, 0.26) * shut;
                continue;
            }
            Piece::Wreath => {
                t.scale = Vec3::splat(wood.max(0.001));
                visible.set_if_neq(if wood > 0.001 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
                continue;
            }
            Piece::Twig => {
                t.scale = Vec3::splat(places.max(0.001));
                places
            }
            Piece::House => {
                t.scale = Vec3::splat((pop(places) * HOUSE_SIZE).max(0.001));
                places
            }
            Piece::Nest => {
                t.scale = Vec3::splat((pop(places) * 1.15).max(0.001));
                places
            }
            Piece::Bubble => {
                let bob = 0.045 * (now * 1.7).sin();
                t.translation = NEST + Vec3::Y * (BUBBLE + bob);
                t.scale = Vec3::splat(pop(places).max(0.001));
                places
            }
            Piece::Door => {
                t.scale = Vec3::splat(pop(places).max(0.001));
                if let Some(mut halo) = halo {
                    halo.strength = 0.32 * f32::from(game.lives(Lumie::Knoepfchen));
                }
                places
            }
            Piece::Leaf => {
                t.rotation = Quat::from_rotation_y(-1.95 * game.door_ajar(ahead));
                continue;
            }
            Piece::Ring => ease(green, 0.6, 0.9),
        };
        visible.set_if_neq(if here && share > 0.001 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
