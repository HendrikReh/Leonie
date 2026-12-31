//! The scene roots stay attached to the original gameplay anchors. Only the
//! animation sample changes when the story takes over from the controller.
use crate::{
    Journey,
    glide::Flight,
    luna::Who,
    movement::{Goal, Interaction},
    play::Toy,
    playground::Play,
    view::Part,
    voice::Line,
};
use bevy::{
    animation::AnimatedBy,
    app::AnimationSystems,
    gltf::{Gltf, GltfExtras},
    prelude::*,
};
use std::collections::HashMap;

pub struct Actors;
impl Plugin for Actors {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn)
            .add_systems(Update, (enter, bind, animate).chain())
            .add_systems(PostUpdate, follow_light.before(TransformSystems::Propagate))
            .add_systems(
                PostUpdate,
                adjust
                    .after(AnimationSystems)
                    .before(TransformSystems::Propagate),
            );
    }
}

pub(crate) use crate::intent::Actor;
impl Actor {
    fn file(self) -> &'static str {
        match self {
            Self::Leonie => "leonie/Leonie.glb",
            Self::Ina => "ina/Ina.glb",
        }
    }
    fn story(self) -> &'static str {
        match self {
            Self::Leonie => "pair/leonie.glb",
            Self::Ina => "pair/ina.glb",
        }
    }
}
/// Both files stay loaded as a whole. Asking the server for a single scene or
/// clip reads the entire file again and respawns the figure when it arrives.
#[derive(Component)]
struct Model {
    body: Handle<Gltf>,
    story: Handle<Gltf>,
}
#[derive(Component)]
pub(crate) struct Rig(pub(crate) Actor, HashMap<String, AnimationNodeIndex>);
#[derive(Component)]
struct Wardrobe(String);

fn spawn(mut commands: Commands, server: Res<AssetServer>, parts: Query<(Entity, &Part)>) {
    // A broad fill and a warm rim rotate with the camera. Keep the range
    // short so the distant scenery retains its own lighting.
    for (offset, intensity, rgb) in [
        (vec3(-1.3, 1.05, -1.05), 62000., 0xffca8c),
        (vec3(0.62, 0.22, 1.25), 46000., 0xffe6da),
    ] {
        commands.spawn((
            PortraitLight(offset, intensity),
            PointLight {
                color: crate::room::colour(rgb),
                intensity,
                radius: 0.55,
                range: 3.7,
                ..default()
            },
        ));
    }
    for (entity, part) in &parts {
        let actor = match part {
            Part::Player => Actor::Leonie,
            Part::Friend(Toy::Ina, _) => Actor::Ina,
            _ => continue,
        };
        commands.spawn((
            actor,
            Model {
                body: server.load(actor.file()),
                story: server.load(actor.story()),
            },
            ChildOf(entity),
            Transform::default(),
            Visibility::default(),
        ));
    }
}

fn enter(
    mut commands: Commands,
    server: Res<AssetServer>,
    files: Res<Assets<Gltf>>,
    waiting: Query<(Entity, &Model), Without<WorldAssetRoot>>,
) {
    for (entity, model) in &waiting {
        if server.is_loaded_with_dependencies(&model.body)
            && server.is_loaded_with_dependencies(&model.story)
            && let Some(file) = files.get(&model.body)
        {
            commands
                .entity(entity)
                .insert(WorldAssetRoot(file.scenes[0].clone()));
        }
    }
}

#[derive(Component)]
struct PortraitLight(Vec3, f32);

fn follow_light(
    game: Res<Journey>,
    camera: Query<&Transform, (With<Camera3d>, Without<PortraitLight>)>,
    mut lights: Query<(&PortraitLight, &mut Transform, &mut PointLight)>,
) {
    let Ok(camera) = camera.single() else { return };
    let yaw = camera.rotation.to_euler(EulerRot::YXZ).0;
    let strength = if game.scene().is_some() {
        1.
    } else if game.outside() {
        0.64
    } else {
        0.20
    };
    for (light, mut transform, mut point) in &mut lights {
        point.intensity = light.1 * strength;
        transform.translation =
            game.player.feet + Vec3::Y * 0.91 + Quat::from_rotation_y(yaw) * light.0;
    }
}

