//! The clearing in the Whispering Woods: its ring of trees, the sleeping bear, the
//! giant flowers and the blossom that leads back. Where everything is and how far it
//! has moved is decided in glade.rs, the models come from art/lichtung.
use super::*;
use crate::{
    gate::{self, PETALS},
    glade::{self, CENTER, DOOR, DOOR_YAW, FLOWERS, HEAD, HILL, LEAF_COUNT, MOUTH, flower, moss},
    glide::noise,
    heart::ease,
    motes::Halo,
};

/// Colours of the light in the three kinds of flowers
const HUES: [Vec3; 3] = [
    vec3(1.0, 0.50, 0.74),
    vec3(0.62, 0.66, 1.0),
    vec3(1.0, 0.78, 0.42),
];
/// Middle of his ears beside the middle of the head
const EAR: Vec3 = vec3(0.52, 0.46, -0.10);
/// Small blossoms that open on his back when a wave has reached him, seen from the
/// foot of the hill. The slope decides where they look.
const POSIES: [(f32, f32); 14] = [
    (-0.35, 1.18),
    (0.30, 1.30),
    (-1.05, 0.95),
    (0.85, 1.02),
    (-0.65, 0.40),
    (0.10, 0.62),
    (0.75, 0.25),
    (-1.60, 0.88),
    (-1.95, 0.35),
    (1.40, 0.10),
    (-1.25, -0.10),
    (-0.10, -0.25),
    (0.55, -0.55),
    (-0.75, -0.85),
];

#[derive(Component)]
pub(crate) enum Piece {
    /// Everything that is on the clearing
    Wood,
    /// A flower or the way back as a whole. It sinks when the camera looks at it from
    /// behind and it hides Leonie.
    Stand(usize),
    /// The petals around the way back
    Gate(usize, usize),
    Glow,
    Back,
    Head,
    Ear(f32),
    Leaf(usize),
    Posy(usize, Vec3, Quat),
    Blossom(usize),
    Petal(usize, usize, usize),
}
/// The soft light in front of the picture while the place changes
#[derive(Component)]
pub(crate) struct Veil;

