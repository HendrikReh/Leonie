//! Models that the code places by name. art/freunde, art/requisiten and
//! art/insel export them as nodes with their origin at the feet or the grip.
use crate::{movement::Journey, view::Presenting};
use bevy::{
    gltf::{Gltf, GltfMaterial, GltfMaterialName, GltfMesh, GltfNode},
    light::NotShadowCaster,
    platform::collections::HashMap,
    prelude::*,
};

pub struct Props;
impl Plugin for Props {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stock>()
            .add_systems(PreUpdate, furnish)
            .add_systems(Update, (breathe, swing).after(Presenting));
    }
}

const FILES: [&str; 9] = [
    "freunde/Freunde.glb",
    "schatten/Schattenlinge.glb",
    "eule/Eule.glb",
    "requisiten/Requisiten.glb",
    "insel/Herzinsel.glb",
    "titel/Titel.glb",
    "bausteine/Bausteine.glb",
    "spielplatz/Spielplatz.glb",
    "lichtung/Lichtung.glb",
];

/// Shows the model with this name below its entity.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Prop(pub &'static str);

/// Shows the whole model in this one material.
#[derive(Component)]
pub struct Ghost(pub Handle<StandardMaterial>);

/// A movable piece of a prop: "Schweif" of "Luna.Schweif"
#[derive(Component)]
struct Limb {
    kind: Kind,
    /// −1 left, 1 right, 0 in the middle
    side: f32,
    rest: Transform,
    /// Speed of the owner that the limb still trails behind, and its change
    drag: Vec3,
    pull: Vec3,
    seen: Option<Vec3>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Ear,
    Tail,
    Wing,
    /// Wing of a butterfly that folds upwards
    Flutter,
    Eyes,
    Arm,
}
impl Limb {
    fn new(name: &str, rest: Transform) -> Option<Self> {
        let mut words = name.split('.');
        let kind = match words.next()? {
            "Ohr" => Kind::Ear,
            "Schweif" => Kind::Tail,
            "Flügel" => Kind::Wing,
            "Falter" => Kind::Flutter,
            "Augen" => Kind::Eyes,
            "Arm" => Kind::Arm,
            _ => return None,
        };
        Some(Self {
            kind,
            side: match words.next() {
                Some("L") => -1.,
                Some("R") => 1.,
                _ => 0.,
            },
            rest,
            drag: Vec3::ZERO,
            pull: Vec3::ZERO,
            seen: None,
        })
    }
}

/// Props with limbs live: they breathe, blink and move their ears.
#[derive(Component)]
struct Alive {
    rest: Transform,
    phase: f32,
}

/// What a living prop feels, on top of the small movements it makes by itself
#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// 1 pricked up, −1 laid back
    pub ears: f32,
    /// 1 with closed eyes
    pub shut: f32,
    /// 1 with both arms above the head
    pub arms: f32,
    /// 1 with a restless tail
    pub tail: f32,
}

/// Keeps the eyes of a living prop closed.
#[derive(Component)]
pub struct Asleep;

#[derive(Resource)]
struct Stock(Vec<Handle<Gltf>>);
impl FromWorld for Stock {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        Self(FILES.iter().map(|f| server.load(*f)).collect())
    }
}

type Paint = (String, Handle<StandardMaterial>);
type Waiting<'w, 's> =
    Query<'w, 's, (Entity, &'static Prop, Option<&'static Ghost>), Without<Furnished>>;
#[derive(Component)]
struct Furnished;

