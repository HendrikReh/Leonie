//! Parts, chest and picture cards on the screen, and their solid bodies
use super::{Bricks, CHEST, CHEST_TURN, COUNT, Choice, Kind, SET, TIDY, U, cards::CARDS};
use crate::{
    Journey, Menu,
    controls::Page,
    movement::Interaction,
    props::{Ghost, Prop},
    view::Presenting,
    world::{Patterns, Scenery},
};
use avian3d::prelude::*;
use bevy::{light::NotShadowCaster, prelude::*};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct Building;
impl Plugin for Building {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pictures>()
            .add_systems(Startup, spawn)
            .add_systems(
                FixedPostUpdate,
                solidify.in_set(crate::movement::Post::Solids),
            )
            .add_systems(Update, present.after(Presenting));
    }
}

/// The pictures of the six cards, on the wall and in the corner of the screen
#[derive(Resource)]
pub struct Pictures(pub [Handle<Image>; CARDS.len()]);
impl FromWorld for Pictures {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        Self(std::array::from_fn(|i| {
            server.load(format!("bausteine/Karte{}.png", i + 1))
        }))
    }
}

/// Models in the order of the set, see art/bausteine/build.py
const MODELS: [&str; COUNT] = [
    "Wuerfel1", "Wuerfel2", "Wuerfel3", "Wuerfel4", "Wuerfel5", "Wuerfel6", "Wuerfel7", "Wuerfel8",
    "Balken1", "Balken2", "Balken3", "Balken4", "Balken5", "Saeule1", "Saeule2", "Saeule3",
    "Saeule4", "Bogen1", "Bogen2", "Dach1", "Dach2", "Dach3", "Dach4", "Fahne",
];

#[derive(Component, Clone, Copy)]
enum Piece {
    Part(usize),
    /// The light where the part in her hands would go
    Light(usize),
    Lid,
    /// The heap inside sinks while the chest empties.
    Heap,
    Card(usize),
    Sticker(usize),
}

#[derive(Component)]
struct Body(usize);

/// Middle of the board on the wall behind the chest
use super::{BOARD, CHEST_SIZE, HINGE};
const CARD: f32 = 0.47;
fn hook(card: usize) -> Vec3 {
    let (row, column) = ((card / 3) as f32, (card % 3) as f32);
    // Seen from the room, the cards run from left to right.
    BOARD + vec3(-0.05, 0.27 - 0.54 * row, (column - 1.) * 0.54)
}

