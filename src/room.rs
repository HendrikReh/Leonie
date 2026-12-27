use crate::play::{CAT, Toy};
pub mod enchanted;
pub mod home;
pub mod lumies;
pub mod outdoors;
pub mod passage;
mod toys;

use crate::{
    glide, motes,
    movement::*,
    props::Prop,
    view::Part,
    world::{Patterns, Scenery},
};
use avian3d::prelude::*;
use bevy::prelude::*;
use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
};

const WHITE: u32 = 0xfff6e5;
const PINK: u32 = 0xf05289;
const PETAL: u32 = 0xffabc3;
const BERRY: u32 = 0xa42958;
const GOLD: u32 = 0xffc24a;
const INK: u32 = 0x39263a;
const MINT: u32 = 0x69d1b3;

pub fn colour(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

struct Kit<'w, 's, 'a> {
    commands: Commands<'w, 's>,
    paints: &'a mut Assets<Scenery>,
    patterns: &'a Patterns,
    /// Surface of everything placed next
    stuff: &'static str,
    palette: HashMap<(&'static str, u32), Handle<Scenery>>,
    lights: HashMap<(u32, u32), Handle<Scenery>>,
    cube: Handle<Mesh>,
    petal: Handle<Mesh>,
    ball: Handle<Mesh>,
    heart: Handle<Mesh>,
    ring: Handle<Mesh>,
    parent: Option<Entity>,
}
impl Kit<'_, '_, '_> {
    fn form(&mut self, mesh: Handle<Mesh>, at: Vec3, size: Vec3, c: u32, rot: Quat) -> Entity {
        let stuff = if c == INK { "lack" } else { self.stuff };
        let paint = self
            .palette
            .entry((stuff, c))
            .or_insert_with(|| self.paints.add(self.patterns.paint(stuff, colour(c))))
            .clone();
        let mut item = self.commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(paint),
            Transform::from_translation(at)
                .with_scale(size)
                .with_rotation(rot),
        ));
        if let Some(p) = self.parent {
            item.insert(ChildOf(p));
        }
        item.id()
    }
    /// A model from Blender, placed like a primitive
    fn prop(&mut self, name: &'static str, t: Transform) -> Entity {
        let mut item = self.commands.spawn((Prop(name), t, Visibility::Inherited));
        if let Some(p) = self.parent {
            item.insert(ChildOf(p));
        }
        item.id()
    }
    /// A colour that shines by itself. Above 1 it blooms.
    fn light(&mut self, e: Entity, c: u32, strength: f32) {
        let paint = self
            .lights
            .entry((c, strength.to_bits()))
            .or_insert_with(|| {
                self.paints
                    .add(self.patterns.paint_light(colour(c), strength))
            })
            .clone();
        self.commands
            .entity(e)
            .insert((MeshMaterial3d(paint), bevy::light::NotShadowCaster));
    }
    fn glass(&mut self, color: Color) -> Handle<Scenery> {
        self.paints.add(self.patterns.cover(
            crate::world::look("lack").expect("known surface"),
            StandardMaterial {
                base_color: color,
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.1,
                ..default()
            },
        ))
    }
    fn block(&mut self, at: Vec3, size: Vec3, c: u32) -> Entity {
        self.form(self.cube.clone(), at, size, c, Quat::IDENTITY)
    }
    fn oval(&mut self, at: Vec3, size: Vec3, c: u32) -> Entity {
        self.form(self.ball.clone(), at, size, c, Quat::IDENTITY)
    }
    fn round(&mut self, at: Vec3, d: f32, c: u32) -> Entity {
        self.oval(at, Vec3::splat(d), c)
    }
    fn roll(&mut self, at: Vec3, size: Vec3, c: u32, a: f32) {
        self.form(self.ball.clone(), at, size, c, Quat::from_rotation_z(a));
    }
    fn solid(&mut self, at: Vec3, size: Vec3) {
        self.commands.spawn((
            RigidBody::Static,
            Collider::cuboid(size.x, size.y, size.z),
            Transform::from_translation(at),
        ));
    }
    fn group(&mut self, id: &'static str, at: Vec3) -> Entity {
        let e = self
            .commands
            .spawn((
                Name::new(id),
                Transform::from_translation(at),
                Visibility::Inherited,
            ))
            .id();
        self.parent = Some(e);
        e
    }
    fn mark(&mut self, e: Entity, part: Part) {
        self.commands.entity(e).insert(part);
    }
    /// A plump heart, about `s` wide, that shines from within
    fn heart(&mut self, p: Vec3, s: f32, c: u32) -> Entity {
        let before = std::mem::replace(&mut self.stuff, "zauber");
        let e = self.form(self.heart.clone(), p, Vec3::splat(s), c, Quat::IDENTITY);
        self.stuff = before;
        e
    }
    fn butterfly(&mut self, name: &'static str, s: f32) {
        self.prop(name, Transform::from_scale(Vec3::splat(s)));
    }
}