fn bind(
    mut commands: Commands,
    files: Res<Assets<Gltf>>,
    models: Query<(&Actor, &Model)>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    extras: Query<(Entity, &GltfExtras), Added<GltfExtras>>,
) {
    for (entity, extra) in &extras {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&extra.value) else {
            continue;
        };
        let actor = match value["game_id"].as_str() {
            Some("leonie.rig") => Actor::Leonie,
            Some("ina.rig") => Actor::Ina,
            Some(id @ ("leonie.day" | "leonie.witch" | "leonie.bow")) => {
                commands.entity(entity).insert(Wardrobe(id.to_string()));
                continue;
            }
            _ => continue,
        };
        let names = clip_names(actor);
        let Some((body, story)) = models
            .iter()
            .find(|(a, _)| **a == actor)
            .and_then(|(_, m)| files.get(&m.body).zip(files.get(&m.story)))
        else {
            continue;
        };
        let clips = body.animations[..names.len()]
            .iter()
            .chain(&story.animations[..1])
            .cloned();
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        let tracks = names
            .iter()
            .copied()
            .chain(["Story"])
            .map(str::to_owned)
            .zip(nodes)
            .collect();
        commands
            .entity(entity)
            .insert((AnimationGraphHandle(graphs.add(graph)), Rig(actor, tracks)));
    }
}

// Both exported roots share the same origin, 43 cm to the right of Leonie's feet.
pub fn paired(game: &Journey) -> Option<f32> {
    if let Some(t) = game.scene() {
        return Some(t as f32 * 0.01);
    }
    (game.goal == Goal::Hug && game.awake() && game.friends.held.is_none())
        .then(|| 36.4 + (game.tick - game.hug_start) as f32 * 0.022)
}

pub(crate) fn sample(actor: Actor, g: &Journey) -> (&'static str, f32) {
    if let Some(s) = paired(g) {
        return ("Story", s);
    }
    let t = g.tick as f32 * 0.01;
    let run = |phase: f32| {
        (
            "Run",
            phase.rem_euclid(std::f32::consts::TAU) * 0.8 / std::f32::consts::TAU,
        )
    };
    if actor == Actor::Ina {
        if !g.awake() {
            return if g.friends.held == Some(Toy::Ina) {
                ("Carry", t % 2.)
            } else {
                ("Plush", t % 2.)
            };
        }
        if matches!(
            g.travel_line(),
            Some(Line::Invite | Line::Island | Line::Bud)
        ) || g.says(Who::Ina)
            || (g.enchanted() && g.garden_reaction().is_some_and(|line| line != Line::Trio))
        {
            return ("Talk", t % 2.);
        }
        if g.in_round() {
            return if g.games.ina.speed() > 0.35 {
                run(g.heart.step)
            } else if g.ina_hop(0.) > 0. {
                ("Talk", t % 2.)
            } else {
                ("Plush", t % 2.)
            };
        }
        return if g.player.speed > 0.1 && g.ina_seat().is_none() {
            run(g.heart.step)
        } else {
            ("Plush", t % 2.)
        };
    }
    if let Some(f) = g.slide_progress() {
        return ("Slide", f * 2.6);
    }
    if let Some(Interaction::Play(toy)) = g.riding()
        && matches!(toy, Play::Swing(_) | Play::Chute)
    {
        return ("Slide", 1.25);
    }
    if g.seated() {
        return ("Slide", 1.25);
    }
    if g.riding().is_some() || g.crawling() {
        return ("Idle", t % 3.);
    }
    if g.goal == Goal::Hug {
        return ("Hug", (g.tick - g.hug_start) as f32 * 0.015);
    }
    if g.loaded() {
        return ("Carry", t % 2.4);
    }
    if g.airborne() {
        return (
            "Jump",
            (0.64 - 0.055 * g.player.vertical_speed()).clamp(0.24, 0.96),
        );
    }
    if let Some(wave) = g.heart.pulse
        && g.tick - wave.start < 86
        && g.player.speed < 0.1
    {
        return ("Magic", (g.tick - wave.start) as f32 * 0.027);
    }
    if g.player.speed > 0.1 {
        run(g.player.step)
    } else {
        ("Idle", t % 3.)
    }
}

