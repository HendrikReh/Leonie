//! Floating. Her limbs swim through the air, wings of light unfold behind the
//! cape and glitter follows hands and boots. Speed, steering and landing stay
//! in movement.rs and portal.rs; everything here only changes what is seen.
use crate::{
    actors::{Actor, Rig},
    garden,
    heart::ease,
    movement::Journey,
    view::Part,
};
use avian3d::prelude::{SpatialQuery, SpatialQueryFilter};
use bevy::{
    animation::AnimatedBy,
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::{
    collections::VecDeque,
    f32::consts::{PI, TAU},
};

pub struct Gliding;
impl Plugin for Gliding {
    fn build(&self, app: &mut App) {
        app.init_resource::<Flight>()
            .init_resource::<Glitter>()
            .add_plugins(MaterialPlugin::<Light>::default())
            .add_systems(PostStartup, spawn)
            .add_systems(
                Update,
                (flap, scatter).chain().after(crate::view::Presenting),
            );
    }
}

/// A value on a soft spring. It overshoots a little before it settles.
#[derive(Default, Clone, Copy)]
struct Spring {
    at: f32,
    speed: f32,
}
impl Spring {
    fn pull(&mut self, goal: f32, stiffness: f32, damping: f32, dt: f32) {
        self.speed += ((goal - self.at) * stiffness - self.speed * damping) * dt;
        self.at += self.speed * dt;
    }
}

/// Everything the pose, the wings and the glitter share. It advances with the
/// simulation clock, so the pause menu freezes it as well.
#[derive(Resource, Default)]
pub struct Flight {
    tick: u64,
    feet: Vec3,
    yaw: f32,
    floating: bool,
    /// Share of the floating pose, 0 on the ground
    pub on: f32,
    /// 0 while she hovers in place, 1 at full speed
    cruise: f32,
    /// Phase of the wing beat. All limbs follow it with a delay.
    beat: f32,
    wings: Spring,
    bank: Spring,
    dive: Spring,
    /// What is left of the turn at the start
    twirl: f32,
    velocity: Vec3,
}

pub fn floating(g: &Journey) -> bool {
    if let Some(t) = g.travel_time() {
        // From the moment the arch lifts her until she lands on the island
        return t >= 285;
    }
    g.wears_hat()
        && g.heart.glide
        && !g.player.grounded
        && !g.magic.slamming
        && g.player.vertical_speed() < 0.4
        && g.scene().is_none()
        && g.riding().is_none()
}

impl Flight {
    pub fn step(&mut self, g: &Journey) {
        let ticks = g.tick.wrapping_sub(self.tick);
        let moved = g.player.feet - self.feet;
        let turned = g.player.yaw - self.yaw;
        let far = moved.length() > 3.;
        // A new game, a loaded profile or a long gap starts from rest.
        if ticks > 60 {
            *self = Self {
                tick: g.tick,
                feet: g.player.feet,
                yaw: g.player.yaw,
                ..default()
            };
            return;
        }
        if ticks == 0 {
            return;
        }
        let dt = 0.01;
        let span = ticks as f32 * dt;
        let rate = turned.sin().atan2(turned.cos()) / span;
        self.velocity = if far { Vec3::ZERO } else { moved / span };
        (self.tick, self.feet, self.yaw) = (g.tick, g.player.feet, g.player.yaw);
        let now = floating(g);
        if now && !self.floating && self.on < 0.4 {
            self.twirl = 1.;
            self.beat = 0.;
        }
        self.floating = now;
        let tunnel = g.in_tunnel();
        let speed = (self.velocity.xz().length() / 5.).min(1.);
        let (goal, cruise, dive, bank) = if !now {
            (0., 0., 0., 0.)
        } else if tunnel {
            (1., 1., 0.86, self.velocity.x * 0.125)
        } else if g.travel_time().is_some() {
            (1., 0.7, 0.42, 0.)
        } else {
            (1., speed * 0.9, 0.08 + 0.60 * speed, -rate * 0.11)
        };
        for _ in 0..ticks {
            self.on += (goal - self.on) * (1. - (-dt * 9_f32).exp());
            self.cruise += (cruise - self.cruise) * (1. - (-dt * 5_f32).exp());
            self.beat += dt * (5.4 + 1.8 * self.cruise + 7. * self.twirl);
            self.twirl = (self.twirl - dt / 0.74).max(0.);
            self.wings.pull(goal, 170., 14., dt);
            self.bank.pull(bank.clamp(-0.55, 0.55), 55., 9.5, dt);
            self.dive.pull(dive, 60., 12., dt);
        }
        if !now && self.on < 0.002 {
            self.on = 0.;
        }
    }

    /// Offset and rotation of the whole body, turning around her waist.
    pub fn body(&self, facing: Quat) -> (Vec3, Quat) {
        let b = self.beat;
        let sway = Vec3::new(
            0.040 * (b * 0.5).sin(),
            0.055 * (b - 0.7).sin(),
            0.020 * (b * 0.5 + 1.).cos(),
        ) * self.on;
        let turn = facing
            * Quat::from_rotation_x(self.dive.at)
            * Quat::from_rotation_z(self.bank.at + 0.075 * (b * 0.5).sin() * self.on)
            * Quat::from_rotation_y(-TAU * ease(self.twirl, 0., 1.));
        let waist = Vec3::Y * 0.62;
        (facing * sway + waist - turn * waist, turn)
    }

    /// Rotation of one joint while she floats. The movement starts at the
    /// shoulders and runs out into hands, hem, braids and the tip of the hat.
    pub fn pose(&self, joint: &str, side: &str) -> Option<Quat> {
        let s = if side == "R" { 1. } else { -1. };
        let (b, c, bank) = (self.beat, self.cruise, self.bank.at);
        let slow = b * 0.5;
        // Hovering, one knee is drawn up like in a dance. At speed both legs trail.
        let tuck = if s > 0. { 1. - c } else { 0. };
        let (x, y, z) = match joint {
            "Spine" => (0.05 * (b - 0.4).sin(), 0.07 * slow.sin(), -0.16 * bank),
            "Head" => (
                -0.58 * self.dive.at - 0.05 + 0.05 * (slow - 0.6).sin(),
                -0.6 * bank + 0.10 * (slow * 0.7).sin(),
                0.08 * (slow + 0.9).sin() - 0.2 * bank,
            ),
            "Jaw" => (0.050 + 0.030 * slow.sin(), 0., 0.),
            "Arm" => (
                0.10 + 0.24 * c,
                0.,
                s * (1.30 + 0.27 * b.sin()) + 0.35 * bank,
            ),
            "Fore" => (-0.12, 0., s * (0.05 + 0.24 * (b - 0.8).sin())),
            "Hand" => (-0.12, 0., s * (0.34 * (b - 1.5).sin() - 0.04)),
            "Thigh" => (
                0.24 - 0.92 * tuck + 0.11 * (slow + s * 0.8).sin() + 0.20 * c * s * (b * 1.0).sin(),
                0.,
                s * 0.075,
            ),
            "Shin" => (
                0.36 + 0.86 * tuck
                    + 0.15 * (slow + s * 0.8 - 0.9).sin()
                    + 0.17 * c * (1. - s * (b - 0.9).sin()),
                0.,
                0.,
            ),
            "Cape" => (
                // Leaning forward already lifts the cloth.
                0.62 - 0.70 * self.dive.at + 0.12 * (b - 0.7).sin(),
                0.,
                0.28 * bank + 0.06 * slow.sin(),
            ),
            "CapeMid" => (
                0.16 - 0.10 * c + 0.25 * (b - 1.7).sin(),
                0.10 * (slow - 0.6).sin(),
                0.10 * (slow - 1.).sin(),
            ),
            "CapeHem" => (
                0.10 - 0.06 * c + 0.36 * (b - 2.7).sin(),
                0.18 * (slow - 1.5).sin(),
                0.12 * (slow - 2.).sin(),
            ),
            "HatTip" => (
                -0.10 - 0.24 * c + 0.17 * (b - 1.3).sin(),
                0.,
                0.34 * (slow - 1.4).sin(),
            ),
            "Braid" => (
                0.08 + 0.10 * (b - 1.1).sin(),
                0.,
                s * (0.50 + 0.17 * (slow + s * 0.4 - 0.8).sin()) - 0.25 * bank,
            ),
            "BraidTip" => (
                0.10 + 0.22 * (b - 1.9).sin(),
                0.,
                s * (0.24 + 0.30 * (slow + s * 0.4 - 1.7).sin()),
            ),
            _ => return None,
        };
        // The order of the joints in Blender
        Some(Quat::from_euler(EulerRot::ZYX, z, y, x))
    }
}

// --- wings ---------------------------------------------------------------------

pub type Light = ExtendedMaterial<StandardMaterial, Shimmer>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Shimmer {
    /// 1 for the wings, 0 for glitter
    #[uniform(100)]
    wing: f32,
    /// Short gleam while the wings unfold
    #[uniform(100)]
    gleam: f32,
}
impl MaterialExtension for Shimmer {
    fn fragment_shader() -> ShaderRef {
        "shaders/schweben.wesl".into()
    }
}

#[derive(Component)]
struct Wing {
    side: f32,
    lower: bool,
}
#[derive(Component)]
struct Sparkles;
#[derive(Component)]
struct Glow;

fn mesh(points: Vec<[f32; 3]>, uv: Vec<[f32; 2]>, color: Vec<[f32; 4]>, faces: Vec<u32>) -> Mesh {
    let normals = vec![[0., 0., 1.]; points.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color)
    .with_inserted_indices(Indices::U32(faces))
}

/// Outline of a butterfly wing as distance from the shoulder per angle.
fn wing(lower: bool) -> Mesh {
    let knots: &[(f32, f32)] = if lower {
        &[
            (6., 0.20),
            (-10., 0.37),
            (-26., 0.46),
            (-42., 0.49),
            (-55., 0.45),
            (-64., 0.50),
            (-72., 0.34),
            (-84., 0.13),
        ]
    } else {
        &[
            (84., 0.20),
            (72., 0.50),
            (59., 0.72),
            (47., 0.79),
            (34., 0.72),
            (18., 0.56),
            (4., 0.45),
            (-10., 0.24),
        ]
    };
    let (rings, ribs) = (14, 48);
    let mut points = vec![];
    let mut uv = vec![];
    for i in 0..=ribs {
        let v = i as f32 / ribs as f32;
        let at = v * (knots.len() - 1) as f32;
        let k = (at as usize).min(knots.len() - 2);
        let f = ease(at - k as f32, 0., 1.);
        let angle = (knots[k].0 + (knots[k + 1].0 - knots[k].0) * (at - k as f32)).to_radians();
        // Shallow scallops between the veins
        let edge = 1. - 0.035 * (v * 7. * PI).sin().abs();
        let reach = (knots[k].1 + (knots[k + 1].1 - knots[k].1) * f) * edge;
        for j in 0..=rings {
            let u = j as f32 / rings as f32;
            let r = reach * u;
            points.push([
                angle.cos() * r,
                angle.sin() * r,
                -0.16 * r * r + 0.035 * (v * PI).sin() * u,
            ]);
            uv.push([u, v]);
        }
    }
    let mut faces = vec![];
    let row = rings + 1;
    for i in 0..ribs as u32 {
        for j in 0..rings as u32 {
            let a = i * row as u32 + j;
            let b = a + row as u32;
            faces.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    let color = vec![[1.; 4]; points.len()];
    mesh(points, uv, color, faces)
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lights: ResMut<Assets<Light>>,
    parts: Query<(Entity, &Part)>,
) {
    let mut light = |wing| {
        lights.add(Light {
            base: StandardMaterial {
                unlit: true,
                cull_mode: None,
                alpha_mode: AlphaMode::Premultiplied,
                ..default()
            },
            extension: Shimmer { wing, gleam: 0. },
        })
    };
    let (wings, dust) = (light(1.), light(0.));
    let shapes = [false, true].map(|lower| meshes.add(wing(lower)));
    for (entity, part) in &parts {
        if !matches!(part, Part::Player) {
            continue;
        }
        for (lower, shape) in [false, true].into_iter().zip(&shapes) {
            for side in [-1., 1.] {
                commands.spawn((
                    Wing { side, lower },
                    ChildOf(entity),
                    Mesh3d(shape.clone()),
                    MeshMaterial3d(wings.clone()),
                    Visibility::Hidden,
                    NotShadowCaster,
                    NoFrustumCulling,
                ));
            }
        }
    }
    commands.spawn((
        Sparkles,
        Mesh3d(meshes.add(Sheet::default().mesh())),
        MeshMaterial3d(dust),
        Visibility::Hidden,
        NotShadowCaster,
        NoFrustumCulling,
    ));
    commands.spawn((
        Glow,
        PointLight {
            color: Color::srgb(1., 0.74, 0.80),
            intensity: 0.,
            radius: 0.3,
            range: 3.6,
            ..default()
        },
    ));
}

fn flap(
    flight: Res<Flight>,
    glitter: Res<Glitter>,
    mut wings: Query<(
        &Wing,
        &mut Transform,
        &mut Visibility,
        &MeshMaterial3d<Light>,
    )>,
    mut lights: ResMut<Assets<Light>>,
    glow: Single<(&mut Transform, &mut PointLight, &Glow), Without<Wing>>,
) {
    let open = flight.wings.at.max(0.);
    for (wing, mut t, mut visible, paint) in &mut wings {
        visible.set_if_neq(if open > 0.01 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if open <= 0.01 {
            continue;
        }
        let (lag, reach, raise) = if wing.lower {
            (0.85, 0.30, -0.08)
        } else {
            (0.25, 0.42, 0.05)
        };
        // Folded flat behind her back, they open and then beat with the arms.
        let beat = 0.34 - 0.10 * flight.cruise - reach * (flight.beat - lag).sin();
        let fold = 1.45 + (beat - 1.45) * open.min(1.);
        t.translation = Vec3::new(
            wing.side * 0.035,
            if wing.lower { 0.700 } else { 0.735 },
            -0.150,
        );
        t.rotation = Quat::from_rotation_y(wing.side * fold)
            * Quat::from_rotation_z(wing.side * (raise + 0.08 * (flight.beat - lag - 0.6).sin()));
        t.scale = Vec3::new(wing.side, 1., 1.) * open.powf(0.8);
        if let Some(mut paint) = lights.get_mut(&paint.0) {
            paint.extension.gleam = flight.twirl;
        }
    }
    let (mut place, mut lamp, _) = glow.into_inner();
    // Below her boots, so that it lights the hem and the ground evenly,
    // while keeping a distance that does not burn a spot into the grass.
    let height = glitter.height;
    place.translation = flight.feet + Vec3::Y * (0.45 - height).max(-0.12);
    lamp.intensity = 30000.
        * flight.on
        * ease(height, 0.05, 0.75)
        * (1. + 0.18 * flight.beat.sin() + flight.twirl);
}

// --- glitter -------------------------------------------------------------------

/// Shapes in the shader, told apart by whole steps of the first coordinate
#[derive(Clone, Copy)]
pub enum Shape {
    Star = 0,
    Dot = 1,
    Heart = 2,
    Ribbon = 3,
    Aura = 4,
    Ring = 5,
    Petal = 6,
    /// The swirl between the roots. Its colour holds time, pull and share.
    Gate = 7,
    /// A bubble. Red holds the phase of its colours.
    Soap = 8,
    /// Sunlight on the floor
    Pane = 9,
    /// Sunlight in the dust, strong at the top
    Beam = 10,
}

pub const GOLD: Vec3 = Vec3::new(1.70, 1.12, 0.42);
pub const ROSE: Vec3 = Vec3::new(1.75, 0.60, 0.92);
pub const LILAC: Vec3 = Vec3::new(1.02, 0.74, 1.90);
pub const MINT: Vec3 = Vec3::new(0.50, 1.45, 1.35);
pub const PEARL: Vec3 = Vec3::new(1.80, 1.62, 1.40);
const HUES: [Vec3; 5] = [GOLD, ROSE, LILAC, PEARL, MINT];

struct Mote {
    age: f32,
    life: f32,
    place: Vec3,
    velocity: Vec3,
    size: f32,
    seed: u32,
}

const MOTES: usize = 240;
const TRAIL: f32 = 0.80;

#[derive(Resource, Default)]
struct Glitter {
    motes: VecDeque<Mote>,
    trails: [VecDeque<(Vec3, f32)>; 4],
    owed: f32,
    seed: u32,
    tick: u64,
    feet: Vec3,
    floating: bool,
    /// Distance to the ground below her
    height: f32,
}

/// Repeatable noise between 0 and 1
pub fn noise(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

impl Glitter {
    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_add(1);
        noise(self.seed)
    }
    fn around(&mut self) -> Vec3 {
        Vec3::new(self.random(), self.random(), self.random()) * 2. - 1.
    }
    fn add(&mut self, place: Vec3, velocity: Vec3, size: f32) {
        if self.motes.len() >= MOTES {
            self.motes.pop_front();
        }
        let life = 0.75 + 0.85 * self.random();
        let size = size * (0.55 + 0.9 * self.random());
        self.motes.push_back(Mote {
            age: 0.,
            life,
            place,
            velocity,
            size,
            seed: self.seed,
        });
    }
    fn clear(&mut self) {
        self.motes.clear();
        self.trails.iter_mut().for_each(VecDeque::clear);
    }
    fn age(&mut self, dt: f32, stream: Vec3) {
        for m in &mut self.motes {
            m.age += dt;
            m.place += (m.velocity + stream) * dt;
            m.velocity *= (-1.6 * dt).exp();
            m.velocity.y -= 0.22 * dt;
        }
        self.motes.retain(|m| m.age < m.life);
        for trail in &mut self.trails {
            for (p, age) in trail.iter_mut() {
                *age += dt;
                *p += stream * dt;
            }
            trail.retain(|(_, age)| *age < TRAIL);
        }
    }
}

#[derive(Default)]
pub struct Sheet {
    points: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    color: Vec<[f32; 4]>,
    faces: Vec<u32>,
}
impl Sheet {
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }
    pub fn mesh(self) -> Mesh {
        if self.is_empty() {
            // The renderer expects at least one triangle.
            return mesh(
                vec![[0.; 3]; 3],
                vec![[0.; 2]; 3],
                vec![[0.; 4]; 3],
                vec![0, 1, 2],
            );
        }
        mesh(self.points, self.uv, self.color, self.faces)
    }
    pub fn quad(&mut self, shape: Shape, center: Vec3, x: Vec3, y: Vec3, color: Vec4) {
        let first = self.points.len() as u32;
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            self.points.push((center + x * a + y * b).to_array());
            self.uv.push([a + 4. * shape as u32 as f32, b]);
            self.color.push(color.to_array());
        }
        self.faces
            .extend([0, 1, 2, 0, 2, 3].map(|i: u32| first + i));
    }
    /// A band of light through the points, always turned towards the camera
    fn ribbon(
        &mut self,
        trail: &VecDeque<(Vec3, f32)>,
        origin: Vec3,
        eye: Vec3,
        width: f32,
        hues: [Vec3; 3],
    ) {
        if trail.len() < 3 {
            return;
        }
        let first = self.points.len() as u32;
        let last = trail.len() - 1;
        // One point per frame would show every kink of a quick turn.
        let mut line: Vec<Vec3> = trail.iter().map(|(p, _)| *p).collect();
        for _ in 0..3 {
            let old = line.clone();
            for i in 1..last {
                line[i] = (old[i - 1] + 2. * old[i] + old[i + 1]) / 4.;
            }
        }
        for (i, (p, (_, age))) in line.iter().zip(trail).enumerate() {
            let along = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
            let side = along.cross(eye - *p).normalize_or_zero();
            let u = age / TRAIL;
            let w = width * (1. - u).sqrt() * (0.70 + 0.30 * (age * 17.).sin());
            let hue = if u < 0.5 {
                hues[0].lerp(hues[1], u * 2.)
            } else {
                hues[1].lerp(hues[2], u * 2. - 1.)
            };
            for b in [-1., 1.] {
                self.points.push((*p + side * (w * b) - origin).to_array());
                self.uv
                    .push([4. * Shape::Ribbon as u32 as f32 + (u * 2. - 1.) * 0.98, b]);
                self.color.push(hue.extend((1. - u).powf(1.4)).to_array());
            }
        }
        for i in 0..last as u32 {
            let a = first + i * 2;
            self.faces.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn scatter(
    game: Res<Journey>,
    flight: Res<Flight>,
    frame: Res<crate::clock::Frame>,
    query: SpatialQuery,
    mut glitter: ResMut<Glitter>,
    mut meshes: ResMut<Assets<Mesh>>,
    joints: Query<(&Name, &GlobalTransform, &AnimatedBy)>,
    rigs: Query<&Rig>,
    camera: Single<&Transform, (With<Camera3d>, Without<Sparkles>)>,
    mut sheet: Single<(&Mesh3d, &mut Transform, &mut Visibility), With<Sparkles>>,
) {
    let g = &mut *glitter;
    let ticks = game.tick.wrapping_sub(g.tick);
    g.tick = game.tick;
    let feet = game
        .player
        .previous
        .lerp(game.player.feet, frame.fraction());
    let moved = feet - g.feet;
    g.feet = feet;
    if ticks > 60 || moved.length() > 3. {
        g.clear();
    }
    let dt = if ticks > 60 { 0. } else { ticks as f32 * 0.01 };
    let tunnel = game.in_tunnel();
    // She stays in place in the tunnel while its stars rush past the camera.
    let stream = if tunnel { Vec3::Z * 5.2 } else { Vec3::ZERO };
    g.age(dt, stream);
    let waist = feet + Vec3::Y * 0.62;
    if flight.floating && dt > 0. {
        // The joints still hold the last frame, so carry them along.
        let mut ends = [None; 4];
        for (name, place, by) in &joints {
            let (slot, tip) = match name.as_str() {
                "Grip.L" => (0, Vec3::ZERO),
                "Grip.R" => (1, Vec3::ZERO),
                "Shin.L" => (2, Vec3::Y * -0.21),
                "Shin.R" => (3, Vec3::Y * -0.21),
                _ => continue,
            };
            // Ina has hands and legs with the same names.
            if rigs.get(by.0).is_ok_and(|rig| rig.0 == Actor::Leonie) {
                ends[slot] = Some(place.transform_point(tip) + moved);
            }
        }
        for (trail, end) in g.trails.iter_mut().zip(ends) {
            if let Some(p) = end {
                trail.push_front((p, 0.));
            }
        }
        g.owed += dt * (62. + 40. * flight.cruise);
        while g.owed >= 1. {
            g.owed -= 1.;
            let from = (g.random() * 6.) as usize;
            let place = match ends.get(from).copied().flatten() {
                Some(p) => p,
                None => waist + g.around() * Vec3::new(0.62, 0.48, 0.30),
            };
            let drift = g.around() * 0.30 - flight.velocity * 0.06;
            let place = place + g.around() * 0.035;
            g.add(place, drift, 0.066);
        }
    }
    if flight.floating != g.floating && dt > 0. {
        if flight.floating {
            // A spiral of stars accompanies the turn at the start.
            for i in 0..34 {
                let a = i as f32 * TAU / 11.;
                let out = Vec3::new(a.cos(), 0., a.sin());
                let at = feet + out * 0.34 + Vec3::Y * (0.08 + i as f32 * 0.036);
                g.add(at, out * 1.15 + Vec3::Y * 0.55, 0.075);
            }
        } else if game.player.grounded {
            for i in 0..26 {
                let a = i as f32 * TAU / 26.;
                let out = Vec3::new(a.cos(), 0., a.sin());
                let up = 0.35 + 0.8 * g.random();
                g.add(
                    feet + out * 0.22 + Vec3::Y * 0.05,
                    out * 1.7 + Vec3::Y * up,
                    0.062,
                );
            }
        }
    }
    g.floating = flight.floating;

    let (handle, place, visible) = &mut *sheet;
    if g.motes.is_empty() && g.trails.iter().all(VecDeque::is_empty) && flight.on < 0.01 {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }
    visible.set_if_neq(Visibility::Inherited);
    place.translation = waist;
    let (right, up) = (*camera.right(), *camera.up());
    let mut out = Sheet::default();
    let on = flight.on;
    let pulse = 1. + 0.05 * flight.beat.sin();
    g.height = 1.;
    out.quad(
        Shape::Aura,
        Vec3::ZERO - *camera.back() * 0.45,
        right * 1.15 * pulse,
        up * 1.15 * pulse,
        ROSE.lerp(GOLD, 0.35).extend(0.20 * on),
    );
    // Beside the island there is no ground for the ring.
    let abyss = game.at_tree()
        && feet.xz().distance(crate::portal::CENTER.xz()) > 6.6
        && game.island_height(feet) == 0.;
    if !tunnel && !abyss && game.travel_time().is_none() {
        let ground = if game.passage.glade() {
            0.
        } else if game.at_tree() {
            game.island_height(feet)
        } else if game.outside() {
            garden::floor(feet)
        } else {
            query
                .cast_ray(
                    feet + Vec3::Y * 0.2,
                    Dir3::NEG_Y,
                    6.,
                    true,
                    &SpatialQueryFilter::default(),
                )
                .map_or(0., |hit| feet.y + 0.2 - hit.distance)
        };
        let height = (feet.y - ground).max(0.);
        g.height = height;
        let r = 0.42 + 0.16 * height.min(2.);
        let turn = Quat::from_rotation_y(flight.beat * 0.22);
        out.quad(
            Shape::Ring,
            Vec3::new(feet.x, ground + 0.035, feet.z) - waist,
            turn * Vec3::X * r,
            turn * Vec3::Z * r,
            GOLD.lerp(ROSE, 0.4)
                .extend(0.95 * on * ease(height, 0.02, 0.30)),
        );
    }
    for (i, trail) in g.trails.iter().enumerate() {
        let (width, hues) = if i < 2 {
            (0.046, [PEARL, ROSE, LILAC])
        } else {
            (0.027, [GOLD, ROSE, LILAC])
        };
        out.ribbon(trail, waist, camera.translation, width, hues);
    }
    for m in &g.motes {
        let u = m.age / m.life;
        let n = |k: u32| noise(m.seed.wrapping_mul(7).wrapping_add(k));
        let twinkle = 0.72 + 0.28 * (m.age * (13. + 9. * n(1)) + n(2) * TAU).sin();
        let size = m.size * twinkle * (u * 9.).min(1.) * (1. - u * u);
        let angle = (n(3) - 0.5) * 1.2 + m.age * (n(4) - 0.5) * 3.;
        let (sin, cos) = angle.sin_cos();
        let shape = match n(5) {
            x if x < 0.62 => Shape::Star,
            x if x < 0.86 => Shape::Dot,
            _ => Shape::Heart,
        };
        out.quad(
            shape,
            m.place - waist,
            (right * cos + up * sin) * size,
            (up * cos - right * sin) * size,
            HUES[(n(6) * 4.99) as usize].extend(1. - u * u),
        );
    }
    if let Some(mut target) = meshes.get_mut(&handle.0) {
        *target = out.mesh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::SKY;

    fn airborne() -> (Journey, Flight) {
        let mut g = Journey::checkpoint(true);
        let mut f = Flight::default();
        f.step(&g);
        g.player.grounded = false;
        g.heart.glide = true;
        (g, f)
    }
    fn run(g: &mut Journey, f: &mut Flight, ticks: u64) {
        for _ in 0..ticks {
            g.tick += 1;
            f.step(g);
        }
    }

    #[test]
    fn floating_never_holds_a_pose_and_landing_returns_to_rest() {
        let (mut g, mut f) = airborne();
        run(&mut g, &mut f, 100);
        assert!(f.on > 0.99 && f.wings.at > 0.9);
        assert_eq!(f.twirl, 0.);
        for joint in ["Arm", "Fore", "Hand", "Shin", "CapeHem", "BraidTip"] {
            // A single pair of moments can hit the same phase of the beat.
            let before = f.pose(joint, "L").unwrap();
            let mut widest = 0_f32;
            for _ in 0..8 {
                run(&mut g, &mut f, 20);
                widest = widest.max(before.angle_between(f.pose(joint, "L").unwrap()));
            }
            assert!(widest > 0.12, "{joint} stands still");
        }
        g.player.grounded = true;
        run(&mut g, &mut f, 200);
        assert_eq!(f.on, 0.);
        let facing = Quat::from_rotation_y(g.player.yaw);
        let (offset, turn) = f.body(facing);
        assert!(offset.length() < 0.001 && turn.angle_between(facing) < 0.002);
    }

    #[test]
    fn asleep_grounded_or_slamming_leonie_does_not_float() {
        let (mut g, mut f) = airborne();
        g.magic.slamming = true;
        run(&mut g, &mut f, 50);
        assert_eq!(f.on, 0.);
        let mut asleep = Journey::checkpoint(false);
        asleep.player.grounded = false;
        asleep.heart.glide = true;
        assert!(!asleep.wears_hat() && !floating(&asleep));
        let mut awake = Journey::checkpoint(true);
        awake.player.grounded = false;
        awake.heart.glide = true;
        assert!(awake.wears_hat() && floating(&awake));
    }

    #[test]
    fn a_pause_freezes_and_a_new_game_resets_the_flight() {
        let (mut g, mut f) = airborne();
        run(&mut g, &mut f, 40);
        let beat = f.beat;
        f.step(&g);
        assert_eq!(f.beat, beat);
        g.tick = 0;
        f.step(&g);
        assert_eq!(f.on, 0.);
    }

    #[test]
    fn glitter_stays_within_its_pool_and_fades_away() {
        let mut g = Glitter::default();
        for _ in 0..MOTES * 2 {
            g.add(Vec3::ZERO, Vec3::X, 0.05);
        }
        assert_eq!(g.motes.len(), MOTES);
        for _ in 0..100 {
            g.age(0.02, Vec3::ZERO);
        }
        assert!(g.motes.is_empty());
    }

    #[test]
    fn she_flies_level_with_the_stars_in_the_tunnel() {
        // Tilting around the waist keeps her body where stars are collected.
        let mut f = Flight::default();
        f.dive.at = 0.86;
        let facing = Quat::from_rotation_y(PI);
        let (offset, turn) = f.body(facing);
        let waist = SKY + offset + turn * (Vec3::Y * 0.62);
        assert!((waist - SKY - Vec3::Y * 0.62).length() < 0.001);
    }
}