/// A cushion with the outline of a heart, one metre wide
fn plump_heart() -> Mesh {
    use bevy::{
        asset::RenderAssetUsages, mesh::Indices, render::render_resource::PrimitiveTopology,
    };
    const AROUND: u32 = 36;
    const RINGS: u32 = 7;
    let mut points = Vec::new();
    let mut faces = Vec::new();
    for side in [1., -1.] {
        let base = points.len() as u32;
        points.push([0., 0.02, side * 0.17]);
        for ring in 1..=RINGS {
            let u = (ring as f32 / RINGS as f32 * PI / 2.).sin();
            for i in 0..AROUND {
                let a = i as f32 / AROUND as f32 * TAU;
                let y = 13. * a.cos() - 5. * (2. * a).cos() - 2. * (3. * a).cos() - (4. * a).cos();
                points.push([
                    0.5 * a.sin().powi(3) * u,
                    (0.03125 * y + 0.04) * u,
                    side * 0.17 * (1. - u * u).max(0.).sqrt(),
                ]);
                let next = (i + 1) % AROUND;
                let at = |ring: u32, i: u32| {
                    base + if ring == 0 {
                        0
                    } else {
                        1 + (ring - 1) * AROUND + i
                    }
                };
                let (a, b) = (at(ring - 1, i), at(ring - 1, next));
                let (c, d) = (at(ring, i), at(ring, next));
                let mut add = |x, y, z| {
                    faces.extend(if side > 0. { [x, z, y] } else { [x, y, z] });
                };
                add(a, c, d);
                if ring > 1 {
                    add(a, d, b);
                }
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_indices(Indices::U32(faces));
    mesh.compute_smooth_normals();
    mesh
}

pub fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Scenery>>,
    patterns: Res<Patterns>,
    server: Res<AssetServer>,
) {
    commands.insert_resource(ClearColor(colour(0xffd5bd)));
    commands.insert_resource(GlobalAmbientLight {
        color: colour(0xfff4f0),
        brightness: 675.,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            color: colour(0xffebdc),
            illuminance: 3600.,
            soft_shadow_size: Some(0.21),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(2.7, 9., 4.7).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            color: colour(0xffcd88),
            intensity: 155000.,
            range: 12.,
            radius: 0.8,
            ..default()
        },
        Transform::from_xyz(0.3, 3.8, -3.3),
        BedroomLight,
    ));
    let mut k = Kit {
        commands,
        paints: &mut paints,
        patterns: &patterns,
        stuff: "filz",
        palette: default(),
        lights: default(),
        cube: meshes.add(Cuboid::default()),
        petal: meshes.add(outdoors::petal()),
        ball: meshes.add(Sphere::new(0.5).mesh().uv(20, 14)),
        heart: meshes.add(plump_heart()),
        ring: meshes.add(Torus::new(0.93, 1.)),
        parent: None,
    };
    // The automatic camera looks in from outside. Single-sided panels
    // complete the reverse angle without hiding the room or casting shadows.
    let panel = meshes.add(Rectangle::new(1., 1.));
    let front = k.group("bedroom.front", Vec3::ZERO);
    k.commands.entity(front).insert(home::Bedroom);
    k.stuff = "putz";
    for (y, z, height, paint) in [
        (4.55, 4.55, 9.12, 0xfff6e8),
        (0.78, 4.54, 1.56, 0xffc7d7),
        (1.55, 4.53, 0.11, WHITE),
        (0.12, 4.52, 0.24, WHITE),
        (5.85, 4.53, 0.12, WHITE),
    ] {
        for (left, right) in [(-7.6, -2.9), (-0.9, 7.6)] {
            let wall = k.form(
                panel.clone(),
                vec3((left + right) * 0.5, y, z),
                vec3(right - left, height, 1.),
                paint,
                Quat::from_rotation_y(PI),
            );
            k.commands.entity(wall).insert(bevy::light::NotShadowCaster);
        }
    }
    k.stuff = "filz";
    k.parent = None;
    k.commands.spawn((
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("garten/Apfelgarten.glb"))),
        Transform::from_translation(crate::garden::ORIGIN),
        passage::PartFx::GardenScenery,
    ));
    outdoors::build(&mut k);
    passage::build(&mut k);
    k.parent = None;
    k.commands.spawn((
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("zimmer/Kinderzimmer.glb"))),
        home::Bedroom,
    ));
    bedroom(&mut k);
    home::build(&mut k, &mut meshes);
    characters(&mut k);
    for (i, p) in SPARKS.iter().enumerate() {
        let e = k.group("stardust", *p);
        k.mark(e, Part::Spark(i));
        k.prop("Sternchen", Transform::IDENTITY);
        k.commands.entity(e).insert(motes::Halo {
            color: glide::GOLD,
            size: 0.56,
            strength: 0.24,
        });
    }
    for i in 0..3 {
        let e = k.group("hug-heart", Vec3::ZERO);
        k.mark(e, Part::Heart(i));
        k.heart(Vec3::ZERO, 0.29, if i == 1 { PINK } else { PETAL });
    }
    for i in 0..18 {
        let w = k.group("herzstein.welle", Vec3::ZERO);
        k.mark(w, Part::Wave(i));
        k.heart(Vec3::ZERO, 0.19, [PINK, 0x55bbff, GOLD][i % 3]);
    }
    let e = k.group("bedroom.guide", Vec3::ZERO);
    k.mark(e, Part::Guide);
    k.butterfly("FalterRosa", 0.51);
    k.parent = None;
    k.commands.spawn((
        PointLight {
            intensity: 17000.,
            radius: 0.58,
            range: 4.,
            color: colour(0xffdebc),
            ..default()
        },
        Transform::from_translation(TENT + Vec3::new(0., 1.35, 1.33)),
    ));
    k.commands.spawn((
        Msaa::Off,
        bevy::camera::Hdr,
        bevy::pbr::ScreenSpaceAmbientOcclusion {
            quality_level: bevy::pbr::ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            radius: 0.54,
            ..default()
        },
        bevy::anti_alias::fxaa::Fxaa::default(),
        bevy::light::ShadowFilteringMethod::Gaussian,
        Camera3d::default(),
        Transform::from_xyz(0., 7.6, 11.8).looking_at(Vec3::Y, Vec3::Y),
        Part::Camera,
    ));
}