/// She changes her clothes only once, never on the way into the den. The bow
/// belongs to her everyday clothes.
fn wears(g: &Journey, clothes: &str) -> bool {
    (clothes == "leonie.witch") == g.wears_hat()
}

fn animate(
    g: Res<Journey>,
    mut players: Query<(&mut AnimationPlayer, &Rig)>,
    mut outfits: Query<(&Wardrobe, &mut Visibility)>,
    mut roots: Query<(&Actor, &mut Transform)>,
) {
    for (mut player, rig) in &mut players {
        let (name, s) = sample(rig.0, &g);
        let node = rig.1[name];
        if player.animation(node).is_none() {
            player.stop_all();
        }
        player.play(node).pause().set_seek_time(s);
    }
    for (id, mut vis) in &mut outfits {
        *vis = if wears(&g, &id.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (actor, mut root) in &mut roots {
        *root = if *actor == Actor::Leonie || paired(&g).is_some() {
            Transform::IDENTITY
        } else if g.friends.held == Some(Toy::Ina) {
            Transform::from_xyz(0., -0.21, 0.).with_scale(Vec3::splat(0.44))
        } else {
            Transform::from_xyz(0., -0.545, 0.).with_scale(Vec3::splat(0.88))
        };
    }
}

// Override only the joints whose movement depends on gameplay, after sampling
// the authored pose and before Bevy computes the final skinning matrices.
fn adjust(
    g: Res<Journey>,
    flight: Res<Flight>,
    rigs: Query<&Rig>,
    mut joints: Query<(&Name, &AnimatedBy, &mut Transform)>,
) {
    if paired(&g).is_some() {
        face(&rigs, &mut joints);
        return;
    }
    let climb = matches!(g.riding(), Some(Interaction::Up | Interaction::Down));
    let toy = g.play_pose().map_or(0., |p| p.share);
    let crawl = g.crawling();
    let track = sample(Actor::Leonie, &g).0;
    let rider = g.friends.held.filter(|_| crawl);
    for (name, by, mut bone) in &mut joints {
        let (joint, side) = name.as_str().split_once('.').unwrap_or((name.as_str(), ""));
        if !rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie) {
            if rider == Some(Toy::Ina)
                && let Some(pose) = astride(joint, side)
            {
                bone.rotation = pose;
            }
            continue;
        }
        let swing = g.player.step.sin() * if side == "L" { 1. } else { -1. };
        if toy > 0. {
            if joint == "Root"
                && let Some(low) = g.play_squat()
            {
                bone.translation.y = bone.translation.y.lerp(low, toy);
            }
            if let Some(pose) = g.play_joint(joint, side) {
                bone.rotation = bone.rotation.slerp(pose, toy);
            }
            continue;
        }
        let angle = match joint {
            "Root" if track == "Jump" => {
                bone.translation.y = 0.444;
                continue;
            }
            "Root" if crawl => {
                bone.translation.y = 0.28;
                continue;
            }
            "Spine" if crawl => 1.2,
            "Head" if crawl => -0.96,
            "Arm" if crawl => -1.2 + swing * 0.4,
            "Thigh" if crawl => -0.4 - swing * 0.3,
            "Shin" if crawl => 1.88,
            // The friend or the building brick on her back rests on the cape.
            "Cape" if crawl && g.loaded() => -0.3,
            "Arm" if climb => -1.88 + swing * 0.62,
            "Thigh" if climb => -0.55 - swing * 0.52,
            "Shin" if climb => 0.65 + swing * 0.55,
            "Thigh" if track == "Carry" && g.player.speed > 0.1 => swing * 0.62,
            "Shin" if track == "Carry" && g.player.speed > 0.1 => 0.65 * swing.max(0.),
            _ => continue,
        };
        bone.rotation = Quat::from_rotation_x(angle);
    }
    // Both hands on the wood, the back leans into it
    let push = g.bricks.lean;
    if push > 0.01 && matches!(track, "Run" | "Idle") {
        let effort = 0.05 * (g.player.step * 2.).sin();
        for (name, by, mut bone) in &mut joints {
            let (joint, side) = name.as_str().split_once('.').unwrap_or((name.as_str(), ""));
            let inwards = if side == "L" { -0.16 } else { 0.16 };
            let pose = match joint {
                "Spine" => Quat::from_rotation_x(0.42 + effort),
                "Head" => Quat::from_rotation_x(-0.26 - effort),
                "Arm" => Quat::from_rotation_y(inwards) * Quat::from_rotation_x(-1.22 - effort),
                _ => continue,
            };
            if rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie) {
                bone.rotation = bone.rotation.slerp(pose, push);
            }
        }
    }
    if g.in_round() || g.in_foam() {
        games(&g, &rigs, &mut joints);
    }
    if g.staying().is_some() || g.enjoys(0.) > 0. {
        for (name, by, mut bone) in &mut joints {
            let (joint, side) = name.as_str().split_once('.').unwrap_or((name.as_str(), ""));
            if rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie)
                && let Some((pose, share)) = g.wash_joint(joint, side)
            {
                bone.rotation = bone.rotation.slerp(pose, share);
            }
        }
    }
    if g.says(Who::Leonie) {
        // Only the live dialogue track owns this gesture.
        let open = 0.05 + 0.11 * (g.tick as f32 * 0.17).sin().abs();
        for (name, by, mut bone) in &mut joints {
            if name.as_str() == "Jaw" && rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie) {
                bone.rotation = Quat::from_rotation_x(open);
            }
        }
    }
    let hush = g.hushes(0.);
    if hush > 0. {
        for (name, by, mut bone) in &mut joints {
            let (joint, side) = name.as_str().split_once('.').unwrap_or((name.as_str(), ""));
            if rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie)
                && let Some(pose) = finger(joint, side)
            {
                bone.rotation = bone.rotation.slerp(pose, hush);
            }
        }
    }
    if flight.on > 0. {
        for (name, by, mut bone) in &mut joints {
            let (joint, side) = name.as_str().split_once('.').unwrap_or((name.as_str(), ""));
            if rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie)
                && let Some(pose) = flight.pose(joint, side)
            {
                bone.rotation = bone.rotation.slerp(pose, flight.on);
            }
        }
    }
}