pub(super) fn build(k: &mut Kit) {
    let root = k.group("lichtung", Vec3::ZERO);
    k.commands
        .entity(root)
        .insert((Piece::Wood, Visibility::Hidden));
    for name in [
        "Lichtungsboden",
        "Lichtungsgras",
        "Lichtungsfarne",
        "Waldrand",
    ] {
        k.prop(name, Transform::from_translation(CENTER));
    }
    // In front of the clearing, where the camera is, the trees stand far away.
    for i in 0..15 {
        let n = i as f32;
        let a = n * TAU / 15. + 0.1;
        let far = if a.cos() > 0.3 {
            17.
        } else {
            10.2 + 1.2 * (n * 2.3).sin()
        };
        k.prop(
            ["Waldbaum1", "Waldbaum2", "Waldbaum3"][i % 3],
            Transform::from_translation(CENTER + vec3(a.sin() * far, 0.2, a.cos() * far))
                .with_rotation(Quat::from_rotation_y(n * 1.7))
                .with_scale(Vec3::splat(1. + 0.12 * (n * 3.).sin())),
        );
    }

    // The way back
    stand(k, root, FLOWERS);
    let turn = Quat::from_rotation_y(DOOR_YAW);
    k.prop(
        "Torbett",
        Transform::from_translation(DOOR).with_rotation(turn),
    );
    let middle = Transform::from_translation(DOOR + Vec3::Y * MOUTH).with_rotation(turn);
    for name in ["Torkranz", "Heimblick"] {
        k.prop(name, middle);
    }
    let frame = k
        .commands
        .spawn((
            Piece::Glow,
            Halo {
                color: glide::GOLD,
                size: 2.4,
                strength: 0.12,
            },
            middle,
            Visibility::Inherited,
            ChildOf(k.parent.unwrap_or(root)),
        ))
        .id();
    k.parent = Some(frame);
    for (ring, name) in ["Torblatt1", "Torblatt2", "Torkelch"]
        .into_iter()
        .enumerate()
    {
        for i in 0..PETALS[ring] {
            let e = k.prop(name, Transform::IDENTITY);
            k.commands.entity(e).insert(Piece::Gate(ring, i));
        }
    }

    // The hill that is a bear
    k.parent = Some(root);
    k.prop("Moospfoten", Transform::from_translation(HILL));
    let back = k.prop("Moosrücken", Transform::from_translation(HILL));
    k.commands.entity(back).insert(Piece::Back);
    let head = k.prop("Mooskopf", Transform::from_translation(HEAD));
    k.commands.entity(head).insert(Piece::Head);
    for i in 0..LEAF_COUNT {
        let e = k.prop("Decklaub", Transform::IDENTITY);
        k.commands.entity(e).insert(Piece::Leaf(i));
    }
    k.parent = Some(head);
    for side in [-1., 1.] {
        let e = k.prop("Moosohr", Transform::IDENTITY);
        k.commands.entity(e).insert(Piece::Ear(side));
    }
    k.parent = Some(back);
    for (i, (x, z)) in POSIES.into_iter().enumerate() {
        let (at, up) = moss(x, z).expect("a place on the hill");
        let name = ["BlüteWeiß", "BlüteGelb", "BlütePink"][i % 3];
        let e = k.prop(name, Transform::IDENTITY);
        let turn = Quat::from_rotation_arc(Vec3::Z, up);
        k.commands
            .entity(e)
            .insert(Piece::Posy(i, at + up * 0.10, turn));
    }

    for i in 0..FLOWERS {
        let f = flower(i);
        stand(k, root, i);
        k.prop(
            "Riesenstiel",
            Transform::from_translation(f.at)
                .with_rotation(Quat::from_rotation_y(f.yaw))
                .with_scale(Vec3::splat(f.size)),
        );
        let head = k.prop(
            ["Riesenkelch1", "Riesenkelch2", "Riesenkelch3"][f.kind],
            Transform::IDENTITY,
        );
        k.commands.entity(head).insert((
            Piece::Blossom(i),
            Halo {
                color: HUES[f.kind],
                size: 1.5,
                strength: 0.,
            },
        ));
        k.parent = Some(head);
        for (ring, count) in glade::PETALS.into_iter().enumerate() {
            for n in 0..count {
                let e = k.prop(
                    ["Riesenblatt1", "Riesenblatt2", "Riesenblatt3"][f.kind],
                    Transform::IDENTITY,
                );
                k.commands.entity(e).insert(Piece::Petal(i, ring, n));
            }
        }
    }
    k.parent = None;
    k.commands.spawn((
        Veil,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(-10),
        Visibility::Hidden,
    ));
}

fn stand(k: &mut Kit, root: Entity, i: usize) {
    let e = k.commands.spawn((
        Piece::Stand(i),
        Transform::IDENTITY,
        Visibility::Inherited,
        ChildOf(root),
    ));
    k.parent = Some(e.id());
}
/// Does something stand between the camera and Leonie, or right in front of the
/// camera? `at` is its middle.
fn hides(at: Vec3, eye: Vec3, feet: Vec3) -> bool {
    let to = feet + Vec3::Y * 0.8;
    if at.xz().distance(to.xz()) < 1.5 {
        return false;
    }
    let way = to - eye;
    let along = ((at - eye).dot(way) / way.length_squared().max(0.01)).clamp(0., 1.);
    (eye + way * along).distance(at) < 1.25 || eye.distance(at) < 3.4
}

/// Now and then one ear twitches in his sleep.
fn twitch(now: f32, side: f32) -> f32 {
    let beat = now / 4.7 + 0.5 * side;
    let (n, u) = (beat.floor(), beat.fract() * 4.7);
    if noise(n as u32 ^ if side > 0. { 911 } else { 0 }) < 0.45 || u > 0.7 {
        return 0.;
    }
    (u * 26.).sin() * (u / 0.7 * PI).sin()
}