#[allow(clippy::too_many_arguments)]
fn furnish(
    mut commands: Commands,
    stock: Res<Stock>,
    files: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    shapes: Res<Assets<GltfMesh>>,
    server: Res<AssetServer>,
    waiting: Waiting,
    rests: Query<&Transform>,
    mut count: Local<u32>,
    mut index: Local<HashMap<String, GltfNode>>,
    mut paints: Local<HashMap<AssetId<GltfMaterial>, Paint>>,
) {
    if waiting.is_empty() {
        return;
    }
    if index.is_empty() {
        if !stock
            .0
            .iter()
            .all(|f| server.is_loaded_with_dependencies(f))
        {
            return;
        }
        for file in stock.0.iter().filter_map(|f| files.get(f)) {
            for (name, node) in &file.named_nodes {
                if let Some(node) = nodes.get(node) {
                    index.insert(name.to_string(), node.clone());
                }
            }
            for (name, material) in &file.named_materials {
                // Bevy keeps the finished material beside the one from the file.
                let finished = material
                    .path()
                    .and_then(|path| server.get_handle(format!("{path}/std")));
                if let Some(handle) = finished {
                    paints.insert(material.id(), (name.to_string(), handle));
                }
            }
        }
    }
    for (entity, prop, ghost) in &waiting {
        let show = |commands: &mut Commands, parent: Entity, node: &GltfNode| {
            let Some(mesh) = node.mesh.as_ref().and_then(|m| shapes.get(m)) else {
                return;
            };
            for part in &mesh.primitives {
                if let Some(Ghost(glow)) = ghost {
                    commands.spawn((
                        ChildOf(parent),
                        Mesh3d(part.mesh.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::default(),
                        NotShadowCaster,
                    ));
                    continue;
                }
                let Some((name, material)) =
                    part.material.as_ref().and_then(|m| paints.get(&m.id()))
                else {
                    continue;
                };
                commands.spawn((
                    ChildOf(parent),
                    Mesh3d(part.mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    GltfMaterialName(name.clone()),
                    Transform::default(),
                ));
            }
        };
        let Some(node) = index.get(prop.0) else {
            panic!("no model named {}", prop.0);
        };
        commands.entity(entity).insert(Furnished);
        show(&mut commands, entity, node);
        let mut alive = false;
        for (name, node) in index.iter() {
            let Some(limb) = name
                .strip_prefix(prop.0)
                .and_then(|rest| rest.strip_prefix('.'))
                .and_then(|name| Limb::new(name, node.transform))
            else {
                continue;
            };
            alive = true;
            let id = commands
                .spawn((ChildOf(entity), limb, node.transform, Visibility::Inherited))
                .id();
            show(&mut commands, id, node);
        }
        if alive {
            *count += 1;
            commands.entity(entity).insert(Alive {
                rest: rests.get(entity).copied().unwrap_or_default(),
                phase: *count as f32 * 2.4,
            });
        }
    }
}

fn breathe(game: Res<Journey>, mut living: Query<(&Alive, &mut Transform)>) {
    let now = game.tick as f32 * 0.01;
    for (alive, mut t) in &mut living {
        let air = 0.016 * (now * 2.3 + alive.phase).sin();
        t.scale = alive.rest.scale * Vec3::new(1. - air * 0.6, 1. + air, 1. - air * 0.6);
    }
}

/// 1 for the short moment of a blink or a flick, else 0
fn now_and_then(now: f32, phase: f32, pause: f32, length: f32) -> f32 {
    let t = (now + phase * 1.7).rem_euclid(pause + phase.sin() * 0.6);
    if t < length {
        (t / length * std::f32::consts::PI).sin()
    } else {
        0.
    }
}

/// Ears stand up straight or lie flat to the side and back.
fn laid_back(ears: f32, side: f32) -> Quat {
    let ears = ears.clamp(-1., 1.);
    let flat = (-ears).max(0.);
    Quat::from_rotation_z(side * (0.10 * ears.max(0.) - 0.62 * flat))
        * Quat::from_rotation_x(-0.45 * flat)
}

fn swing(
    game: Res<Journey>,
    owners: Query<(&Alive, &GlobalTransform, Has<Asleep>, Option<&Mood>)>,
    mut limbs: Query<(&mut Limb, &mut Transform, &ChildOf), Without<Alive>>,
    mut last: Local<u64>,
) {
    let ticks = game.tick.saturating_sub(*last).min(12);
    *last = game.tick;
    let now = game.tick as f32 * 0.01;
    for (mut limb, mut t, parent) in &mut limbs {
        let Ok((alive, place, asleep, mood)) = owners.get(parent.0) else {
            continue;
        };
        let mood = mood.copied().unwrap_or_default();
        let spot = place.translation();
        let before = limb.seen.replace(spot).unwrap_or(spot);
        if ticks > 0 {
            // Teleports between areas are no gust of wind.
            let speed = if before.distance(spot) > 1.5 {
                Vec3::ZERO
            } else {
                place.rotation().inverse() * (spot - before) / (ticks as f32 * 0.01)
            };
            let speed = speed.clamp_length_max(5.);
            for _ in 0..ticks {
                let pull = limb.pull + (speed - limb.drag) * 1.5 - limb.pull * 0.16;
                limb.pull = pull;
                limb.drag += pull * 0.01;
            }
        }
        let (side, phase, drag) = (limb.side, alive.phase, limb.drag);
        let turn = match limb.kind {
            Kind::Ear => {
                let flick = now_and_then(now + side * 0.9, phase, 3.7, 0.34);
                Quat::from_rotation_z(
                    side * (0.05 * (now * 1.9 + phase).sin() - 0.30 * flick) + drag.x * 0.10,
                ) * Quat::from_rotation_x(-drag.z * 0.10 + drag.y * 0.07)
                    * laid_back(mood.ears, side)
            }
            Kind::Tail => {
                let beat = now * (2.1 + drag.length() * 0.6) + phase;
                let lash = mood.tail * 0.34 * (now * 9.).sin();
                Quat::from_rotation_y(0.24 * beat.sin() + drag.x * 0.12 + lash)
                    * Quat::from_rotation_z(0.07 * (beat * 0.8 + 1.).sin())
                    * Quat::from_rotation_x(0.08 * (beat * 1.3).cos() + drag.y * 0.10)
            }
            Kind::Wing => {
                let beat = (now * 15. + phase).sin();
                Quat::from_rotation_z(side * (0.14 + 0.42 * beat - drag.y * 0.10))
                    * Quat::from_rotation_y(-side * 0.22 * (now * 15. + phase + 1.).sin())
            }
            Kind::Flutter => {
                // Quick strokes and short glides
                let glide = (now * 0.9 + phase).sin().max(0.) * 0.7;
                let beat = 0.5 + 0.5 * (now * 13. + phase * 3.).sin();
                Quat::from_rotation_y(-side * (0.12 + 1.15 * beat * (1. - glide)))
            }
            Kind::Arm => {
                Quat::from_rotation_z(side * (2.55 * mood.arms + 0.05 * (now * 2.3 + phase).sin()))
            }
            Kind::Eyes => {
                let shut = if asleep {
                    1.
                } else {
                    now_and_then(now, phase, 3.4, 0.17).max(mood.shut.clamp(0., 1.))
                };
                t.scale = limb.rest.scale * Vec3::new(1., 1. - 0.90 * shut, 1.);
                continue;
            }
        };
        t.rotation = limb.rest.rotation * turn;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_follow_their_names() {
        let ear = Limb::new("Ohr.L", Transform::IDENTITY).unwrap();
        assert_eq!((ear.kind, ear.side), (Kind::Ear, -1.));
        let tail = Limb::new("Schweif", Transform::IDENTITY).unwrap();
        assert_eq!((tail.kind, tail.side), (Kind::Tail, 0.));
        assert!(Limb::new("Pink", Transform::IDENTITY).is_none());
    }

    #[test]
    fn blinks_are_short_and_repeat() {
        let shut = (0..2000)
            .filter(|t| now_and_then(*t as f32 * 0.01, 1., 3.4, 0.17) > 0.)
            .count();
        assert!((60..=120).contains(&shut), "{shut} ticks");
    }
}