/// Hands in front of the eyes, and low down behind a hiding place
fn games(
    g: &Journey,
    rigs: &Query<&Rig>,
    joints: &mut Query<(&Name, &AnimatedBy, &mut Transform)>,
) {
    let covers = [g.leonie_peeks_not(0.), g.ina_peeks_not(0.)];
    // In the foam both sit down.
    let foam = if g.in_foam() && !g.in_round() { 1. } else { 0. };
    let low = [g.ducked(0.).max(g.soak(0.)), g.ina_ducked().max(foam)];
    for (name, by, mut bone) in joints {
        let Ok(rig) = rigs.get(by.0) else { continue };
        let i = usize::from(rig.0 == Actor::Ina);
        let (joint, side) = name.as_str().split_once('.').unwrap_or((name.as_str(), ""));
        if low[i] > 0. {
            if i == 0 && joint == "Root" {
                bone.translation.y = bone.translation.y.lerp(0.21, low[i]);
            }
            if let Some(pose) = crouch(rig.0, joint, side) {
                bone.rotation = bone.rotation.slerp(pose, low[i]);
            }
        }
        if covers[i] > 0.
            && let Some(pose) = peek_not(rig.0, joint, side)
        {
            bone.rotation = bone.rotation.slerp(pose, covers[i]);
        }
    }
}

