use crate::play::{CAT, Toy};
pub mod enchanted;
pub mod lumies;
pub mod outdoors;
pub mod passage;
mod toys;

use crate::{movement::*, view::Part};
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
const BLUE: u32 = 0x33518f;
const MINT: u32 = 0x69d1b3;

pub fn colour(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

struct Kit<'w, 's, 'a> {
    commands: Commands<'w, 's>,
    paints: &'a mut Assets<StandardMaterial>,
    palette: HashMap<u32, Handle<StandardMaterial>>,
    unlit: HashMap<u32, Handle<StandardMaterial>>,
    cube: Handle<Mesh>,
    petal: Handle<Mesh>,
    petal_colors: HashMap<u32, Handle<StandardMaterial>>,
    ball: Handle<Mesh>,
    cone: Handle<Mesh>,
    disc: Handle<Mesh>,
    parent: Option<Entity>,
}
impl Kit<'_, '_, '_> {
    fn form(&mut self, mesh: Handle<Mesh>, at: Vec3, size: Vec3, c: u32, rot: Quat) -> Entity {
        let paint = self
            .palette
            .entry(c)
            .or_insert_with(|| {
                self.paints.add(StandardMaterial {
                    base_color: colour(c),
                    perceptual_roughness: 0.83,
                    ..default()
                })
            })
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
    fn heart(&mut self, p: Vec3, s: f32, c: u32) {
        for side in [-1., 1.] {
            self.roll(
                p + Vec3::X * (side * 0.16 * s),
                Vec3::new(0.52, 0.88, 0.15) * s,
                c,
                -side * 0.63,
            );
        }
    }
    fn butterfly(&mut self, p: Vec3, s: f32) {
        for side in [-1., 1.] {
            for (height, reach, width, col) in
                [(0.23, 0.42, 0.92, PINK), (-0.15, 0.32, 0.63, 0x8970e5)]
            {
                let w = p + Vec3::new(side * reach, height, 0.) * s;
                let angle = side * height * 2.7;
                self.roll(w, Vec3::new(width, 0.49, 0.13) * s, col, angle);
                self.roll(
                    w + Vec3::Z * 0.05 * s,
                    Vec3::new(width * 0.72, 0.28, 0.12) * s,
                    if height > 0. { GOLD } else { MINT },
                    angle,
                );
            }
        }
        self.oval(p + Vec3::Z * 0.12 * s, Vec3::new(0.15, 0.77, 0.15) * s, INK);
    }
}

pub fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<StandardMaterial>>,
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
        palette: default(),
        unlit: default(),
        cube: meshes.add(Cuboid::default()),
        petal: meshes.add(outdoors::petal()),
        petal_colors: default(),
        ball: meshes.add(Sphere::new(0.5).mesh().uv(20, 14)),
        disc: meshes.add(Cylinder::new(0.5, 1.)),
        cone: meshes.add(Cone::new(0.5, 1.)),
        parent: None,
    };
    // The automatic camera looks in from outside. Single-sided panels
    // complete the reverse angle without hiding the room or casting shadows.
    let panel = meshes.add(Rectangle::new(1., 1.));
    for (y, z, height, paint) in [
        (4.55, 4.55, 9.12, 0xfff6e8),
        (0.78, 4.54, 1.56, 0xffc7d7),
        (1.55, 4.53, 0.11, WHITE),
        (0.12, 4.52, 0.24, WHITE),
        (5.85, 4.53, 0.12, WHITE),
    ] {
        let wall = k.form(
            panel.clone(),
            vec3(0., y, z),
            vec3(15.2, height, 1.),
            paint,
            Quat::from_rotation_y(PI),
        );
        k.commands.entity(wall).insert(bevy::light::NotShadowCaster);
    }
    // The soft garden props share the fleece grain of Leonie's clothes.
    let fleece = server.load("zimmer/Fleece.png");
    for color in [0x318d67, 0xe74476, 0x378fe0, 0xff9637, 0x995036, 0xba693f] {
        let surface = k.paints.add(StandardMaterial {
            base_color: colour(color),
            base_color_texture: Some(fleece.clone()),
            perceptual_roughness: 0.94,
            ..default()
        });
        k.palette.insert(color, surface);
    }
    k.commands.spawn((
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("garten/Apfelgarten.glb"))),
        Transform::from_xyz(crate::garden::X, 0., 0.),
        passage::PartFx::GardenScenery,
    ));
    outdoors::build(&mut k);
    passage::build(&mut k, &mut meshes);
    k.parent = None;
    k.commands.spawn(WorldAssetRoot(
        server.load(GltfAssetLabel::Scene(0).from_asset("zimmer/Kinderzimmer.glb")),
    ));
    bedroom(&mut k);
    characters(&mut k);
    for (i, p) in SPARKS.iter().enumerate() {
        let e = k.group("stardust", *p);
        k.mark(e, Part::Spark(i));
        for n in 0..5 {
            let a = TAU * n as f32 / 5.;
            k.form(
                k.cone.clone(),
                Vec3::new(-a.sin(), a.cos(), 0.) * 0.15,
                Vec3::new(0.208, 0.29, 0.14),
                GOLD,
                Quat::from_rotation_z(a),
            );
        }
        k.round(Vec3::ZERO, 0.254, GOLD);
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
    k.butterfly(Vec3::ZERO, 0.51);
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

pub(crate) fn garden_sky(
    mut commands: Commands,
    surfaces: Query<
        (
            Entity,
            &bevy::gltf::GltfMaterialName,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Added<bevy::gltf::GltfMaterialName>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, name, handle) in &surfaces {
        if name.0 == "Abendhimmel" {
            commands.entity(entity).insert(bevy::light::NotShadowCaster);
            if let Some(mut sky) = materials.get_mut(&handle.0) {
                sky.unlit = true;
                sky.base_color = Color::linear_rgb(1.58, 1.63, 1.72);
            }
        }
    }
}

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
            "Matratze" => Part::Mattress,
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
            _ => continue,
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
    for i in 0..11 {
        let x = (i as f32 - 5.) * 0.38;
        let l = k.round(
            Vec3::new(DEN + x, 1.04 + 0.09 * x * x, -4.17),
            0.11,
            if i % 2 == 0 { GOLD } else { PETAL },
        );
        let glow = k.paints.add(StandardMaterial {
            base_color: colour(WHITE),
            emissive: if i % 2 == 0 {
                LinearRgba::new(2., 0.88, 0.19, 1.)
            } else {
                LinearRgba::new(1.72, 0.21, 0.48, 1.)
            },
            ..default()
        });
        k.commands.entity(l).insert(MeshMaterial3d(glow));
        k.mark(l, Part::Fairy(i));
    }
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
    k.group("Schlosskissen", TENT);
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
    k.oval(Vec3::ZERO, vec3(1.34, 0.34, 0.82), 0x79b88c);
    let glow = [
        LinearRgba::new(4., 1.95, 0.28, 1.),
        LinearRgba::new(3.2, 0.49, 1.08, 1.),
    ]
    .map(|emissive| {
        k.paints.add(StandardMaterial {
            base_color: colour(WHITE),
            emissive,
            ..default()
        })
    });
    k.parent = None;
    for i in 0..48 {
        let light = k
            .commands
            .spawn((
                Mesh3d(k.ball.clone()),
                MeshMaterial3d(glow[usize::from(i % 3 != 0)].clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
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
            let center = (lo + hi) * 0.5 + Vec3::X * crate::garden::X;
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