fn body(kind: Kind) -> Option<Collider> {
    let block = |x: f32, y: f32, size: Vec3| {
        (
            vec3(x, y, 0.),
            Quat::IDENTITY,
            Collider::cuboid(size.x, size.y, size.z),
        )
    };
    let size = kind.half() * 2.;
    Some(Collider::compound(match kind {
        Kind::Flag => return None,
        Kind::Arch => vec![
            block(-1.5 * U, U, vec3(U, 2. * U, U)),
            block(1.5 * U, U, vec3(U, 2. * U, U)),
            block(0., 0.65, vec3(2. * U, 0.3, U)),
        ],
        Kind::Roof => {
            let points = [-1., 1.].map(|z| {
                [vec2(-U, 0.), vec2(U, 0.), vec2(0., U)].map(|p| vec3(p.x, p.y, z * U * 0.5))
            });
            let prism = Collider::convex_hull(&points.concat())?;
            vec![(Vec3::ZERO, Quat::IDENTITY, prism)]
        }
        _ => vec![block(0., size.y * 0.5, size)],
    }))
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Scenery>>,
    mut glows: ResMut<Assets<StandardMaterial>>,
    patterns: Res<Patterns>,
    pictures: Res<Pictures>,
) {
    for (i, name) in MODELS.into_iter().enumerate() {
        commands.spawn((
            Piece::Part(i),
            Prop(name),
            Transform::default(),
            Visibility::Hidden,
        ));
        if let Some(collider) = body(SET[i]) {
            commands.spawn((
                Body(i),
                RigidBody::Static,
                collider,
                ColliderDisabled,
                Transform::from_xyz(0., -20., 0.),
            ));
        }
    }
    let glow = glows.add(StandardMaterial {
        base_color: Color::linear_rgba(2.1, 1.35, 0.55, 0.50),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for (n, kind) in Kind::ALL.into_iter().enumerate() {
        let model = SET.iter().position(|k| *k == kind).expect("in the set");
        commands.spawn((
            Piece::Light(n),
            Prop(MODELS[model]),
            Ghost(glow.clone()),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    let turned = Quat::from_rotation_y(CHEST_TURN);
    let chest = Transform::from_translation(CHEST).with_rotation(turned);
    commands.spawn((Prop("Truhe"), chest, Visibility::Inherited));
    commands.spawn((Piece::Heap, Prop("Truheninhalt"), chest, Visibility::Hidden));
    // The lid turns around its hinge at the back.
    commands.spawn((
        Piece::Lid,
        Prop("Truhendeckel"),
        Transform::from_translation(CHEST + turned * HINGE).with_rotation(turned),
        Visibility::Inherited,
    ));
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(CHEST_SIZE.x, CHEST_SIZE.y, CHEST_SIZE.z),
        Transform::from_translation(CHEST + Vec3::Y * (CHEST_SIZE.y / 2.)).with_rotation(turned),
    ));
    let wall = Quat::from_rotation_y(-FRAC_PI_2);
    commands.spawn((
        Prop("Kartentafel"),
        Transform::from_translation(BOARD).with_rotation(wall),
        Visibility::Inherited,
    ));
    let sheet = meshes.add(Cuboid::new(CARD, CARD, 0.012));
    let front = meshes.add(Rectangle::new(CARD * 0.93, CARD * 0.93));
    let paper = paints.add(patterns.paint("papier", Color::srgb(1., 0.97, 0.90)));
    for (card, image) in pictures.0.iter().enumerate() {
        let mut picture = patterns.paint("papier", Color::WHITE);
        picture.base.base_color_texture = Some(image.clone());
        commands
            .spawn((
                Piece::Card(card),
                Mesh3d(sheet.clone()),
                MeshMaterial3d(paper.clone()),
                Transform::from_translation(hook(card)).with_rotation(wall),
                Visibility::Inherited,
            ))
            .with_children(|on| {
                on.spawn((
                    Mesh3d(front.clone()),
                    MeshMaterial3d(paints.add(picture)),
                    Transform::from_xyz(0., 0., 0.0075),
                    NotShadowCaster,
                ));
                on.spawn((
                    Piece::Sticker(card),
                    Prop("Sternchen"),
                    Transform::from_xyz(0.19, 0.19, 0.03),
                    Visibility::Hidden,
                ));
            });
    }
}

/// Solid bodies follow the plan of the buildings. A part that comes to rest
/// where Leonie stands waits until she has moved on.
fn solidify(
    mut commands: Commands,
    game: Res<Journey>,
    mut bodies: Query<(Entity, &Body, &mut Transform, Has<ColliderDisabled>)>,
) {
    for (entity, body, mut t, off) in &mut bodies {
        match game.bricks.solid(body.0) {
            None if off => {}
            None => {
                commands.entity(entity).insert(ColliderDisabled);
            }
            Some(place) => {
                if *t != place {
                    *t = place;
                }
                if off && !game.bricks.crowds(body.0, game.player.feet) {
                    commands.entity(entity).remove::<ColliderDisabled>();
                }
            }
        }
    }
}

/// The part or card that floats above the open chest
fn offer(lid: f32, now: f32) -> Transform {
    let up = lid * lid * (3. - 2. * lid);
    Transform {
        translation: CHEST
            + Quat::from_rotation_y(CHEST_TURN) * vec3(0., 0.45 + 0.78 * up, 0.10)
            + Vec3::Y * 0.035 * (now * 2.2).sin(),
        rotation: Quat::from_rotation_y(CHEST_TURN),
        scale: Vec3::splat(0.35 + 0.5 * up),
    }
}

/// How the whole building cheers: every part hops, one after the other
fn cheer(bricks: &Bricks, i: usize, now: f32) -> f32 {
    let Some(party) = &bricks.party else {
        return 0.;
    };
    let Some(n) = party.parts.iter().position(|p| *p == i) else {
        return 0.;
    };
    let t = (now - party.tick as f32) * 0.01 - 0.35 - 0.07 * n as f32;
    if !(0. ..2.7).contains(&t) {
        return 0.;
    }
    0.075 * (t / 0.9 * PI).sin().abs() * (1. - t / 2.7)
}

/// What glides from frame to frame
#[derive(Default)]
struct Eased {
    light: Option<Transform>,
    /// How far each card has come down from the wall
    cards: [f32; CARDS.len()],
    last: f32,
}

fn present(
    game: Res<Journey>,
    menu: Res<Menu>,
    frame: Res<crate::clock::Frame>,
    camera: Single<&Transform, (With<Camera3d>, Without<Piece>)>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
    mut eased: Local<Eased>,
) {
    let Eased { light, cards, last } = &mut *eased;
    let bricks = &game.bricks;
    let ahead = frame.fraction();
    let now = game.tick as f32 + ahead;
    let ticks = (now - *last).clamp(0., 10.);
    *last = now;
    let seconds = now * 0.01;
    let step = game.player.previous.lerp(game.player.feet, ahead) - game.player.feet;
    let chosen = match game.interaction() {
        Some(Interaction::Lift(i)) if menu.page == Page::Playing && !bricks.slides(i) => Some(i),
        _ => None,
    };
    let offered = bricks.carried.is_none() && bricks.lid > 0.;
    let shake = f32::from(bricks.tidying.min(TIDY)) / f32::from(TIDY);
    // The light glides over to the next cell.
    let goal = bricks
        .carried
        .zip(bricks.preview)
        .map(|(i, p)| super::lay(SET[i], p.centre(SET[i]), p.rotation(SET[i])));
    *light = goal.map(|goal| match *light {
        Some(old) if old.translation.distance(goal.translation) < 1.6 => {
            let share = 1. - 0.80_f32.powf(ticks);
            Transform {
                translation: old.translation.lerp(goal.translation, share),
                rotation: old.rotation.slerp(goal.rotation, share),
                ..goal
            }
        }
        _ => goal,
    });
    for (piece, mut t, mut visible) in &mut pieces {
        let mut show = true;
        match *piece {
            Piece::Part(i) => {
                if bricks.carried == Some(i) {
                    *t = game.carried_brick();
                    t.translation += step;
                    if game.player.speed > 0.1 && game.player.grounded && !game.crawling() {
                        t.translation.y += game.player.step.sin().abs() * 0.03;
                    }
                } else if let Some(pose) = bricks.pose(i, now) {
                    *t = pose;
                    show = !game.stowed(pose.translation.xz());
                    t.translation.y += cheer(bricks, i, now);
                    if chosen == Some(i) {
                        t.translation.y += 0.05 * (seconds * 6.).sin().abs();
                    }
                    if shake > 0. {
                        let wave = (seconds * 47. + i as f32 * 1.9).sin();
                        t.rotation *= Quat::from_rotation_z(wave * 0.05 * shake);
                        t.translation.y += 0.03 * shake * (wave * 0.5 + 0.5);
                    }
                } else if offered && bricks.next() == Some(i) {
                    let place = offer(bricks.lid, seconds);
                    let turn = Quat::from_rotation_y(seconds * 0.7);
                    let half = SET[i].half();
                    // Long parts have to fit above the chest as well.
                    let scale = place.scale * (0.62 / half.x.max(half.y)).min(1.);
                    *t = Transform {
                        translation: place.translation + Vec3::Y * (0.10 - half.y * scale.y * 0.4),
                        rotation: place.rotation * turn,
                        scale,
                    };
                } else {
                    show = false;
                }
            }
            Piece::Light(n) => {
                let kind = bricks.carried.map(|i| SET[i]);
                match *light {
                    Some(place) if kind == Some(Kind::ALL[n]) => {
                        *t = place;
                        t.scale = Vec3::splat(1.015 + 0.02 * (seconds * 4.5).sin());
                    }
                    _ => show = false,
                }
            }
            Piece::Lid => {
                let u = bricks.lid;
                let open =
                    1.22 * u * u * (3. - 2. * u) + 0.05 * (u * PI).sin() * (seconds * 9.).sin();
                let rattle = 0.03 * shake * (seconds * 51.).sin().abs();
                t.rotation =
                    Quat::from_rotation_y(CHEST_TURN) * Quat::from_rotation_x(-open - rattle);
            }
            Piece::Heap => {
                let full = Kind::ALL.iter().map(|k| bricks.left(*k)).sum::<usize>() as f32;
                show = full > 0.5 && bricks.lid > 0.;
                let level = 0.42 * (1. - full / COUNT as f32);
                let goal = CHEST.y - level;
                t.translation.y += (goal - t.translation.y) * (1. - 0.94_f32.powf(ticks));
            }
            Piece::Card(k) => {
                // The chosen card comes down from the wall.
                let goal = f32::from(u8::from(offered && bricks.choice == Choice::Card(k)));
                cards[k] += (goal - cards[k]) * (1. - 0.90_f32.powf(ticks));
                let u = cards[k];
                let place = offer(bricks.lid, seconds);
                let eye = camera.translation - place.translation;
                let face = Transform::default().looking_to(-eye, Vec3::Y).rotation;
                let sway = Quat::from_rotation_z(0.03 * (seconds * 1.3 + k as f32 * 1.7).sin());
                let wall = Quat::from_rotation_y(-FRAC_PI_2) * sway;
                t.translation = hook(k).lerp(place.translation + Vec3::Y * 0.25, u)
                    + Vec3::Y * 0.5 * u * (1. - u);
                t.rotation = wall.slerp(face, u);
                t.scale = Vec3::splat(1. + 0.5 * u);
            }
            Piece::Sticker(k) => {
                show = bricks.stars & 1 << k != 0;
                let fresh = bricks.party.as_ref().filter(|p| p.card == k);
                let age = fresh.map_or(1., |p| ((now - p.tick as f32) / 60.).clamp(0., 1.));
                let pop = age * (1. + 1.4 * (1. - age) * (age * PI).sin());
                t.scale = Vec3::splat(0.30 * pop.max(0.01));
                t.rotation = Quat::from_rotation_z(-0.2 + (1. - age) * TAU);
            }
        }
        visible.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_card_and_the_chest_have_a_model() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/bausteine");
        let b = std::fs::read(path.join("Bausteine.glb")).unwrap();
        let length = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        let file: serde_json::Value = serde_json::from_slice(&b[20..20 + length]).unwrap();
        let nodes = file["nodes"].as_array().unwrap();
        let size = |name: &str| {
            let node = nodes
                .iter()
                .find(|n| n["name"] == name)
                .unwrap_or_else(|| panic!("no model {name}"));
            let mesh = &file["meshes"][node["mesh"].as_u64().unwrap() as usize];
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for part in mesh["primitives"].as_array().unwrap() {
                let i = part["attributes"]["POSITION"].as_u64().unwrap() as usize;
                let get = |key: &str| {
                    let v = file["accessors"][i][key].clone();
                    Vec3::from_array(serde_json::from_value(v).unwrap())
                };
                lo = lo.min(get("min"));
                hi = hi.max(get("max"));
            }
            (lo, hi)
        };
        for (i, name) in MODELS.into_iter().enumerate() {
            let (lo, hi) = size(name);
            let half = SET[i].half();
            // The wood fills its cells, with a hair's breadth between two parts.
            assert!(lo.y.abs() < 0.006, "{name} {lo}");
            assert!((hi.y - SET[i].tall()).abs() < 0.03, "{name} {hi}");
            if SET[i] != Kind::Flag {
                assert!(
                    (hi.x - half.x).abs() < 0.02 && (lo.x + half.x).abs() < 0.02,
                    "{name}"
                );
                assert!(hi.z <= half.z + 0.012, "{name} {hi}");
            }
        }
        for name in ["Truhe", "Truhendeckel", "Truheninhalt", "Kartentafel"] {
            size(name);
        }
        for i in 1..=CARDS.len() {
            assert!(path.join(format!("Karte{i}.png")).is_file());
        }
    }

    #[test]
    fn bodies_are_as_high_as_the_plan() {
        for kind in Kind::ALL {
            let Some(body) = body(kind) else { continue };
            let size = body.shape_scaled().compute_local_aabb();
            let size = (size.mins, size.maxs);
            assert!((size.1.y - kind.tall()).abs() < 0.001, "{kind:?}");
            assert!((size.1.x - kind.half().x).abs() < 0.001, "{kind:?}");
            assert!(size.0.y.abs() < 0.001, "{kind:?}");
        }
    }
}