/// Ina's legs while she rides on Leonie's back
fn astride(joint: &str, side: &str) -> Option<Quat> {
    let s = if side == "L" { -1. } else { 1. };
    match joint {
        "Leg" => Some(Quat::from_rotation_y(s * 0.5) * Quat::from_rotation_x(-1.35)),
        "Shin" => Some(Quat::from_rotation_x(0.3)),
        _ => None,
    }
}

fn crouch(actor: Actor, joint: &str, side: &str) -> Option<Quat> {
    let s = if side == "L" { -1. } else { 1. };
    let (x, z) = match (actor, joint) {
        (Actor::Leonie, "Spine") => (0.46, 0.),
        (Actor::Leonie, "Head") => (-0.34, 0.),
        (Actor::Leonie, "Arm") => (-0.95, s * -0.14),
        (Actor::Leonie, "Fore") => (-0.95, s * -0.45),
        (Actor::Leonie, "Thigh") => (-1.72, s * 0.24),
        (Actor::Leonie, "Shin") => (2.05, 0.),
        (Actor::Ina, "Leg") => (-1.30, s * 0.22),
        (Actor::Ina, "Shin") => (2.20, 0.),
        _ => return None,
    };
    Some(Quat::from_rotation_z(z) * Quat::from_rotation_x(x))
}

/// One hand in front of the lips: quiet, he sleeps!
fn finger(joint: &str, side: &str) -> Option<Quat> {
    match (joint, side) {
        ("Head", _) => Some(Quat::from_rotation_y(0.10) * Quat::from_rotation_x(0.10)),
        ("Spine", _) => Some(Quat::from_rotation_x(0.12)),
        ("Arm" | "Fore" | "Hand", "R") => peek_not(Actor::Leonie, joint, side),
        _ => None,
    }
}

/// Computed from the measured hands and eyes of both models, for the left side
fn peek_not(actor: Actor, joint: &str, side: &str) -> Option<Quat> {
    let [x, y, z, w] = match (actor, joint) {
        (Actor::Leonie, "Head") => return Some(Quat::from_rotation_x(0.30)),
        (Actor::Leonie, "Cover") => return Some(Quat::from_rotation_x(lid(0.))),
        (Actor::Leonie, "Arm") => [-0.7587, -0.2042, 0.4579, 0.4160],
        (Actor::Leonie, "Fore") => [0.1279, -0.0917, 0.2776, 0.9477],
        (Actor::Leonie, "Hand") => [0.0913, -0.0160, 0.0710, 0.9932],
        (Actor::Ina, "Head") => return Some(Quat::from_rotation_x(0.74)),
        (Actor::Ina, "Arm") => [-0.4976, 0.6665, -0.0311, 0.5543],
        (Actor::Ina, "Fore") => [0.0379, 0.1050, -0.1013, 0.9886],
        _ => return None,
    };
    let s = if side == "L" { 1. } else { -1. };
    Some(Quat::from_xyzw(x, y * s, z * s, w).normalize())
}

/// The shared story clips only know the old signals: the height of each eye and
/// of the mouth. Real eyelids and the jaw follow them here.
fn face(rigs: &Query<&Rig>, joints: &mut Query<(&Name, &AnimatedBy, &mut Transform)>) {
    let leonie = |by: &AnimatedBy| rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie);
    let mut lids = [0.; 2];
    let mut jaw = 0.;
    for (name, by, bone) in &*joints {
        if leonie(by) {
            match name.as_str() {
                "Eye.L" => lids[0] = lid(bone.scale.y),
                "Eye.R" => lids[1] = lid(bone.scale.y),
                "Mouth" => jaw = bone.scale.y.clamp(0., 1.2) * 0.15,
                _ => {}
            }
        }
    }
    for (name, by, mut bone) in joints {
        let angle = match name.as_str() {
            "Cover.L" => lids[0],
            "Cover.R" => lids[1],
            "Jaw" => jaw,
            // The paired clips move the cloth and the braids as one piece.
            "CapeMid" | "CapeHem" | "BraidTip.L" | "BraidTip.R" => 0.,
            _ => continue,
        };
        if leonie(by) {
            bone.rotation = Quat::from_rotation_x(angle);
        }
    }
}

