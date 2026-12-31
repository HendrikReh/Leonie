//! What a round looks like: Ina on her own feet, the camera, the big numbers, the
//! glowing hiding places and the scarf that waves from behind them.
use super::{
    Phase, Sport,
    path::{Area, Map},
    spots,
};
use crate::{
    Journey, Menu,
    controls::Page,
    heart::ease,
    movement::{DEN, EDGE, Goal},
    view::Presenting,
};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::PI;

pub struct Rounds;
impl Plugin for Rounds {
    fn build(&self, app: &mut App) {
        // Ready long before the first round, which then starts without a hitch
        std::thread::spawn(|| [Area::Everywhere, Area::Garden].map(Map::of));
        app.add_systems(PostStartup, spawn)
            .add_systems(Update, (wave, count, shine, lead).after(Presenting));
    }
}

impl Journey {
    /// Ina while she plays, with her scarf at the origin
    pub fn ina_plays_round(&self, ahead: f32) -> Transform {
        let ina = &self.games.ina;
        let now = (self.tick as f32 + ahead) * 0.01;
        let run = (ina.speed() * 0.5).min(1.);
        let stride = self.heart.step.sin() * run;
        let tired = self.ina_tired();
        let duck = self.ina_ducked();
        // She pants when she cannot go on.
        let pant = tired * (0.5 + 0.5 * (now * 9.).sin());
        let up = 0.012 * (now * 3.).sin() + 0.075 * stride.abs() + self.ina_hop(ahead)
            - 0.15 * duck
            - 0.03 * pant;
        let lean = 0.10 * run + tired * (0.16 + 0.05 * pant) + 0.10 * duck;
        Transform::from_translation(ina.was.lerp(self.heart.companion, ahead) + Vec3::Y * up)
            .with_rotation(
                Quat::from_rotation_y(ina.yaw)
                    * Quat::from_rotation_x(lean)
                    * Quat::from_rotation_z(stride * 0.16),
            )
    }

    /// A view of its own while somebody counts or hides in the den
    pub fn round_view(&self, pos: Vec3) -> Option<(Vec3, Vec3)> {
        let round = self.games.round.as_ref()?;
        match (round.sport, round.phase) {
            // Close to her face, so that nobody sees where Ina runs.
            (Sport::Hide, Phase::Count) if round.leads => {
                Some((pos + Vec3::Y * 0.90, vec3(0., 0.42, 2.5)))
            }
            (Sport::Hide, Phase::Hunt) if !round.leads && self.crawling() => {
                Some((vec3(DEN + 0.1, 0.62, EDGE - 0.7), vec3(-0.5, 1.25, 5.0)))
            }
            // Below the slide only a low look from the side finds her.
            (Sport::Hide, _) if !round.leads && round.sits_in(spots::BELOW_SLIDE) => {
                Some((pos + Vec3::Y * 0.55, vec3(3.4, 0.85, 2.1)))
            }
            _ => None,
        }
    }

    /// The camera looks at both as long as they are not too far apart.
    pub fn watched(&self, pos: Vec3) -> Vec3 {
        let Some(round) = &self.games.round else {
            return pos;
        };
        let to = (self.heart.companion - pos).with_y(0.);
        let (share, most) = match (round.sport, round.phase) {
            // While she looks into other rooms the picture stays with Leonie.
            (Sport::Hide, Phase::Hunt) if !round.leads => {
                (0.5 * (1. - ease(to.length(), 6., 11.)), 3.2)
            }
            (Sport::Tag, _) => (0.3, 1.9),
            (_, Phase::Tell | Phase::End) => (0.5, 1.),
            _ => return pos,
        };
        pos + (to * share).clamp_length_max(most)
    }
}

/// Ina's scarf, a strip of cloth that waves from behind her cover
#[derive(Component)]
struct Scarf;
#[derive(Component)]
struct Number;
/// The star above a hiding place, or the ring on the ground there
#[derive(Component)]
struct Beacon(usize, bool);
/// One of the hearts that show the way
#[derive(Component)]
struct Crumb(usize);
const CRUMBS: usize = 40;
const PARTS: usize = 12;
const LONG: f32 = 1.15;
const WIDE: f32 = 0.15;

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<StandardMaterial>>,
    face: Res<crate::ui::Typeface>,
) {
    let mut faces = vec![];
    for i in 0..PARTS as u32 {
        let k = i * 2;
        faces.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_indices(Indices::U32(faces));
    cloth(&mut mesh, 0.);
    commands.spawn((
        Scarf,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(paints.add(StandardMaterial {
            // The grey of the scarf around her neck
            base_color: Color::srgb(0.74, 0.72, 0.79),
            perceptual_roughness: 1.,
            double_sided: true,
            cull_mode: None,
            ..default()
        })),
        Visibility::Hidden,
    ));
    // They shine in the bright garden as well, so they are bodies and not only light.
    let mut glow = |color: Srgba, strength: f32| {
        paints.add(StandardMaterial {
            base_color: color.into(),
            emissive: LinearRgba::from(color) * strength,
            perceptual_roughness: 0.35,
            ..default()
        })
    };
    let gold = glow(Srgba::rgb(1., 0.76, 0.24), 0.75);
    let rose = glow(Srgba::rgb(1., 0.32, 0.56), 0.65);
    let star = meshes.add(crate::room::plump_star());
    let heart = meshes.add(crate::room::plump_heart());
    let ring = meshes.add(Torus {
        minor_radius: 0.045,
        major_radius: 0.5,
    });
    for i in 0..spots::ALL.len() {
        for (mesh, above) in [(&star, true), (&ring, false)] {
            commands.spawn((
                Beacon(i, above),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(gold.clone()),
                Visibility::Hidden,
                NotShadowCaster,
            ));
        }
    }
    for i in 0..CRUMBS {
        commands.spawn((
            Crumb(i),
            Mesh3d(heart.clone()),
            MeshMaterial3d(rose.clone()),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
    // Beside the middle, where the face of whoever counts stays free
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: vw(30),
            left: vw(60),
            top: vh(17),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Number,
                Text::default(),
                TextFont::from_font_size(FontSize::Vh(30.)).with_font(face.0.clone()),
                TextColor(Color::srgb(1., 0.96, 0.88)),
                TextShadow {
                    offset: Vec2::new(0., 7.),
                    color: Color::srgba(0.72, 0.10, 0.38, 0.85),
                },
                Visibility::Hidden,
            ));
        });
}