#[derive(Component)]
pub(crate) struct BedroomLight;

// Only the animated Blender nodes need gameplay components. Their children
// inherit the transform, including all of the material primitives of a toy.
pub(crate) fn bind_bedroom(
    mut commands: Commands,
    nodes: Query<(Entity, &bevy::gltf::GltfExtras), Added<bevy::gltf::GltfExtras>>,
) {
    for (entity, extras) in &nodes {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&extras.value) else {
            continue;
        };
        let Some(id) = value["game_id"]
            .as_str()
            .and_then(|id| id.strip_prefix("zimmer."))
        else {
            continue;
        };
        let part = match id {
            "Kissen.Wolke" | "Kissen.Muster" => Part::Pillow,
            "Matratze" | "Bettdecke" => Part::Mattress,
            "Wandfalter.L" => Part::WallWing(-1.),
            "Wandfalter.R" => Part::WallWing(1.),
            "Vorhaenge" => Part::Curtains,
            "Zeltdach" | "Eingang.3" | "Eingang.17" => Part::Roof,
            "Holzkatze" => Part::Pushable(CAT, 0.),
            "Auge.L" => Part::CatEye(-1.),
            "Auge.R" => Part::CatEye(1.),
            "Schwanz" => Part::Tail,
            "Klotz.1" => Part::Pushable(1, 0.23),
            "Klotz.2" => Part::Pushable(2, -0.2),
            "Klotz.3" => Part::Pushable(3, 0.23),
            "Klotz.4" => Part::Pushable(4, 0.8),
            _ => match id.strip_prefix("Mobile.").and_then(|i| i.parse().ok()) {
                Some(i) => Part::Mobile(i),
                None => continue,
            },
        };
        commands.entity(entity).insert(part);
    }
}