/// Angle that covers the eyeball. The same value is in art/leonie/model.py.
fn lid(open: f32) -> f32 {
    ((1. - open) * 0.70).clamp(0., 0.64)
}

pub(crate) fn clip_names(actor: Actor) -> &'static [&'static str] {
    match actor {
        Actor::Leonie => &[
            "Idle", "Wave", "Run", "Jump", "Slide", "Carry", "Hug", "Magic",
        ],
        Actor::Ina => &["Plush", "Carry", "Wake", "Talk", "Run", "Hug", "Sleep"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heart::{CUES, LENGTH};

    fn glb(path: &str) -> serde_json::Value {
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(path),
        )
        .unwrap();
        assert_eq!(&bytes[..4], b"glTF");
        let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&bytes[20..20 + length]).unwrap()
    }

    #[test]
    fn exported_tracks_and_joint_paths_agree() {
        for actor in [Actor::Ina, Actor::Leonie] {
            let model = glb(actor.file());
            let pair = glb(actor.story());
            let names = model["animations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a["name"].as_str().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(names, clip_names(actor));
            let clip = &pair["animations"][0];
            let end = clip["samplers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    let index = s["input"].as_u64().unwrap() as usize;
                    pair["accessors"][index]["max"][0].as_f64().unwrap()
                })
                .fold(0., f64::max);
            assert!(end * 100. >= LENGTH as f64 - 1.);
            fn path(file: &serde_json::Value, mut node: usize) -> Vec<&str> {
                let nodes = file["nodes"].as_array().unwrap();
                let mut out = vec![];
                loop {
                    out.push(nodes[node]["name"].as_str().unwrap());
                    let Some(parent) = nodes.iter().position(|n| {
                        n["children"]
                            .as_array()
                            .is_some_and(|children| children.iter().any(|id| id == node))
                    }) else {
                        break;
                    };
                    node = parent;
                }
                out
            }
            for channel in clip["channels"].as_array().unwrap() {
                let src = channel["target"]["node"].as_u64().unwrap() as usize;
                let dst = model["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .position(|n| n["name"] == pair["nodes"][src]["name"])
                    .unwrap();
                assert_eq!(path(&model, dst), path(&pair, src));
            }
        }
    }

    #[test]
    fn she_crawls_in_the_clothes_she_wears() {
        for awake in [false, true] {
            let mut game = if awake {
                Journey::checkpoint(true)
            } else {
                Journey::default()
            };
            for (feet, crawls) in [
                (vec3(0., 0.01, 1.), false),
                (vec3(crate::movement::DEN, 0.01, -3.1), true),
            ] {
                game.player.feet = feet;
                assert_eq!(game.crawling(), crawls);
                assert_eq!(wears(&game, "leonie.witch"), awake);
                assert_eq!(wears(&game, "leonie.day"), !awake);
                assert_eq!(wears(&game, "leonie.bow"), !awake);
            }
        }
    }

    #[test]
    fn only_the_first_hug_runs_the_whole_story() {
        let mut game = Journey::checkpoint(false);
        game.goal = Goal::Hug;
        game.hug_start = game.tick;
        assert_eq!(sample(Actor::Leonie, &game).0, "Hug");
        assert_eq!(sample(Actor::Ina, &game).0, "Carry");
        game.start_scene();
        let start = game.tick;
        for &(tick, _) in CUES {
            game.tick = start + tick;
            let expected = ("Story", tick as f32 * 0.01);
            assert_eq!(sample(Actor::Leonie, &game), expected);
            assert_eq!(sample(Actor::Ina, &game), expected);
        }
        game.tick = start + LENGTH;
        game.wake();
        assert_eq!(paired(&game), None);
        assert_eq!(game.heart.release, Some(game.tick));
        assert_eq!(Journey::checkpoint(true).heart.release, None);
        game.hug_start = game.tick;
        game.goal = Goal::Hug;
        for _ in 0..160 {
            assert!((36.39..40.).contains(&paired(&game).unwrap()));
            assert_eq!(game.scene_line(), None);
            game.tick += 1;
        }
    }
}
