use super::*;

// Art review uses a scratch profile, never a new camera or light in normal play.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn inspect_room(
    profiles: Res<Profiles>,
    mut commands: Commands,
    mut game: ResMut<Journey>,
    mut frame: Local<usize>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    target: Option<Res<CaptureTarget>>,
    mut exit: MessageWriter<AppExit>,
    pending: Query<(), With<Screenshot>>,
    mut ui: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
    mut lights: Query<&mut DirectionalLight>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut window: Single<&mut PointLight, With<crate::room::BedroomLight>>,
    parts: Query<&crate::view::Part>,
    surfaces: Query<(
        &bevy::gltf::GltfMaterialName,
        &Mesh3d,
        &MeshMaterial3d<crate::fabric::Fabric>,
    )>,
    (meshes, materials, textures): (
        Res<Assets<Mesh>>,
        Res<Assets<crate::fabric::Fabric>>,
        Res<Assets<Image>>,
    ),
    time: Res<Time<Real>>,
) {
    use crate::view::Part;
    // Offscreen frames can pass faster than the figures load.
    let dressed = ["Haut", "Flor"]
        .iter()
        .all(|key| surfaces.iter().any(|(n, _, _)| n.0 == *key));
    if *frame < 40 || dressed {
        *frame += 1;
    }
    assert!(
        dressed || time.elapsed_secs() < 60.,
        "Leonie or Ina did not load"
    );
    for mut visibility in &mut ui {
        *visibility = Visibility::Hidden;
    }
    let views = [
        ("door", vec3(-0.74, 6.6, 12.85), vec3(0., 1.58, -0.52)),
        ("gallery", vec3(-2.01, 2.67, 1.52), vec3(-6.48, 2.35, -0.23)),
        ("loft", vec3(-3.2, 3.85, 2.52), vec3(-3.84, 2.58, -3.)),
        ("hoodie", vec3(-3.65, 2.92, -1.16), vec3(-3.85, 2.72, -2.8)),
        ("face", vec3(-3.62, 3.12, -1.86), vec3(-3.85, 3.02, -2.8)),
        ("tent", vec3(1.44, 3.33, 4.35), vec3(4.32, 2.26, -1.92)),
        ("teddy", vec3(2.87, 4.53, -1.29), vec3(3.21, 4.11, -3.74)),
        ("craft", vec3(1.19, 3.48, 1.69), vec3(7.08, 2.38, -0.18)),
        (
            "pillows",
            vec3(-3.85, 4.98, -1.48),
            vec3(-3.85, 1.86, -3.42),
        ),
        (
            "witch",
            crate::garden::at(-1.01, 1.04, 5.14),
            crate::garden::at(-0.24, 0.77, 3.),
        ),
        (
            "friends",
            crate::garden::at(0.48, 0.93, 5.34),
            crate::garden::at(0.06, 0.74, 3.),
        ),
        (
            "ina",
            crate::garden::at(0.86, 0.78, 4.35),
            crate::garden::at(0.52, 0.60, 3.04),
        ),
        (
            "witch-face",
            crate::garden::at(-0.50, 1.12, 4.15),
            crate::garden::at(-0.38, 1.05, 3.),
        ),
        (
            "apple-garden",
            crate::garden::at(0.00, 2.34, 11.95),
            crate::garden::at(0.00, 1.92, -0.42),
        ),
        ("night", vec3(-0.74, 6.6, 12.85), vec3(0., 1.58, -0.52)),
        (
            "night-hoodie",
            vec3(-3.65, 2.92, -1.16),
            vec3(-3.85, 2.72, -2.8),
        ),
        ("night-loft", vec3(-3.2, 3.85, 2.52), vec3(-3.84, 2.58, -3.)),
        (
            "night-teddy",
            vec3(2.87, 4.53, -1.29),
            vec3(3.21, 4.11, -3.74),
        ),
    ];
    let age = frame.saturating_sub(80);
    let Some(&(name, eye, focus)) = views.get(age / 22) else {
        assert!(age < views.len() * 22 + 600, "Room capture timed out");
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    if matches!(
        name,
        "witch" | "witch-face" | "friends" | "ina" | "apple-garden"
    ) && !game.outside()
    {
        *game = Journey::checkpoint(true);
        game.player.feet = crate::garden::at(-0.4, 0.01, 3.);
        game.player.previous = game.player.feet;
        game.heart.companion = crate::garden::at(0.52, 0.59, 3.04);
    } else if name.starts_with("night") && game.outside() {
        *game = Journey::default();
    }
    **camera = Transform::from_translation(eye).looking_at(focus, Vec3::Y);
    if name.starts_with("night") {
        for mut sun in &mut lights {
            sun.illuminance = 320.;
            sun.color = Color::srgb(0.65, 0.72, 1.);
        }
        ambient.brightness = 170.;
        ambient.color = Color::srgb(0.67, 0.74, 1.);
        window.intensity = 16000.;
    }
    if *frame > 80 && age % 22 == 13 {
        assert_eq!(
            parts.iter().filter(|p| matches!(p, Part::Pillow)).count(),
            2
        );
        assert_eq!(
            parts.iter().filter(|p| matches!(p, Part::WoodCat)).count(),
            1
        );
        assert_eq!(parts.iter().filter(|p| matches!(p, Part::Roof)).count(), 3);
        for key in ["Haut", "Haar", "Fleece", "Filz", "Flor", "Fischgrat"] {
            let (_, mesh, paint) = surfaces
                .iter()
                .find(|(n, _, _)| n.0 == key)
                .unwrap_or_else(|| panic!("no surface {key} in view {name}"));
            assert!(
                meshes
                    .get(&mesh.0)
                    .unwrap()
                    .contains_attribute(Mesh::ATTRIBUTE_UV_0),
                "missing UVs on {key}"
            );
            assert!(
                materials
                    .get(&paint.0)
                    .unwrap()
                    .base
                    .base_color_texture
                    .as_ref()
                    .is_some_and(|handle| textures.contains(handle.id())),
                "missing texture on {key}"
            );
        }
        let output = profiles.directory();
        capture(
            &mut commands,
            format!("{output}/{name}.png"),
            4,
            target.as_ref().map(|t| t.0.clone()),
        );
    }
}
