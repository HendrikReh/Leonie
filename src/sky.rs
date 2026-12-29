//! Light, haze and sky of every place. The sky is painted by
//! assets/shaders/himmel.wesl on a sphere that travels with the camera.
use crate::{Menu, movement::Journey, view::Presenting};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver},
    post_process::bloom::{Bloom, BloomPrefilter},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, ShaderType},
        view::ColorGrading,
    },
    shader::ShaderRef,
};

pub struct Skies;
impl Plugin for Skies {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<Sky>::default())
            .add_systems(PostStartup, hang)
            .add_systems(Update, light.after(Presenting))
            .add_systems(PostUpdate, follow.before(TransformSystems::Propagate));
    }
}

/// See assets/shaders/himmel.wesl for the components.
#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default)]
struct Paint {
    scene: Vec4,
    lamp: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
struct Sky {
    #[uniform(0)]
    paint: Paint,
}
impl Material for Sky {
    fn fragment_shader() -> ShaderRef {
        "shaders/himmel.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct Dome;

/// A second light without shadows that traces hair, plush and leaves.
#[derive(Component)]
struct Rim;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Room,
    /// The flat, open to the garden through the glass front
    Home,
    Garden,
    Tunnel,
    Island,
    /// The clearing in the Whispering Woods
    Glade,
}
impl Place {
    pub fn of(game: &Journey) -> Self {
        if game.in_home() {
            Self::Home
        } else if !game.outside() {
            Self::Room
        } else if game.in_tunnel() {
            Self::Tunnel
        } else if game.passage.glade {
            Self::Glade
        } else if game.at_tree() {
            Self::Island
        } else {
            Self::Garden
        }
    }
}

#[derive(Clone, Copy)]
struct Mood {
    sun: (Vec3, [f32; 3], f32),
    rim: (Vec3, [f32; 3], f32),
    ambient: ([f32; 3], f32),
    /// Colour, start and end in metres
    haze: Option<([f32; 3], f32, f32)>,
    bloom: f32,
    /// Steps of the shadows and how far they reach
    shadow: (usize, f32),
}

impl Mood {
    /// Light of a neighbouring room, `f` of the way there
    fn towards(self, to: Self, f: f32) -> Self {
        let mix = |a: [f32; 3], b: [f32; 3]| Vec3::from(a).lerp(b.into(), f).to_array();
        let lamp = |a: (Vec3, [f32; 3], f32), b: (Vec3, [f32; 3], f32)| {
            (
                a.0.normalize().lerp(b.0.normalize(), f),
                mix(a.1, b.1),
                a.2.lerp(b.2, f),
            )
        };
        Self {
            sun: lamp(self.sun, to.sun),
            rim: lamp(self.rim, to.rim),
            ambient: (
                mix(self.ambient.0, to.ambient.0),
                self.ambient.1.lerp(to.ambient.1, f),
            ),
            bloom: self.bloom.lerp(to.bloom, f),
            ..to
        }
    }
}

/// Where the moon stands above the island
const MOON: Vec3 = Vec3::new(0.30, 0.045, -1.);
const SUN: Vec3 = Vec3::new(-0.62, 0.40, -1.);

fn mood(place: Place) -> Mood {
    match place {
        Place::Room => Mood {
            sun: (vec3(2.7, 9., 4.7), [1.0, 0.87, 0.72], 4900.),
            rim: (vec3(-3., 4., -5.), [0.84, 0.88, 1.0], 1100.),
            ambient: ([0.96, 0.93, 1.0], 540.),
            haze: None,
            bloom: 0.10,
            shadow: (2, 24.),
        },
        // Morning sun over the garden, and the soft light of the rooms
        Place::Home => Mood {
            sun: (vec3(-4.4, 7.6, -4.2), [1.0, 0.87, 0.68], 4500.),
            rim: (vec3(3.8, 3.6, 6.0), [1.0, 0.95, 0.94], 3100.),
            ambient: ([0.96, 0.95, 1.0], 740.),
            haze: Some(([0.66, 0.82, 0.98], 20., 125.)),
            bloom: 0.13,
            shadow: (2, 30.),
        },
        Place::Garden => Mood {
            sun: (vec3(-3.6, 6.4, 5.2), [1.0, 0.86, 0.66], 6100.),
            rim: (vec3(3.8, 4.2, -6.), [1.0, 0.78, 0.52], 3000.),
            ambient: ([0.80, 0.90, 1.0], 620.),
            haze: Some(([0.66, 0.82, 0.98], 20., 125.)),
            bloom: 0.14,
            shadow: (3, 46.),
        },
        Place::Tunnel => Mood {
            sun: (vec3(-2., 3., 5.), [0.90, 0.84, 1.0], 3000.),
            rim: (vec3(1., 2., -5.), [1.0, 0.62, 0.86], 5200.),
            ambient: ([0.66, 0.62, 1.0], 800.),
            haze: None,
            bloom: 0.16,
            shadow: (2, 30.),
        },
        Place::Island => Mood {
            sun: (vec3(-3.8, 6., 5.4), [1.0, 0.84, 0.90], 3300.),
            rim: (vec3(3.4, 3.4, -6.), [0.74, 0.72, 1.0], 4800.),
            ambient: ([0.70, 0.62, 1.0], 760.),
            haze: Some(([0.58, 0.34, 0.74], 18., 85.)),
            bloom: 0.16,
            shadow: (2, 30.),
        },
        // Sun through the leaves, and the green light of the wood behind
        Place::Glade => Mood {
            sun: (vec3(-3.4, 7.4, 3.6), [1.0, 0.90, 0.66], 5200.),
            rim: (vec3(3.2, 4.2, -6.), [0.66, 1.0, 0.82], 3600.),
            ambient: ([0.72, 0.95, 0.90], 700.),
            haze: Some(([0.20, 0.44, 0.36], 11., 34.)),
            bloom: 0.15,
            shadow: (2, 30.),
        },
    }
}

const RADIUS: f32 = 700.;
fn hang(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skies: ResMut<Assets<Sky>>,
    camera: Single<Entity, With<Camera3d>>,
) {
    let mut ball = Sphere::new(RADIUS).mesh().ico(3).expect("few faces");
    ball.invert_winding().expect("a triangle list");
    commands.spawn((
        Dome,
        Mesh3d(meshes.add(ball)),
        MeshMaterial3d(skies.add(Sky::default())),
        Visibility::Hidden,
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
    ));
    commands.spawn((Rim, DirectionalLight::default(), Transform::default()));
    let mut grading = ColorGrading::default();
    grading.global.post_saturation = 1.20;
    grading.midtones.contrast = 1.08;
    commands.entity(*camera).insert(grading);
    commands.entity(*camera).insert(Bloom {
        intensity: 0.1,
        prefilter: BloomPrefilter {
            threshold: 0.9,
            threshold_softness: 0.4,
        },
        ..Bloom::OLD_SCHOOL
    });
}

fn light(
    mut commands: Commands,
    game: Res<Journey>,
    mut place: Local<Option<Place>>,
    // Mood at the last change of rooms, when that was, and the one shown now
    mut fade: Local<Option<(Mood, u64, Mood)>>,
    mut suns: Query<(Entity, &mut DirectionalLight, &mut Transform, Has<Rim>)>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut camera: Single<(Entity, &mut Bloom), With<Camera3d>>,
) {
    let now = Place::of(&game);
    let changed = *place != Some(now);
    let to = mood(now);
    if changed {
        let near = |p| matches!(p, Place::Room | Place::Home | Place::Garden);
        *fade = match *fade {
            Some((.., shown)) if near(now) && place.is_some_and(near) => {
                Some((shown, game.tick, shown))
            }
            _ => Some((to, 0, to)),
        };
        *place = Some(now);
    }
    let Some((from, start, shown)) = &mut *fade else {
        return;
    };
    let f = game.tick.abs_diff(*start) as f32 / 70.;
    if !changed && f > 1.1 {
        return;
    }
    let m = from.towards(to, f.min(1.) * f.min(1.) * (3. - 2. * f.min(1.)));
    *shown = m;
    for (entity, mut lamp, mut t, rim) in &mut suns {
        if !rim && changed {
            // Most of the picture lies between six and twenty metres.
            let (num_cascades, maximum_distance) = m.shadow;
            commands.entity(entity).insert(
                CascadeShadowConfigBuilder {
                    num_cascades,
                    first_cascade_far_bound: 9.,
                    maximum_distance,
                    ..default()
                }
                .build(),
            );
        }
        let (from, [r, g, b], power) = if rim { m.rim } else { m.sun };
        lamp.color = Color::srgb(r, g, b);
        lamp.illuminance = power;
        *t = Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y);
    }
    let ([r, g, b], power) = m.ambient;
    ambient.color = Color::srgb(r, g, b);
    ambient.brightness = power;
    let (entity, bloom) = &mut *camera;
    bloom.intensity = m.bloom;
    if !changed {
        return;
    }
    let mut camera = commands.entity(*entity);
    match m.haze {
        Some(([r, g, b], start, end)) => camera.insert(DistanceFog {
            color: Color::linear_rgb(r, g, b),
            falloff: FogFalloff::Linear { start, end },
            ..default()
        }),
        None => camera.remove::<DistanceFog>(),
    };
}

fn follow(
    game: Res<Journey>,
    menu: Res<Menu>,
    fixed: Res<Time<Fixed>>,
    camera: Single<&Transform, (With<Camera3d>, Without<Dome>)>,
    mut dome: Single<(&mut Transform, &mut Visibility, &MeshMaterial3d<Sky>), With<Dome>>,
    mut skies: ResMut<Assets<Sky>>,
) {
    let (place, visible, paint) = &mut *dome;
    let (scene, lamp) = match Place::of(&game) {
        Place::Room => {
            visible.set_if_neq(Visibility::Hidden);
            return;
        }
        Place::Garden | Place::Home => (0., SUN),
        Place::Tunnel => (1., SUN),
        Place::Island if menu.at_title() => (2., crate::title::MOON),
        Place::Island => (2., MOON),
        Place::Glade => (3., SUN),
    };
    visible.set_if_neq(Visibility::Inherited);
    place.translation = camera.translation;
    // Around the Heart Tree the camera looks in every direction. There the sky
    // begins right behind the last clouds and covers the bedroom and the garden.
    place.scale = Vec3::splat(if scene >= 2. { 68. / RADIUS } else { 1. });
    let now = (game.tick as f32 + fixed.overstep_fraction()) * 0.01;
    let flight = game.travel_time().map_or(0., |t| {
        use crate::portal::{DESCEND, FLY};
        (t.saturating_sub(FLY) as f32 / (DESCEND - FLY) as f32).min(1.)
    });
    let bloom = match (game.passage.bloomed, game.passage.first_bloom) {
        (false, _) => 0.,
        (true, None) => 1.,
        (true, Some(start)) => ((game.tick - start) as f32 / 160.).min(1.),
    };
    if let Some(mut sky) = skies.get_mut(&paint.0) {
        sky.paint = Paint {
            scene: Vec4::new(scene, now, flight, bloom),
            // The start screen shows the island in front of a huge moon.
            lamp: lamp.extend(if menu.at_title() { 1.15 } else { 0. }),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_its_own_light() {
        let mut j = Journey::default();
        assert_eq!(Place::of(&j), Place::Room);
        j.feet = vec3(-11., 0.01, 1.);
        assert_eq!(Place::of(&j), Place::Home);
        j = Journey::checkpoint(true);
        assert_eq!(Place::of(&j), Place::Garden);
        j.passage.start = Some(j.tick);
        assert_eq!(Place::of(&j), Place::Garden);
        j.tick += crate::portal::FLY;
        assert_eq!(Place::of(&j), Place::Tunnel);
        j.tick = j.passage.start.unwrap() + crate::portal::DESCEND;
        assert_eq!(Place::of(&j), Place::Island);
        j = Journey::checkpoint(true);
        j.stage_glade(crate::glade::CENTER);
        assert_eq!(Place::of(&j), Place::Glade);
    }
}