pub(crate) fn animate(
    game: Res<Journey>,
    menu: Res<crate::Menu>,
    fixed: Res<Time<Fixed>>,
    camera: Single<&Transform, (With<Camera3d>, Without<Piece>)>,
    time: Res<Time>,
    mut sunk: Local<[f32; FLOWERS + 1]>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility, Option<&mut Halo>)>,
) {
    let here = game.passage.glade && !menu.at_title();
    let ahead = if menu.page == crate::controls::Page::Playing {
        fixed.overstep_fraction()
    } else {
        0.
    };
    let now = (game.tick as f32 + ahead) * 0.01;
    let show = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let full = game.breath(ahead);
    let bare = game.bare(ahead);
    for (piece, mut t, mut visible, halo) in &mut pieces {
        if let Piece::Wood = piece {
            visible.set_if_neq(show(here));
            continue;
        }
        if !here {
            continue;
        }
        match *piece {
            Piece::Wood => {}
            Piece::Stand(i) => {
                let (foot, middle) = if i == FLOWERS {
                    (DOOR, DOOR + Vec3::Y * 1.1)
                } else {
                    let f = flower(i);
                    (f.at, f.at + Vec3::Y * 2.5 * f.size)
                };
                let hidden = !game.acting() && hides(middle, camera.translation, game.feet);
                let step = time.delta_secs() * 3.5;
                let goal = if hidden { 1. } else { 0. };
                sunk[i] += (goal - sunk[i]).clamp(-step, step);
                let size = 1. - ease(sunk[i], 0., 1.);
                visible.set_if_neq(show(size > 0.01));
                *t = Transform::from_translation(foot * (1. - size))
                    .with_scale(Vec3::splat(size.max(0.01)));
            }
            Piece::Gate(ring, i) => *t = gate::pose(ring, i, f32::MAX, 0., now),
            Piece::Glow => {
                if let Some(mut halo) = halo {
                    halo.strength = 0.12 + 0.05 * (now * 1.7).sin();
                }
            }
            // His back rises, the sides follow less.
            Piece::Back => {
                t.scale = vec3(1. + 0.016 * full, 1. + 0.058 * full, 1. + 0.020 * full);
            }
            Piece::Head => *t = game.bear_head(ahead),
            Piece::Ear(side) => {
                // Below the leaves they lie flat.
                let flat = 1. - bare;
                let move_ = twitch(now, side);
                *t = Transform::from_translation(EAR * vec3(side, 1. - 0.10 * flat, 1.))
                    .with_rotation(
                        Quat::from_rotation_y(side * 0.25)
                            * Quat::from_rotation_x(-0.15 - 1.05 * flat + 0.12 * move_)
                            * Quat::from_rotation_z(-side * (0.42 + 0.05 * full + 0.14 * move_)),
                    );
            }
            Piece::Leaf(i) => {
                let leaf = game.leaf(i, ahead);
                visible.set_if_neq(show(leaf.is_some()));
                if let Some(leaf) = leaf {
                    *t = leaf;
                }
            }
            Piece::Posy(i, at, turn) => {
                let u = game.posy(i, ahead);
                visible.set_if_neq(show(u > 0.));
                let size = u * (1. + 0.25 * (PI * u).sin()) * (0.34 + 0.10 * noise(i as u32 + 40));
                *t = Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(size.max(0.001)));
            }
            Piece::Blossom(i) => {
                *t = game.flower_head(i, ahead);
                if let Some(mut halo) = halo {
                    let glow = game.flower_glow(i, ahead);
                    halo.strength = 0.36 * glow;
                    halo.size = 1.2 + 1.1 * ease(glow, 0., 1.);
                }
            }
            Piece::Petal(i, ring, n) => *t = game.flower_petal(i, ring, n, ahead),
        }
    }
}

pub(crate) fn veil(
    game: Res<Journey>,
    menu: Res<crate::Menu>,
    fixed: Res<Time<Fixed>>,
    mut sheet: Single<(&mut BackgroundColor, &mut Visibility), With<Veil>>,
) {
    let ahead = if menu.page == crate::controls::Page::Playing {
        fixed.overstep_fraction()
    } else {
        0.
    };
    let share = if menu.at_title() {
        0.
    } else {
        game.veil(ahead)
    };
    let (color, visible) = &mut *sheet;
    visible.set_if_neq(if share > 0. {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if share > 0. {
        color.0 = Color::srgba(0.90, 1.0, 0.93, share);
    }
}