/// The strip rises from its foot and swings to and fro like a waving hand.
fn cloth(mesh: &mut Mesh, now: f32) {
    let mut points = vec![];
    let mut normals = vec![];
    let mut at = Vec3::ZERO;
    for i in 0..=PARTS {
        let u = i as f32 / PARTS as f32;
        let bend = 0.85 * (now * 5.2 - u * 2.3).sin() * u.sqrt();
        let along = Quat::from_rotation_z(bend) * Vec3::Y;
        if i > 0 {
            at += along * (LONG / PARTS as f32);
        }
        // A little twist, so the light runs over it.
        let across = Quat::from_axis_angle(along, 0.5 * (now * 3.1 + u * 4.).sin())
            * along.cross(Vec3::Z).normalize_or(Vec3::X);
        let half = WIDE * (0.8 + 0.35 * u);
        points.extend([
            (at - across * half).to_array(),
            (at + across * half).to_array(),
        ]);
        normals.extend([across.cross(along).normalize_or(Vec3::Z).to_array(); 2]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
}

fn wave(
    game: Res<Journey>,
    fixed: Res<Time<Fixed>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scarves: Query<(&Mesh3d, &mut Transform, &mut Visibility), With<Scarf>>,
) {
    let ahead = fixed.overstep_fraction();
    for (mesh, mut t, mut visible) in &mut scarves {
        let Some((foot, out)) = game.scarf(ahead) else {
            *visible = Visibility::Hidden;
            continue;
        };
        *visible = Visibility::Inherited;
        t.translation = foot - Vec3::Y * 0.3 * (1. - out);
        t.scale = Vec3::splat(0.3 + 0.7 * out);
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            cloth(&mut mesh, (game.tick as f32 + ahead) * 0.01);
        }
    }
}

fn shine(
    game: Res<Journey>,
    fixed: Res<Time<Fixed>>,
    mut beacons: Query<(&Beacon, &mut Transform, &mut Visibility)>,
) {
    let now = (game.tick as f32 + fixed.overstep_fraction()) * 0.01;
    let places: Vec<_> = game.glowing().collect();
    for (beacon, mut t, mut visible) in &mut beacons {
        let Some((spot, share)) = places.get(beacon.0).filter(|p| p.1 > 0.01) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        visible.set_if_neq(Visibility::Inherited);
        let beat = now * 3.4 + beacon.0 as f32 * 1.3;
        *t = if beacon.1 {
            let up = 1.78 + 0.16 * beat.sin().abs();
            Transform::from_translation(spot.at + Vec3::Y * up)
                .with_rotation(Quat::from_rotation_y(0.7 * (beat * 0.45).sin()))
                .with_scale(Vec3::splat(0.46 * share * (1. + 0.06 * beat.cos())))
        } else {
            Transform::from_translation(spot.at + Vec3::Y * 0.05)
                .with_scale(Vec3::splat(share * (1. + 0.05 * beat.sin())))
        };
    }
}

fn lead(
    game: Res<Journey>,
    fixed: Res<Time<Fixed>>,
    mut crumbs: Query<(&Crumb, &mut Transform, &mut Visibility)>,
) {
    let now = (game.tick as f32 + fixed.overstep_fraction()) * 0.01;
    let way = game.crumbs();
    for (crumb, mut t, mut visible) in &mut crumbs {
        let Some(at) = way.get(crumb.0) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        visible.set_if_neq(Visibility::Inherited);
        // A little hop runs from Leonie to Ina.
        let hop = (now * 4.2 - crumb.0 as f32 * 0.7).sin().max(0.);
        *t = Transform::from_translation(*at + Vec3::Y * (0.42 + 0.22 * hop))
            .with_rotation(Quat::from_rotation_x(-0.35))
            .with_scale(Vec3::splat(0.32 + 0.10 * hop));
    }
}

/// One to five, big enough to count along
fn count(
    game: Res<Journey>,
    menu: Res<Menu>,
    fixed: Res<Time<Fixed>>,
    mut numbers: Query<(&mut Text, &mut UiTransform, &mut Visibility), With<Number>>,
) {
    let ahead = fixed.overstep_fraction();
    for (mut text, mut t, mut visible) in &mut numbers {
        let shown = game
            .number()
            .filter(|_| menu.page == Page::Playing && game.goal != Goal::Hug);
        let Some((n, age)) = shown else {
            *visible = Visibility::Hidden;
            continue;
        };
        *visible = Visibility::Inherited;
        let word = (n + 1).to_string();
        if text.0 != word {
            text.0 = word;
        }
        // It jumps up, springs back a little and shrinks before the next one.
        let age = age as f32 + ahead;
        let grow = ease(age, 0., 14.) + 0.22 * ((age / 30.).min(1.) * PI).sin();
        t.scale = Vec2::splat(grow * (1. - 0.35 * ease(age, 78., 100.)));
        t.rotation = Rot2::radians(0.07 * (1. - 2. * (n % 2) as f32));
    }
}