fn bedroom(k: &mut Kit) {
    k.solid(Vec3::new(0., -0.16, 0.), Vec3::new(13., 0.32, 9.));
    k.commands.spawn((
        PointLight {
            intensity: 16500.,
            range: 2.5,
            color: colour(0xff708e),
            radius: 0.23,
            ..default()
        },
        Transform::from_xyz(2.93, 3.98, -3.49),
    ));
    for pos in [vec3(4.2, 3.8, 1.5), vec3(-3.9, 4.0, -1.15)] {
        k.commands.spawn((
            PointLight {
                intensity: 97500.,
                range: 5.8,
                radius: 1.55,
                color: colour(0xffe5d2),
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }
    // A real cavity, with a gap between the ladder and the slide.
    k.solid(Vec3::new(DEN, BED - 0.15, -3.), Vec3::new(4.6, 0.30, 2.4));
    for side in [-1., 1.] {
        k.solid(
            Vec3::new(DEN + side * 2.22, 0.76, -3.),
            Vec3::new(0.16, 1.52, 2.4),
        );
        k.solid(
            Vec3::new(DEN + side * 1.52, 0.76, -1.89),
            Vec3::new(1.56, 1.52, 0.18),
        );
    }
    let lights = k.group("bedroom.fairy_lights", Vec3::ZERO);
    k.commands.entity(lights).insert(passage::PartFx::Bedroom);
    for i in 0..11 {
        let x = (i as f32 - 5.) * 0.38;
        let l = k.round(
            Vec3::new(DEN + x, 1.04 + 0.09 * x * x, -4.17),
            0.11,
            if i % 2 == 0 { GOLD } else { PETAL },
        );
        k.light(l, if i % 2 == 0 { GOLD } else { PETAL }, 2.6);
        k.mark(l, Part::Fairy(i));
    }
    k.parent = None;
    k.commands.spawn((
        PointLight {
            intensity: 31000.,
            range: 2.8,
            color: colour(0xffbf85),
            ..default()
        },
        Transform::from_xyz(DEN, 1.34, -2.57),
    ));
    for i in 0..MAX_BOUNCE * 2 {
        let e = k.group("bedroom.bounce_heart", Vec3::ZERO);
        k.mark(e, Part::BounceHeart(i));
        k.heart(
            Vec3::ZERO,
            0.25,
            [PINK, GOLD, MINT, 0xa88bff, WHITE][i as usize / 2],
        );
    }
    k.parent = None;
    let slope = Quat::from_rotation_x(BED.atan2(3.44));
    let size = Vec3::new(1.16, 0.1, BED.hypot(3.44));
    let mid = Vec3::new(SLIDE, BED * 0.5 - 0.04, EDGE + 1.72);
    k.commands.spawn((
        RigidBody::Static,
        Collider::cuboid(size.x, size.y, size.z),
        Transform::from_translation(mid).with_rotation(slope),
    ));

    for n in (4..=16).step_by(2) {
        let a = n as f32 * TAU / 20.;
        let p = Vec3::new(a.sin(), 0., a.cos()) * 1.67;
        k.solid(TENT + p, Vec3::new(0.86, 1.92, 0.65));
    }
    toys::arrange(k);
    k.parent = None;
}

fn characters(k: &mut Kit) {
    let avatar = k.group("Leonie", Vec3::ZERO);
    k.mark(avatar, Part::Player);
    toys::friend(
        k,
        Toy::Ina,
        Transform::from_translation(TENT + Vec3::new(-0.56, 0.605, 0.58))
            .with_rotation(Quat::from_rotation_z(-0.15)),
    );
    k.parent = None;
    let moss = k.group("heart.moss", crate::heart::PLACE + vec3(0.97, 0.16, 0.1));
    k.mark(moss, Part::Moss);
    k.prop("Mooskissen", Transform::IDENTITY);
    k.parent = None;
    for i in 0..48 {
        let light = k.round(Vec3::ZERO, 1., WHITE);
        k.light(light, if i % 3 == 0 { GOLD } else { PINK }, 4.);
        k.mark(light, Part::Glint(i));
    }
}

#[cfg(test)]
mod room_tests {
    use super::*;
    use serde_json::Value;
    fn room() -> Value {
        model("assets/zimmer/Kinderzimmer.glb")
    }
    fn model(path: &str) -> Value {
        let b = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(&b[..4], b"glTF");
        let length = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&b[20..20 + length]).unwrap()
    }
    fn node<'a>(room: &'a Value, name: &str) -> &'a Value {
        let id = format!("zimmer.{name}");
        let mut matches = room["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| n["extras"]["game_id"] == id);
        let only = matches.next().unwrap_or_else(|| panic!("missing {id}"));
        assert!(matches.next().is_none(), "duplicate {id}");
        only
    }
    fn bounds(room: &Value, name: &str) -> (Vec3, Vec3) {
        let n = node(room, name);
        let v = |p: &Value| Vec3::from_array(serde_json::from_value(p.clone()).unwrap());
        let offset = n.get("translation").map_or(Vec3::ZERO, v);
        let mesh = &room["meshes"][n["mesh"].as_u64().unwrap() as usize];
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = -min;
        for primitive in mesh["primitives"].as_array().unwrap() {
            let index = primitive["attributes"]["POSITION"].as_u64().unwrap() as usize;
            let data = &room["accessors"][index];
            min = min.min(v(&data["min"]));
            max = max.max(v(&data["max"]));
        }
        (min + offset, max + offset)
    }
    #[test]
    fn garden_mesh_preserves_jump_centres_and_top_heights() {
        let garden = model("assets/garten/Apfelgarten.glb");
        for (i, pad) in crate::garden::CAPS.into_iter().enumerate() {
            let name = format!("Pilz{i}");
            let mesh = garden["meshes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|m| m["name"] == name)
                .unwrap();
            let attr = &mesh["primitives"][0]["attributes"];
            assert!(attr["COLOR_0"].is_number());
            let data = &garden["accessors"][attr["POSITION"].as_u64().unwrap() as usize];
            let get =
                |key: &str| Vec3::from_array(serde_json::from_value(data[key].clone()).unwrap());
            let (lo, hi) = (get("min"), get("max"));
            let center = (lo + hi) * 0.5 + crate::garden::ORIGIN;
            assert!(pad.xz().distance(center.xz()) < 0.035);
            assert!((pad.y - hi.y).abs() < 0.025);
        }
    }

    #[test]
    fn exported_room_fits_the_playable_routes() {
        let room = room();
        let (min, max) = bounds(&room, "Matratze");
        // The top row of stitches sits 3.5 mm above the collision plane.
        assert!((min.y + 0.12 - BED).abs() < 0.001);
        assert!((max.y - BED - 0.0035).abs() < 0.001);
        assert!((max.z - EDGE).abs() < 0.05);
        assert!(((min.x + max.x) * 0.5 - DEN).abs() < 0.001);
        let (min, max) = bounds(&room, "Leiter");
        assert!(((min.x + max.x) * 0.5 - LADDER).abs() < 0.001);
        let (min, max) = bounds(&room, "Rutsche");
        assert!(((min.x + max.x) * 0.5 - SLIDE).abs() < 0.001);
        assert!((min.z - EDGE).abs() < 0.1 && (max.z - EDGE - 3.44).abs() < 0.1);
        let (min, max) = bounds(&room, "Schloss");
        assert!(((min + max) * 0.5).xz().distance(TENT.xz()) < 0.001);
        for id in [
            "Vorhaenge",
            "Kissen.Wolke",
            "Kissen.Muster",
            "Eingang.3",
            "Eingang.17",
            "Zeltdach",
            "Auge.L",
            "Auge.R",
            "Schwanz",
            "Holzkatze",
            "Klotz.1",
            "Klotz.2",
            "Klotz.3",
            "Klotz.4",
            "Nachtlicht",
        ] {
            node(&room, id);
        }
    }

    #[test]
    fn cloth_and_wood_keep_their_tint_and_use_packed_textures() {
        let room = room();
        let images = room["images"].as_array().unwrap();
        assert_eq!(images.len(), 2);
        for img in images {
            assert!(img["bufferView"].is_number() && img.get("uri").is_none());
        }
        for kind in ["cloth ", "wood "] {
            let mut count = 0;
            for m in room["materials"].as_array().unwrap() {
                if m["name"].as_str().unwrap().starts_with(kind) {
                    count += 1;
                    let pbr = &m["pbrMetallicRoughness"];
                    assert!(pbr["baseColorFactor"].is_array());
                    assert!(pbr["baseColorTexture"]["index"].is_number());
                }
            }
            assert!(count >= 3);
        }
    }
}
