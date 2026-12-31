//! Light in the air: pollen, fireflies, petals, halos, the swirl in the gate and
//! the stars that rush past in the tunnel. Every mote is a function of its number
//! and the clock of the game, so nothing has to be stored and a pause holds all.
use crate::{
    bricks::{CHEST, COUNT, Kind, Landing, Party, SET, TIDY},
    glide::{GOLD, LILAC, Light, MINT, PEARL, ROSE, Shape, Sheet, Shimmer, noise},
    heart::ease,
    location::Place,
    lumies::Lumie,
    movement::*,
    portal::{self, ARCH, DUST, FLY, star},
    title::Letter,
    view::Presenting,
};
use bevy::{
    camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*,
    transform::TransformSystems,
};
use std::f32::consts::{PI, TAU};

pub struct Motes;
impl Plugin for Motes {
    fn build(&self, app: &mut App) {
        app.add_plugins(Flashes)
            .add_systems(PostStartup, spawn)
            .add_systems(
                PostUpdate,
                drift.after(Presenting).before(TransformSystems::Propagate),
            );
    }
}

/// Convert completed pickups into short-lived poses before the next tick.
pub(crate) struct Flashes;
impl Plugin for Flashes {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bursts>()
            .add_systems(FixedPostUpdate, receive.in_set(Post::Observe));
    }
}

#[derive(Resource, Default)]
pub(crate) struct Bursts(Vec<portal::DustCollected>);
impl Bursts {
    #[cfg(test)]
    pub(crate) fn at(&self, tick: u64) -> impl Iterator<Item = portal::DustCollected> + '_ {
        self.0.iter().copied().filter(move |r| r.tick == tick)
    }
}

fn receive(
    game: Res<Journey>,
    mut rewards: MessageReader<portal::DustCollected>,
    mut active: ResMut<Bursts>,
) {
    active
        .0
        .retain(|r| game.in_tunnel() && game.tick.checked_sub(r.tick).is_some_and(|age| age < 90));
    active.0.extend(rewards.read().copied());
}

/// Something that shines in the dark, set beside its model
#[derive(Component, Clone, Copy)]
pub struct Halo {
    pub color: Vec3,
    pub size: f32,
    pub strength: f32,
}

/// A soap bubble of this radius
#[derive(Component, Clone, Copy)]
pub struct Soap(pub f32);

#[derive(Component)]
struct Air;

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lights: ResMut<Assets<Light>>,
) {
    let light = lights.add(Light {
        base: StandardMaterial {
            unlit: true,
            cull_mode: None,
            alpha_mode: AlphaMode::Premultiplied,
            ..default()
        },
        extension: Shimmer::default(),
    });
    commands.spawn((
        Air,
        Mesh3d(meshes.add(Sheet::default().mesh())),
        MeshMaterial3d(light),
        Visibility::Hidden,
        NotShadowCaster,
        NoFrustumCulling,
    ));
}

/// Quads turned towards the camera, relative to `origin`
struct Painter {
    sheet: Sheet,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    eye: Vec3,
    now: f32,
    ahead: f32,
}
impl Painter {
    fn spot(&mut self, shape: Shape, at: Vec3, size: f32, angle: f32, color: Vec3, alpha: f32) {
        if alpha < 0.004 || size < 0.001 {
            return;
        }
        let (s, c) = angle.sin_cos();
        self.sheet.quad(
            shape,
            at - self.origin,
            (self.right * c + self.up * s) * size,
            (self.up * c - self.right * s) * size,
            color.extend(alpha),
        );
    }
    fn halo(&mut self, at: Vec3, size: f32, color: Vec3, alpha: f32) {
        // Closer to the eye, so neither the model nor the floor cuts the glow.
        // Large ones stay behind the figures that stand in front of them.
        let near = if size < 1. { 0.95 } else { 0.16 };
        let to = self.eye - at;
        let (at, size) = if to.length() > 2. * size {
            let share = near * size / to.length();
            (at + to * share, size * (1. - share))
        } else {
            (at, size)
        };
        self.spot(Shape::Aura, at, size, 0., color, alpha);
    }
    /// A matt drop of water or a flake of foam. `size` is half its width and height.
    fn drop(&mut self, at: Vec3, size: Vec2, color: Vec3, alpha: f32) {
        let (right, up) = (self.right * size.x, self.up * size.y);
        if size.min_element() > 0.001 && alpha > 0.01 {
            let at = at - self.origin;
            self.sheet
                .quad(Shape::Petal, at, right, up, color.extend(alpha));
        }
    }
    /// A long light along the direction it travels
    fn streak(&mut self, at: Vec3, along: Vec3, width: f32, color: Vec3, alpha: f32) {
        let side = along.cross(self.eye - at).normalize_or_zero() * width;
        self.sheet.quad(
            Shape::Dot,
            at - self.origin,
            along,
            side,
            color.extend(alpha),
        );
    }
    /// `count` motes in a box that wraps around `center`
    fn field(&mut self, seed: u32, count: u32, center: Vec3, half: Vec3, wind: Vec3) -> Vec<Mote> {
        (0..count)
            .map(|i| {
                let h = |k: u32| noise(seed.wrapping_add(i).wrapping_mul(13).wrapping_add(k));
                let speed = 0.6 + 0.8 * h(3);
                let wave = Vec3::new(
                    (self.now * (0.5 + 0.6 * h(4)) + h(5) * TAU).sin(),
                    (self.now * (0.4 + 0.5 * h(6)) + h(7) * TAU).sin() * 0.6,
                    (self.now * (0.5 + 0.5 * h(8)) + h(9) * TAU).cos(),
                ) * 0.35;
                let from = center - half;
                let free = Vec3::new(h(0), h(1), h(2)) * 2. * half + wind * speed * self.now;
                let p = (free - from).rem_euclid(2. * half) + from;
                let edge = ((p - center).abs() / half).max_element();
                Mote {
                    at: p + wave,
                    seed: h(10),
                    second: h(11),
                    fade: ((1. - edge) * 5.).clamp(0., 1.),
                }
            })
            .collect()
    }
}
struct Mote {
    at: Vec3,
    seed: f32,
    second: f32,
    fade: f32,
}

#[allow(clippy::too_many_arguments)]
fn drift(
    bursts: Res<Bursts>,
    game: Res<Journey>,
    frame: Res<crate::clock::Frame>,
    camera: Single<&Transform, (With<Camera3d>, Without<Air>)>,
    mut sheet: Single<(&Mesh3d, &mut Transform, &mut Visibility), With<Air>>,
    halos: Query<(&Halo, &GlobalTransform, &InheritedVisibility)>,
    soap: Query<(&Soap, &GlobalTransform, &InheritedVisibility)>,
    letters: Query<(&Letter, &GlobalTransform, &InheritedVisibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let place = Place::of(&game);
    let origin = game.player.feet;
    let mut p = Painter {
        sheet: Sheet::default(),
        origin,
        right: *camera.right(),
        up: *camera.up(),
        eye: camera.translation,
        now: frame.seconds(game.tick),
        ahead: frame.fraction(),
    };
    for (halo, at, visible) in &halos {
        if visible.get() {
            let at = at.translation();
            let beat = 1. + 0.10 * (p.now * 2.3 + at.x * 3. + at.y).sin();
            p.halo(at, halo.size * beat, halo.color, halo.strength);
        }
    }
    for (bubble, at, visible) in &soap {
        if visible.get() {
            let t = at.compute_transform();
            let p0 = t.translation;
            // Bubbles wobble and slowly turn their colours.
            let wave = 0.025 * (p.now * 3.1 + p0.x * 4.).sin();
            let r = t.scale.x * bubble.0;
            let color = vec3(p.now * 0.12 + p0.x * 0.7 + bubble.0, 0., 0.);
            let (right, up) = (p.right * r * (1. + wave), p.up * r * (1. - wave));
            p.sheet
                .quad(Shape::Soap, p0 - p.origin, right, up, color.extend(1.));
        }
    }
    for (letter, at, visible) in &letters {
        if visible.get() {
            let (at, size, angle) = crate::title::glint(&game, letter, at);
            p.spot(Shape::Star, at, size, angle, PEARL, 1.);
        }
    }
    match place {
        Place::Room => room(&mut p, &game),
        Place::Home => home(&mut p, &game),
        Place::Garden => garden(&mut p, &game),
        Place::Tunnel => {
            tunnel(&mut p, &game);
            for reward in &bursts.0 {
                if let Some(age) = game.tick.checked_sub(reward.tick) {
                    burst(&mut p, &game, age);
                }
            }
        }
        Place::Island => island(&mut p, &game),
        Place::Glade => glade(&mut p, &game),
    }
    if matches!(place, Place::Room | Place::Home) {
        building(&mut p, &game);
    }
    if game.in_round() {
        round(&mut p, &game);
    }
    let (handle, t, visible) = &mut *sheet;
    let empty = p.sheet.is_empty();
    visible.set_if_neq(if empty {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    t.translation = origin;
    if !empty && let Some(mut mesh) = meshes.get_mut(&handle.0) {
        *mesh = p.sheet.mesh();
    }
}

/// Sparks above the glowing places to hide in and around the waving scarf
fn round(p: &mut Painter, game: &Journey) {
    for (n, (spot, share)) in game.glowing().enumerate() {
        let hue = [GOLD, ROSE, MINT, LILAC][n % 4];
        // A halo in front of her would hide her face.
        let calm = if spot.at.distance(game.player.feet) < 0.9 {
            0.2
        } else {
            1.
        };
        p.halo(spot.at + Vec3::Y * 1.8, 0.62, GOLD, 0.40 * share);
        p.halo(spot.at + Vec3::Y * 0.1, 0.95, hue, 0.36 * share * calm);
        rising(p, n as u32, spot.at, 0.46, 1.9, share);
    }
    if let Some((foot, out)) = game.scarf(0.) {
        p.halo(foot + Vec3::Y * 0.5, 0.95, GOLD, 0.16 * out);
        rising(p, 40, foot, 0.42, 1.2, out);
    }
    if let Some(at) = game.laughing() {
        for k in 0..9u32 {
            let h = |m: u32| noise(6100 + k * 11 + m);
            let u = (p.now * (0.42 + 0.3 * h(0)) + h(1)).fract();
            let turn = h(2) * TAU;
            let far = 0.25 + 0.75 * u;
            let up = 0.5 + 1.5 * u;
            let at = at + vec3(turn.cos() * far, up, turn.sin() * far * 0.6);
            let hue = [ROSE, GOLD, LILAC][k as usize % 3];
            let size = 0.13 * (0.6 + 0.7 * h(3)) * (u * PI).sin().sqrt();
            let shape = if k % 3 == 1 {
                Shape::Star
            } else {
                Shape::Heart
            };
            p.spot(
                shape,
                at,
                size,
                0.4 * (p.now * 2. + turn).sin(),
                hue,
                1. - u * u,
            );
        }
    }
}

fn rising(p: &mut Painter, n: u32, foot: Vec3, wide: f32, high: f32, share: f32) {
    if share <= 0. {
        return;
    }
    for k in 0..7u32 {
        let h = |m: u32| noise(5200 + n * 61 + k * 9 + m);
        let u = (p.now * (0.28 + 0.2 * h(0)) + h(1)).fract();
        let turn = h(2) * TAU + p.now * 0.9;
        let r = wide * (1. - 0.5 * u);
        let at = foot + vec3(turn.cos() * r, 0.1 + high * u, turn.sin() * r);
        let size = 0.10 * (0.6 + 0.8 * h(3));
        p.spot(Shape::Star, at, size, turn, PEARL, (u * PI).sin() * share);
    }
}

fn room(p: &mut Painter, game: &Journey) {
    let warm = vec3(1.0, 0.86, 0.62);
    // The sun falls through both wings of the garden door.
    let fall = vec3(0.75, -3.9, 2.75);
    for (i, x) in [-0.87, -0.12, 0.82, 1.57].into_iter().enumerate() {
        for (k, y) in [2.15, 4.0].into_iter().enumerate() {
            let shift = 0.03 * (p.now * 0.31 + i as f32 * 1.7 + k as f32).sin();
            let far = y / -fall.y;
            let at = vec3(x + fall.x * far, 0.013, -4.3 + fall.z * far);
            let cloud = 0.85 + 0.15 * (p.now * 0.23 + i as f32 * 0.4).sin();
            p.sheet.quad(
                Shape::Pane,
                at + vec3(shift, 0., 0.) - p.origin,
                Vec3::X * 0.36,
                vec3(0.12, 0., -0.56),
                (warm * 0.34 * cloud).extend(1.),
            );
        }
        for k in 0..2 {
            let slow = p.now * (0.17 + 0.05 * k as f32) + i as f32 * 2.1 + k as f32 * 3.;
            let at = vec3(x + 0.22 * slow.sin(), 4.35, -4.15) + fall * 0.5;
            p.sheet.quad(
                Shape::Beam,
                at - p.origin,
                Vec3::X * (0.34 + 0.12 * slow.cos()),
                fall * -0.5,
                (warm * (0.12 + 0.05 * (slow * 1.3).sin())).extend(1.),
            );
        }
    }
    // Small lights in the den and the heart of the teddy lamp
    for i in 0..11 {
        let x = (i as f32 - 5.) * 0.38;
        let beat = 0.75 + 0.25 * (p.now * 1.9 - i as f32 * 0.8).sin();
        let at = vec3(DEN + x, 1.04 + 0.09 * x * x, -4.15);
        p.halo(at, 0.20, if i % 2 == 0 { GOLD } else { ROSE }, 0.42 * beat);
    }
    let breath = 0.5 + 0.5 * (p.now * 1.2).sin();
    p.spot(
        Shape::Aura,
        vec3(2.93, 3.9, -4.15),
        0.95,
        0.,
        ROSE,
        0.20 + 0.10 * breath,
    );
    // Dust dances in the light.
    for m in p.field(
        3,
        90,
        vec3(0.6, 2.5, -1.2),
        vec3(4.4, 2.3, 3.0),
        vec3(0.03, -0.035, 0.02),
    ) {
        let glint = 0.35 + 0.65 * (p.now * (0.7 + m.seed) + m.second * TAU).sin().max(0.);
        p.spot(
            Shape::Dot,
            m.at,
            0.014 + 0.012 * m.seed,
            0.,
            warm,
            0.55 * glint * m.fade,
        );
    }
    if game.awake() {
        for m in p.field(
            5,
            16,
            vec3(0., 2.0, -0.5),
            vec3(5., 1.8, 3.),
            vec3(0.05, 0.04, 0.),
        ) {
            let on = (p.now * (0.9 + m.seed) + m.second * TAU)
                .sin()
                .max(0.)
                .powi(3);
            p.spot(Shape::Star, m.at, 0.05, m.seed, GOLD, on * m.fade);
        }
    }
}

/// Sparks around the parts: where one will stand, where one has just landed and
/// over a finished picture
fn building(p: &mut Painter, game: &Journey) {
    let bricks = &game.bricks;
    let ticks = p.now * 100.;
    if let Some((i, spot)) = bricks.carried.zip(bricks.preview) {
        let kind = SET[i];
        let (at, half) = (spot.centre(kind), spot.half(kind));
        let tall = spot.tall(kind);
        let beat = 0.85 + 0.15 * (p.now * 4.5).sin();
        p.halo(
            at + Vec3::Y * tall * 0.5,
            0.42 + half.x.max(half.y),
            GOLD,
            0.30 * beat,
        );
        // Glowing edges show where it will stand, also against a bright floor.
        let (w, d) = (half.x + 0.012, half.y + 0.012);
        let corner = |x: f32, y: f32, z: f32| at + vec3(x * w, y * tall, z * d);
        let mut edges = Vec::with_capacity(12);
        let ridge = kind == Kind::Roof;
        for s in [-1., 1.] {
            for y in [0., 1.] {
                if !(ridge && y == 1.) {
                    edges.push((corner(-1., y, s), corner(1., y, s)));
                    edges.push((corner(s, y, -1.), corner(s, y, 1.)));
                }
            }
            for z in [-1., 1.] {
                // The slopes of a roof meet above its middle.
                let top = match (ridge, half.x > half.y) {
                    (false, _) => corner(s, 1., z),
                    (true, true) => corner(0., 1., z),
                    (true, false) => corner(s, 1., 0.),
                };
                edges.push((corner(s, 0., z), top));
            }
        }
        if ridge {
            let along = if half.x > half.y {
                Vec3::Z * d
            } else {
                Vec3::X * w
            };
            let top = at + Vec3::Y * tall;
            edges.push((top - along, top + along));
        }
        for (a, b) in edges {
            let half = (b - a) * 0.5;
            // The light fades towards its ends, so it reaches a little further.
            p.streak(a + half, half * 1.22, 0.030, GOLD, 0.95 * beat);
            p.streak(a + half, half * 1.10, 0.011, PEARL, 0.9);
        }
        // Little stars run around the foot and rise.
        for k in 0..10u32 {
            let h = |n: u32| noise(4100 + k * 7 + n);
            let u = (p.now * (0.45 + 0.3 * h(0)) + h(1)).fract();
            let turn = h(2) * TAU + p.now * 0.8;
            let side = vec2(turn.cos(), turn.sin());
            let edge = side / (side.abs() / (half + 0.05)).max_element();
            let point = at + vec3(edge.x, u * (tall + 0.18), edge.y);
            p.spot(Shape::Star, point, 0.05, turn, PEARL, (u * PI).sin());
        }
    }
    for i in 0..COUNT {
        let Some((lands, how)) = bricks.landing(i) else {
            continue;
        };
        let age = (ticks - lands as f32) * 0.01;
        let life = if how == Landing::Set { 0.62 } else { 0.40 };
        if !(0. ..life).contains(&age) {
            continue;
        }
        let u = age / life;
        let foot = bricks
            .rest(i)
            .map_or(CHEST + Vec3::Y * 0.7, |t| t.translation);
        let (count, color) = match how {
            Landing::Set => (12, GOLD),
            Landing::Home => (4, PEARL),
            Landing::Fall => (6, vec3(1.0, 0.94, 0.86)),
        };
        for k in 0..count {
            let h = |n: u32| noise(4300 + i as u32 * 97 + k * 7 + n);
            let turn = (k as f32 + h(0)) / count as f32 * TAU;
            let away = 0.24 + (0.30 + 0.25 * h(1)) * ease(u, 0., 1.);
            let at = foot + vec3(turn.cos() * away, 0.04 + 0.45 * u * h(2), turn.sin() * away);
            if how == Landing::Fall {
                p.spot(Shape::Aura, at, 0.10 + 0.14 * u, 0., color, 0.20 * (1. - u));
            } else {
                let size = (0.05 + 0.05 * h(3)) * (1. - u * u);
                p.spot(Shape::Star, at, size, turn, color, 1. - u * u);
            }
        }
    }
    // A little dust behind a part that Leonie pushes over the floor
    if let Some(shove) = bricks.shoved
        && let Some(body) = bricks.rest(shove.part)
    {
        let age = (ticks - shove.tick as f32) * 0.01;
        let on = (1. - age / 0.35).clamp(0., 1.);
        let floor = bricks.foot(shove.part);
        for k in 0..6u32 {
            let u = (p.now * 1.9 + k as f32 * 0.37).fract();
            let h = |n: u32| noise(4500 + k * 7 + n);
            let across = shove.way.perp() * (h(0) - 0.5) * 0.44;
            let flat = across - shove.way * (0.18 + 0.24 * u);
            let at = body.translation.with_y(floor + 0.05 + 0.10 * u) + vec3(flat.x, 0., flat.y);
            let size = 0.07 + 0.12 * u;
            p.spot(
                Shape::Aura,
                at,
                size,
                0.,
                vec3(1.0, 0.94, 0.86),
                0.22 * on * (1. - u),
            );
        }
    }
    if bricks.tidying > 0 {
        let full = f32::from(bricks.tidying) / f32::from(TIDY);
        for k in 0..12 {
            let turn = k as f32 / 12. * TAU + p.now * 2.;
            let on = (full * 12. - k as f32).clamp(0., 1.);
            let at = CHEST + vec3(turn.cos() * 0.62, 1.05, turn.sin() * 0.62);
            p.spot(Shape::Star, at, 0.09 * on, turn, GOLD, on);
        }
    }
    if let Some(party) = &bricks.party {
        let u = (ticks - party.tick as f32) / Party::LENGTH as f32;
        let on = (u * 9.).min(1.) * ((1. - u) * 4.).min(1.);
        for at in party.parts.iter().filter_map(|&i| bricks.rest(i)) {
            p.halo(at.translation + Vec3::Y * 0.2, 0.62, GOLD, 0.24 * on);
        }
        celebrate(p, party, u);
    }
}

/// Stars circle the finished building, confetti rains down on it.
fn celebrate(p: &mut Painter, party: &Party, u: f32) {
    if !(0. ..1.).contains(&u) {
        return;
    }
    let colors = [GOLD, ROSE, MINT, LILAC, PEARL];
    let on = (u * 9.).min(1.) * ((1. - u) * 4.).min(1.);
    for ring in 0..2 {
        for k in 0..18 {
            let turn = k as f32 / 18. * TAU + p.now * (1.5 - 2.6 * ring as f32);
            let wide = 0.75 + party.tall * 0.22 + 0.25 * ring as f32;
            let rise = party.tall * (0.15 + 0.85 * ease(u * 2.2 - 0.25 * ring as f32, 0., 1.));
            let wave = 0.10 * (turn * 3. + p.now * 4.).sin();
            let at = party.centre + vec3(turn.cos() * wide, rise + wave, turn.sin() * wide);
            let size = 0.085 + 0.035 * (p.now * 7. + k as f32 * 2.1).sin();
            p.spot(Shape::Star, at, size, turn, colors[k % 5], on);
        }
    }
    for k in 0..90u32 {
        let h = |n: u32| noise(4700 + k * 11 + n);
        let t = u * 4.2 - 0.9 * h(0);
        if t <= 0. {
            continue;
        }
        // Up like a fountain, then slowly down while it turns
        let up = 1.1 * (1. - (-3.2 * t).exp()) - 0.42 * t;
        let away = (0.5 + 1.1 * h(1)) * (1. - (-1.9 * t).exp());
        let turn = h(2) * TAU;
        let at = party.centre
            + vec3(
                turn.cos() * away + 0.05 * (t * 5. + turn).sin(),
                party.tall + up + 0.5 * h(3),
                turn.sin() * away,
            );
        if at.y < party.centre.y + 0.02 {
            continue;
        }
        let spin = t * (3. + 4. * h(4)) + turn;
        let shape = if k % 4 == 0 {
            Shape::Heart
        } else {
            Shape::Petal
        };
        let size = 0.045 + 0.03 * h(5);
        p.sheet.quad(
            shape,
            at - p.origin,
            (p.right * spin.cos() + p.up * spin.sin()) * size,
            (p.up * spin.cos() - p.right * spin.sin())
                * size
                * (0.35 + 0.65 * (spin * 1.3).sin().abs()),
            colors[(h(6) * 4.99) as usize].extend(on),
        );
    }
}

/// The flat: sun through the glass front, dust, lamps and steam over the soup
fn home(p: &mut Painter, game: &Journey) {
    let warm = vec3(1.0, 0.88, 0.62);
    let fall = vec3(2.2, -3.8, 2.1);
    if game.player.feet.x < crate::home::EAST {
        for i in 0..6 {
            let x = -15.3 + 1.4 * i as f32;
            for k in 0..2 {
                let slow = p.now * (0.15 + 0.05 * k as f32) + i as f32 * 1.9 + k as f32 * 2.7;
                let at = vec3(x + 0.35 * slow.sin(), 3.75, -4.25) + fall * 0.5;
                p.sheet.quad(
                    Shape::Beam,
                    at - p.origin,
                    Vec3::X * (0.52 + 0.16 * slow.cos()),
                    fall * -0.5,
                    (warm * (0.055 + 0.030 * (slow * 1.3).sin())).extend(1.),
                );
            }
        }
        for m in p.field(
            61,
            110,
            vec3(-11.8, 2.0, -0.6),
            vec3(4.1, 1.9, 4.0),
            vec3(0.035, -0.03, 0.03),
        ) {
            let glint = 0.35 + 0.65 * (p.now * (0.7 + m.seed) + m.second * TAU).sin().max(0.);
            let size = 0.013 + 0.013 * m.seed;
            p.spot(Shape::Dot, m.at, size, 0., warm, 0.6 * glint * m.fade);
        }
        // Light of the screen, the lamps and the oven
        let flicker = 0.9 + 0.1 * (p.now * 3.1).sin() * (p.now * 1.7).cos();
        p.halo(
            vec3(-15.45, 1.66, 0.),
            2.1,
            vec3(0.55, 0.80, 1.0),
            0.10 * flicker,
        );
        for x in [-12.95, -11.45] {
            p.halo(vec3(x, 3.1, 5.64), 0.95, vec3(1.0, 0.82, 0.50), 0.26);
        }
        p.halo(vec3(-7.98, 1.66, 2.86), 0.85, vec3(1.0, 0.68, 0.40), 0.26);
        p.halo(
            vec3(-8.72, 1.19, 8.05),
            0.62,
            vec3(1.0, 0.58, 0.28),
            0.26 * flicker,
        );
        // Steam curls from under the lid and fades below the ceiling.
        for i in 0..22u32 {
            let h = |k: u32| noise(1700 + i * 7 + k);
            let u = (p.now * (0.20 + 0.06 * h(0)) + h(1)).fract();
            let turn = p.now * 0.8 + h(2) * TAU + u * 3.4;
            let at = vec3(-11.60, 1.24, 10.57)
                + vec3(
                    (0.05 + 0.20 * u) * turn.sin(),
                    1.05 * u,
                    (0.05 + 0.16 * u) * turn.cos(),
                );
            let grow = 0.07 + 0.20 * u;
            let veil = 0.30 * (u * PI).sin();
            p.spot(Shape::Aura, at, grow, 0., vec3(1.0, 0.96, 0.92), veil);
            if i % 5 == 0 {
                p.spot(
                    Shape::Heart,
                    at,
                    0.045 + 0.02 * u,
                    0.2 * turn.sin(),
                    ROSE,
                    veil * 3.,
                );
            }
        }
        // Bubbles rise from the dishes.
        for i in 0..7u32 {
            let h = |k: u32| noise(1900 + i * 7 + k);
            let u = (p.now * (0.09 + 0.05 * h(0)) + h(1)).fract();
            let at = vec3(-8.24, 1.02, 9.95)
                + vec3(
                    0.18 * (h(2) - 0.5) - 0.22 * u + 0.05 * (p.now + h(3) * TAU).sin(),
                    0.95 * u,
                    0.5 * (h(4) - 0.5) + 0.06 * (p.now * 0.8 + h(5) * TAU).cos(),
                );
            let r = (0.022 + 0.030 * h(6)) * (u * 12.).min(1.) * ((1. - u) * 30.).min(1.);
            if r > 0.004 {
                let color = vec3(p.now * 0.12 + h(3), 0., 0.);
                let (right, up) = (p.right * r, p.up * r);
                p.sheet
                    .quad(Shape::Soap, at - p.origin, right, up, color.extend(1.));
            }
        }
    }
    if crate::home::parents(game.player.feet.xz()) {
        night(p, game);
    }
    if crate::home::bathroom(game.player.feet.xz()) || game.home.open(crate::home::Door::Bath) {
        froth(p, game);
    }
    for loo in 0..2 {
        rushing(p, game, loo);
    }
    scrubbing(p, game);
    rain(p, game);
    if game.awake() {
        let feet = game.player.feet + Vec3::Y * 1.2;
        for m in p.field(71, 16, feet, vec3(4., 1.3, 3.), vec3(0.05, 0.04, 0.)) {
            let on = (p.now * (0.9 + m.seed) + m.second * TAU)
                .sin()
                .max(0.)
                .powi(3);
            p.spot(Shape::Star, m.at, 0.05, m.seed, GOLD, on * m.fade);
        }
    }
}

/// Soap bubbles rise from the tub. A few are always on their way, and many more after
/// somebody has moved in the foam.
fn froth(p: &mut Painter, game: &Journey) {
    use crate::bath::{FOAM, RISE, TUB, TUB_HALF};
    let tick = p.now * 100.;
    for i in 0..64u32 {
        let h = |k: u32| noise(2700 + i * 11 + k);
        let life = RISE as f32 * (0.55 + 0.45 * h(0));
        let turns = tick / life + h(1);
        let (round, u) = (turns.floor(), turns.fract());
        let birth = tick - u * life;
        if i >= 5 && !game.frothy(birth) {
            continue;
        }
        // Every time from another place
        let g = |k: u32| noise(2700 + i * 11 + k + 977 * (round as u32 % 4096));
        let from = TUB + TUB_HALF * vec2(1.7 * g(5) - 0.85, 1.4 * g(6) - 0.7);
        let swing = p.now * (0.7 + 0.5 * h(7)) + h(8) * TAU;
        let at = vec3(from.x, FOAM + 0.08, from.y)
            + vec3(
                0.34 * u * (g(9) - 0.5) + 0.10 * u * swing.sin(),
                2.35 * u.powf(0.9),
                0.55 * u * g(10) + 0.08 * u * (swing * 0.8).cos(),
            );
        let r = (0.030 + 0.055 * h(2) * h(3)) * (u * 9.).min(1.) * ((1. - u) * 40.).min(1.);
        if r > 0.004 {
            let color = vec3(p.now * 0.12 + h(3), 0., 0.);
            let (right, up) = (p.right * r, p.up * r);
            p.sheet
                .quad(Shape::Soap, at - p.origin, right, up, color.extend(1.));
        }
        // It bursts into a glint.
        if u > 0.985 {
            p.spot(Shape::Star, at, 0.06, h(4), vec3(0.8, 0.95, 1.), 0.8);
        }
    }
}

/// Soap bubbles and hearts whirl out of the bowl while the water rushes.
fn rushing(p: &mut Painter, game: &Journey, loo: usize) {
    use crate::wash::{FLUSH, LOOS};
    let Some(u) = game.rush(loo, p.now * 100. - game.tick as f32) else {
        return;
    };
    let s = u * FLUSH as f32 * 0.01;
    for i in 0..22u32 {
        let h = |k: u32| noise(3500 + i * 7 + k);
        let v = (s - 0.35 - 0.09 * i as f32) / (1.3 + 0.5 * h(0));
        if !(0. ..1.).contains(&v) {
            continue;
        }
        let turn = 1.3 * i as f32 + 3.6 * v;
        let wide = 0.09 + 0.52 * v;
        let at = vec3(
            LOOS[loo].x + wide * turn.sin(),
            0.44 + 1.75 * v,
            LOOS[loo].y + 0.12 + wide * turn.cos(),
        );
        if i % 3 == 0 {
            let hue = [ROSE, GOLD, MINT, LILAC][i as usize / 3 % 4];
            let size = 0.07 + 0.03 * h(1);
            p.spot(
                Shape::Heart,
                at,
                size,
                0.4 * turn.sin(),
                hue,
                (v * PI).sin(),
            );
        } else {
            let r = (0.035 + 0.05 * h(1)) * (v * 9.).min(1.) * ((1. - v) * 30.).min(1.);
            let color = vec3(p.now * 0.12 + h(3), 0., 0.);
            let (right, up) = (p.right * r, p.up * r);
            p.sheet
                .quad(Shape::Soap, at - p.origin, right, up, color.extend(1.));
        }
    }
}

const WATER: Vec3 = vec3(0.62, 0.90, 1.12);
/// The colours of the rainbow in the shower
const BOW: [Vec3; 6] = [
    vec3(1.12, 0.55, 0.60),
    vec3(1.15, 0.80, 0.48),
    vec3(1.15, 1.03, 0.55),
    vec3(0.68, 1.02, 0.72),
    vec3(0.56, 0.86, 1.14),
    vec3(0.86, 0.70, 1.14),
];

/// Foam grows on her hands, small bubbles rise from it, and at the end the last drops
/// fly off and her hands glitter.
fn scrubbing(p: &mut Painter, game: &Journey) {
    use crate::wash::{JETS, Stay};
    let Some(Stay::Basin(i)) = game.staying() else {
        return;
    };
    let ahead = p.now * 100. - game.tick as f32;
    let hands = JETS[i] + vec3(-0.02, -0.05, 0.);
    let foam = game.lather(i, ahead);
    for k in 0..34u32 {
        let h = |n: u32| noise(4100 + k * 7 + n);
        if k < 18 {
            // Most of the foam sticks to her hands.
            let rub = 0.02 * (p.now * 15. + 3. * h(5)).sin();
            let spread = vec3(h(0) - 0.5, 0.55 * h(1) - 0.1, h(2) - 0.5);
            let at = hands + vec3(0.13, 0.12, 0.17) * spread + Vec3::Z * rub;
            let size = foam * (0.020 + 0.018 * h(3));
            p.drop(at, Vec2::splat(size), Vec3::splat(1.22), 1.);
            continue;
        }
        let u = (p.now * (0.45 + 0.3 * h(4)) + h(5)).fract();
        let drift = vec3(0.24 * (h(0) - 0.6), 0.75 * u, 0.3 * (h(2) - 0.5)) * vec3(u, 1., u);
        let r = 0.034 * h(3).max(0.4) * (1. - u) * foam;
        if r > 0.004 {
            let color = vec3(p.now * 0.12 + h(3), 0., 0.);
            let (right, up) = (p.right * r, p.up * r);
            let at = hands + drift - p.origin;
            p.sheet.quad(Shape::Soap, at, right, up, color.extend(1.));
        }
    }
    let run = game.jet(i, ahead);
    for k in 0..7u32 {
        // It splashes where the water meets her hands.
        let h = |n: u32| noise(4400 + k * 5 + n);
        let u = (p.now * 2.6 + h(0)).fract();
        let (a, far) = (TAU * h(1), 0.09 * u);
        let up = 0.12 * u * (1. - u) - 0.05;
        let at = JETS[i] + vec3(far * a.cos(), up, far * a.sin());
        p.drop(at, vec2(0.008, 0.010), WATER, run * (1. - u));
    }
    if let Some(u) = game.shaken(i, ahead) {
        for k in 0..16u32 {
            let h = |n: u32| noise(4500 + k * 5 + n);
            let a = TAU * h(0);
            let far = u * (0.25 + 0.4 * h(1));
            let up = 0.10 + 0.5 * u * h(2) - 0.55 * u * u;
            let at = hands + vec3(far * a.cos(), up, far * a.sin());
            if k % 3 == 0 {
                p.spot(Shape::Star, at, 0.06, a, GOLD, 1. - u);
            } else {
                p.drop(at, vec2(0.011, 0.014), WATER, 1. - u);
            }
        }
    }
}

/// Warm magic rain falls out of the sunflower, and a rainbow stands in it.
fn rain(p: &mut Painter, game: &Journey) {
    use crate::wash::{SPOUT, TRAY, in_tray};
    let ahead = p.now * 100. - game.tick as f32;
    let share = game.raining(ahead);
    if share < 0.01 {
        return;
    }
    let below = in_tray(game.player.feet.xz());
    for i in 0..210u32 {
        let h = |k: u32| noise(4700 + i * 7 + k);
        if h(5) > share {
            continue;
        }
        let u = (p.now * (1.05 + 0.25 * h(0)) + h(1)).fract();
        let (a, wide) = (TAU * h(2), h(3).sqrt());
        let spread = 0.12 + 0.36 * u;
        let at = vec3(
            TRAY.x + wide * spread * a.cos(),
            SPOUT - SPOUT * u.powf(1.25),
            TRAY.y + 0.02 + wide * spread * a.sin(),
        );
        // On her hat the drops jump aside.
        let hat = game.player.feet.y + 1.34;
        if below && at.y < hat && at.xz().distance(game.player.feet.xz()) < 0.24 {
            let v = ((hat - at.y) / 0.35).min(1.);
            let from = game.player.feet.xz();
            let out = (at.xz() - from).normalize_or(Vec2::X) * (0.20 + 0.20 * v);
            let y = hat - 0.10 + 0.34 * v * (1. - v) - 0.1 * v;
            let q = vec3(from.x + out.x, y, from.y + out.y);
            p.drop(q, vec2(0.012, 0.014), WATER, 1. - v);
            continue;
        }
        // Every sixth drop shines in another colour.
        let hue = if i % 6 == 0 {
            BOW[i as usize / 6 % BOW.len()]
        } else {
            WATER
        };
        p.drop(at, vec2(0.0105, 0.026 + 0.026 * u), hue, 0.92);
    }
    // Rings on the tray
    for i in 0..9u32 {
        let turns = p.now * 1.7 + i as f32 * 0.37;
        let g = |k: u32| noise(4900 + i * 5 + k + 811 * (turns.floor() as u32 % 4096));
        let u = turns.fract();
        let at = vec3(
            TRAY.x + 0.62 * (g(0) - 0.5),
            0.062,
            TRAY.y + 0.76 * (g(1) - 0.5),
        );
        let r = 0.03 + 0.10 * u;
        let color = vec3(0.30, 0.62, 0.90).extend(0.8 * share * (1. - u));
        let (right, up) = (Vec3::X * r, Vec3::NEG_Z * r);
        p.sheet.quad(Shape::Ring, at - p.origin, right, up, color);
    }
    // The rainbow of round beads grows from the left to the right.
    let grown = ease(share, 0.2, 1.);
    for (k, hue) in BOW.into_iter().enumerate() {
        let r = 0.92 - 0.052 * k as f32;
        for n in 0..54 {
            let v = (n as f32 + 0.5) / 54.;
            let a = PI * (1. - v);
            let at = vec3(
                TRAY.x - 0.42 + r * a.cos(),
                0.92 + r * a.sin(),
                TRAY.y - 0.34,
            );
            let there = ease(grown * 1.15 - v, 0., 0.15) * ease((PI * v).sin(), 0., 0.35);
            p.drop(at, Vec2::splat(0.030 * there), hue, 0.9);
        }
    }
}

/// The painted sky in the parents' room twinkles. It gets brighter the higher Leonie
/// jumps on the big bed, and her highest jump sets off a shooting star.
fn night(p: &mut Painter, game: &Journey) {
    use crate::home::{Spring, spring};
    let wall = crate::home::PARENTS + 0.16;
    let jumps = spring(game.player.bounce.origin) == Some(Spring::BigBed);
    let level = if jumps { game.player.bounce.level } else { 0 };
    let glow = 0.35 + 0.13 * f32::from(level);
    for i in 0..34u32 {
        let h = |k: u32| noise(2300 + i * 7 + k);
        // Left and right of the door
        let u = 6.1 * h(0);
        let x = if u < 4.6 { -7.4 + u } else { -5.3 + u };
        let at = vec3(x, 1.45 + 2.25 * h(1), wall);
        let on = (p.now * (0.6 + 0.9 * h(2)) + h(3) * TAU).sin().max(0.);
        let size = 0.045 + 0.05 * h(4);
        let hue = [vec3(1., 0.90, 0.62), vec3(0.80, 0.88, 1.0)][(h(5) * 1.99) as usize];
        p.spot(Shape::Star, at, size, 0.4 * h(6), hue, glow * on * on);
    }
    p.halo(
        vec3(-5.05, 2.98, wall),
        0.95,
        vec3(1., 0.86, 0.55),
        0.13 + 0.03 * f32::from(level),
    );
    for x in [-6.44, -3.40] {
        p.halo(vec3(x, 0.84, 7.95), 0.62, vec3(1., 0.80, 0.50), 0.26);
    }
    p.halo(vec3(-2.45, 3.58, 10.9), 0.85, vec3(1., 0.86, 0.58), 0.22);
    let u = (game.tick - game.player.bounce.contact) as f32 / 95.;
    if level == crate::movement::MAX_BOUNCE && u < 1. {
        for k in 0..26 {
            let back = k as f32 / 26.;
            let v = u * 1.25 - 0.25 * back;
            if (0. ..1.).contains(&v) {
                let at = vec3(-7.2 + 4.1 * v, 3.05 + 1.9 * v * (0.75 - v), wall + 0.06);
                let size = 0.17 * (1. - back) + 0.02;
                let fade = (1. - back) * (v * PI).sin().sqrt();
                let shape = if k == 0 { Shape::Star } else { Shape::Dot };
                p.spot(shape, at, size, v * 5., vec3(1., 0.93, 0.70), fade);
            }
        }
    }
}

fn petals(p: &mut Painter, seed: u32, count: u32, center: Vec3, half: Vec3, share: f32) {
    for m in p.field(seed, count, center, half, vec3(0.22, -0.34, 0.12)) {
        let turn = p.now * (0.8 + m.seed) + m.second * TAU;
        let color = [
            vec3(1.0, 0.42, 0.62),
            vec3(1.0, 0.72, 0.80),
            vec3(0.74, 0.56, 1.0),
        ][(m.second * 2.99) as usize];
        // Petals tumble: their width narrows as they turn.
        let size = 0.050 + 0.028 * m.seed;
        let (x, y) = (
            turn.cos() * size,
            size * (0.55 + 0.45 * (turn * 0.7).sin().abs()),
        );
        let lean = Quat::from_axis_angle(p.right.cross(p.up), turn * 0.5);
        if m.seed <= share {
            p.sheet.quad(
                Shape::Petal,
                m.at - p.origin,
                lean * p.right * x,
                lean * p.up * y,
                color.extend(m.fade),
            );
        }
    }
}

fn fireflies(p: &mut Painter, seed: u32, count: u32, center: Vec3, half: Vec3, hues: [Vec3; 3]) {
    for m in p.field(seed, count, center, half, vec3(0.05, 0.02, 0.03)) {
        let on = (p.now * (0.8 + 1.2 * m.seed) + m.second * TAU)
            .sin()
            .max(0.)
            .powf(1.5);
        let hue = hues[(m.second * 2.99) as usize];
        p.spot(Shape::Aura, m.at, 0.17, 0., hue, 0.42 * on * m.fade);
        p.spot(
            Shape::Dot,
            m.at,
            0.040 + 0.018 * m.seed,
            0.,
            hue,
            on * m.fade,
        );
    }
}

const SANDY: Vec3 = vec3(1.0, 0.83, 0.55);

/// A small cloud of sand
fn dust(p: &mut Painter, seed: u32, at: Vec3, u: f32, wide: f32) {
    if !(0. ..1.).contains(&u) {
        return;
    }
    for k in 0..9u32 {
        let h = |n: u32| noise(seed + k * 7 + n);
        let turn = (k as f32 + h(0)) / 9. * TAU;
        let away = wide * (0.35 + 0.65 * h(1)) * ease(u, 0., 0.8);
        let rise = (0.10 + 0.26 * h(2)) * (u * PI * 0.8).sin();
        let at = at + vec3(turn.cos() * away, 0.03 + rise, turn.sin() * away);
        p.spot(Shape::Aura, at, 0.07 + 0.10 * u, 0., SANDY, 0.30 * (1. - u));
        p.spot(Shape::Dot, at, 0.016, 0., SANDY, 0.9 * (1. - u));
    }
}
/// Stars that fly apart
fn sparkle(p: &mut Painter, seed: u32, at: Vec3, u: f32, wide: f32, count: u32, color: Vec3) {
    if !(0. ..1.).contains(&u) {
        return;
    }
    for k in 0..count {
        let h = |n: u32| noise(seed + k * 7 + n);
        let turn = (k as f32 + h(0)) / count as f32 * TAU;
        let away = wide * (0.3 + 0.7 * h(1)) * ease(u, 0., 1.);
        let at = at
            + vec3(
                turn.cos() * away,
                wide * (h(2) * 1.3 * u - 0.2 * u * u),
                turn.sin() * away,
            );
        let size = (0.05 + 0.05 * h(3)) * (1. - u * u);
        p.spot(Shape::Star, at, size, turn + u * 2., color, 1. - u * u);
    }
}

/// Everything that glitters on the playground
fn playground(p: &mut Painter, game: &Journey) {
    use crate::playground::{self as ground, Play, pivot, sand};
    if game.player.feet.x < ground::ARCH.x - 7. {
        return;
    }
    let play = &game.playground;
    let ticks = p.now * 100.;
    let age = |tick: u64| (ticks - tick as f32) * 0.01;
    petals(
        p,
        51,
        16,
        ground::ARCH + Vec3::Y * 1.5,
        vec3(1.7, 1.5, 1.5),
        0.8,
    );
    // The seats draw arcs of light into the air.
    for (i, swing) in play.swings.iter().enumerate() {
        let bright = ((swing.power() - 0.30) * 2.).clamp(0., 1.) * (swing.rate.abs() * 0.5).min(1.);
        for k in 0..22 {
            let back = k as f32 * 0.016;
            let a = swing.angle - swing.rate * back;
            let fade = (1. - k as f32 / 22.).powi(2) * bright;
            for side in [-0.27, 0.27] {
                let at = pivot(i) + vec3(a.sin() * ground::ROPE, -a.cos() * ground::ROPE, side);
                let hue = [GOLD, ROSE][i].lerp(PEARL, k as f32 / 22.);
                p.spot(
                    Shape::Dot,
                    at,
                    0.045 * (1. - 0.6 * k as f32 / 22.),
                    0.,
                    hue,
                    0.8 * fade,
                );
            }
            if k % 5 == 2 {
                let wave = noise(6100 + k) - 0.5;
                let at = pivot(i) + vec3(a.sin(), -a.cos(), 0.) * (ground::ROPE + 0.2 * wave);
                p.spot(Shape::Star, at, 0.07, p.now * 2. + wave * 9., PEARL, fade);
            }
        }
    }
    if let Some(tick) = play.leapt {
        let u = age(tick) / 0.8;
        sparkle(p, 6200, game.player.feet + Vec3::Y * 0.2, u, 0.9, 16, GOLD);
    }
    let sand = &play.sand;
    if let Some(ride) = game.play_ride() {
        match ride.kind {
            Play::Chute => {
                for k in 0..26u32 {
                    let h = |n: u32| noise(6300 + k * 7 + n);
                    let u = ride.s - 0.10 - 1.5 * h(0) * (ride.s * 0.7).min(1.);
                    let fade = (1. - (ride.s - u) / 1.7).clamp(0., 1.) * ride.hold();
                    let at = ground::chute_point(u.max(0.))
                        + vec3(0., 0.08 + 0.35 * h(1), (h(2) - 0.5) * 0.9);
                    let on = (p.now * 5. + h(3) * TAU).sin().max(0.);
                    let hue = [GOLD, PEARL, ROSE, MINT][(k % 4) as usize];
                    p.spot(
                        Shape::Star,
                        at,
                        0.06 + 0.05 * h(4),
                        h(5) * TAU,
                        hue,
                        on * fade,
                    );
                }
            }
            Play::Pole => {
                for k in 0..14u32 {
                    let h = |n: u32| noise(6400 + k * 7 + n);
                    let up = h(0) * (ride.s * 0.8).min(1.1);
                    let turn = h(1) * TAU + up * 5.;
                    let at =
                        game.player.feet + vec3(turn.cos() * 0.16, 1.15 + up, turn.sin() * 0.16);
                    p.spot(
                        Shape::Star,
                        at,
                        0.055,
                        turn,
                        GOLD,
                        ride.hold() * (1. - up / 1.1),
                    );
                }
            }
            Play::Bake | Play::Dig => {
                if let Some(spot) = sand.spot {
                    let at = ground::SAND + vec3(spot.x, ground::SAND_TOP, spot.y);
                    let work = ride.age as f32 + ticks.fract();
                    let puffs: &[f32] = if ride.kind == Play::Dig {
                        &[14., 39., 64.]
                    } else {
                        &[42., 70.]
                    };
                    for (i, start) in puffs.iter().enumerate() {
                        dust(p, 6500 + 70 * i as u32, at, (work - start) / 45., 0.42);
                    }
                }
            }
            _ => {}
        }
    }
    let near = 1. - ((game.player.feet.distance(ground::SAND) - 4.) / 3.).clamp(0., 1.);
    if near > 0. {
        for (i, at) in sand.glints().enumerate() {
            // Each buried treasure blinks in its own rhythm.
            let beat = (p.now * 0.9 + at.x * 3.7 + i as f32).sin().max(0.).powi(8);
            p.spot(
                Shape::Star,
                at + Vec3::Y * 0.06,
                0.10,
                at.x + p.now * 0.3,
                PEARL,
                beat * near,
            );
            p.halo(at + Vec3::Y * 0.03, 0.16, GOLD, 0.35 * beat * near);
        }
        for cake in &sand.cakes {
            let top = cake.place() + Vec3::Y * (ground::show::top(cake.mould) + 0.18);
            if cake.deco == 4 {
                let flicker = 0.85 + 0.15 * (p.now * 13. + cake.at.x * 9.).sin();
                p.halo(top, 0.30, vec3(1.3, 0.72, 0.30), 0.42 * flicker);
            }
            let seed = 6700 + (cake.at.x * 97.) as i32 as u32;
            if cake.born > 0 {
                sparkle(
                    p,
                    seed,
                    cake.place() + Vec3::Y * 0.15,
                    age(cake.born) / 0.7,
                    0.5,
                    12,
                    GOLD,
                );
            }
            if cake.dressed > 0 {
                sparkle(p, seed + 90, top, age(cake.dressed) / 0.6, 0.35, 9, ROSE);
            }
        }
        for (i, (at, tick)) in sand.crumbs.iter().enumerate() {
            dust(p, 6900 + 70 * i as u32, *at, age(*tick) / 0.8, 0.6);
        }
    }
    // A ring of light shows where the mould or the shovel will go.
    if game.play_ride().is_none()
        && let Some(act) = game.sand_choice()
        && act != Play::Hide
        && let Some(spot) = sand.spot
    {
        let mut at = ground::SAND + vec3(spot.x, ground::SAND_TOP + 0.02, spot.y);
        let mut color = GOLD;
        if let Some(cake) = sand.cake().map(|i| sand.cakes[i]) {
            at = cake.place() + Vec3::Y * 0.02;
            color = ROSE;
        }
        for k in 0..28 {
            let turn = k as f32 / 28. * TAU + p.now * 0.6;
            let at = at + vec3(turn.cos(), 0., turn.sin()) * 0.27;
            let beat = 0.6 + 0.4 * (p.now * 4. + k as f32 * TAU / 7.).sin();
            p.spot(Shape::Dot, at, 0.022, 0., color, beat);
        }
    }
    if let Some((i, tick)) = sand.treasure
        && (0. ..3.).contains(&age(tick))
    {
        let from = sand.spot.unwrap_or_default();
        let from = ground::SAND + vec3(from.x, ground::SAND_TOP, from.y);
        let t = ground::show::treasure_way(i, from, game.player.feet, age(tick));
        let on = (age(tick) * 3.).min(1.) * ((3. - age(tick)) * 2.).min(1.);
        p.halo(t.translation, 0.62, GOLD, 0.42 * on);
        for k in 0..10 {
            let turn = k as f32 / 10. * TAU + p.now * 1.4;
            let away = 0.24 + 0.05 * (p.now * 5. + k as f32 * 2.).sin();
            let at = t.translation + (p.right * turn.cos() + p.up * turn.sin()) * away;
            p.spot(Shape::Star, at, 0.055, turn, PEARL, on);
        }
        sparkle(p, 7100, from, age(tick) / 0.9, 0.8, 18, GOLD);
    }
    if sand.full() {
        for k in 0..9u32 {
            let h = |n: u32| noise(7300 + k * 7 + n);
            let u = (p.now * (0.25 + 0.2 * h(0)) + h(1)).fract();
            let at = sand::BOWL + vec3((h(2) - 0.5) * 1.3, 0.15 + 0.45 * u, (h(3) - 0.5) * 0.2);
            p.spot(Shape::Star, at, 0.05, u * 4., GOLD, (u * PI).sin());
        }
    }
}

fn garden(p: &mut Painter, game: &Journey) {
    playground(p, game);
    let feet = game.player.feet;
    let area = feet + vec3(0., 1.5, -1.);
    for m in p.field(11, 110, area, vec3(8., 2.1, 6.5), vec3(0.24, 0.02, 0.10)) {
        let glint = 0.45 + 0.55 * (p.now * (0.8 + m.seed) + m.second * TAU).sin();
        p.spot(
            Shape::Dot,
            m.at,
            0.018 + 0.016 * m.seed,
            0.,
            vec3(1.25, 1.0, 0.58),
            0.55 * glint * m.fade,
        );
    }
    let tree = crate::garden::TREE;
    petals(
        p,
        21,
        46,
        tree + vec3(0., 2.4, 1.6),
        vec3(5.2, 2.6, 3.4),
        if game.awake() { 1. } else { 0.4 },
    );
    if game.awake() {
        fireflies(p, 31, 42, area, vec3(7., 1.6, 5.5), [GOLD, ROSE, MINT]);
        for m in p.field(
            41,
            30,
            area + Vec3::Y * 0.4,
            vec3(7., 2., 5.5),
            Vec3::Y * 0.06,
        ) {
            let on = (p.now * (1.2 + m.seed) + m.second * TAU)
                .sin()
                .max(0.)
                .powi(6);
            p.spot(
                Shape::Star,
                m.at,
                0.11 + 0.07 * m.seed,
                m.seed,
                PEARL,
                on * m.fade,
            );
        }
    }
    let gate = game.arch_open();
    if gate > 0. {
        let lift = game
            .travel_time()
            .map_or(0., |t| ease(t as f32, 150., 360.));
        let r = 1.36 * (0.55 + 0.45 * gate) * gate;
        let center = ARCH + vec3(0., 1.04, 0.02);
        p.sheet.quad(
            Shape::Gate,
            center - p.origin,
            Vec3::X * r,
            Vec3::Y * r,
            vec4(p.now, lift, 1., gate),
        );
        p.spot(
            Shape::Aura,
            center - Vec3::Z * 0.1,
            2.7 + 0.5 * lift,
            0.,
            LILAC.lerp(ROSE, 0.4),
            0.34 * gate,
        );
        // Sparks spiral into the opening.
        for i in 0..58u32 {
            let h = |k: u32| noise(900 + i * 11 + k);
            let u = (p.now * (0.16 + 0.12 * h(0)) + h(1)).fract();
            let a = h(2) * TAU + p.now * 0.5 + u * u * 5.;
            let r = 2.1 * (1. - u).powf(0.8);
            let at = center + vec3(a.cos() * r, a.sin() * r, 0.75 * (1. - u) * (h(3) - 0.15));
            let size = (0.05 + 0.06 * h(4)) * (u * PI).sin();
            let hue = [GOLD, PEARL, LILAC, ROSE, MINT][(h(5) * 4.99) as usize];
            p.spot(Shape::Star, at, size * gate, a, hue, 1.);
        }
    }
    // The freed Lumies leave a little light behind them.
    if game.lumies.has(Lumie::Fips) {
        fireflies(
            p,
            51,
            14,
            feet + Vec3::Y,
            vec3(2., 1., 1.6),
            [GOLD, GOLD, ROSE],
        );
    }
    // Knöpfchen leaves a trail of stars on each of his darts, Blubbi a few bubbles.
    if game.lumies.has(Lumie::Knoepfchen) {
        let v = game.flock.speed(Lumie::Knoepfchen);
        let fast = ((v.length() - 1.6) / 3.).clamp(0., 1.);
        let from = game.lumie_position(Lumie::Knoepfchen, 1.);
        for i in 1..9u32 {
            let h = |k: u32| noise(6100 + i * 7 + k);
            let back = i as f32 / 9.;
            let at = from - v * 0.22 * back
                + vec3(h(0) - 0.5, h(1) - 0.5 - 0.3 * back, h(2) - 0.5) * 0.20;
            let size = 0.085 * (1. - back) + 0.02;
            let hue = [GOLD, PEARL, ROSE][(i % 3) as usize];
            p.spot(Shape::Star, at, size, h(3) * TAU, hue, fast * (1. - back));
        }
    }
    if game.lumies.has(Lumie::Blubbi) {
        let from = game.lumie_position(Lumie::Blubbi, 1.);
        for i in 0..4u32 {
            let u = (p.now * 0.37 + i as f32 * 0.27).fract();
            let sway = 0.07 * (p.now * 2.1 + i as f32 * 2.).sin();
            let at = from + vec3(0.13 + sway, 0.10 + 0.62 * u, 0.12);
            let size = 0.035 + 0.02 * noise(6200 + i);
            p.spot(Shape::Ring, at, size, 0., MINT, 0.75 * (u * PI).sin());
        }
    }
}

fn tunnel(p: &mut Painter, game: &Journey) {
    let sky = portal::SKY + Vec3::Y * 0.68;
    for i in 0..190u32 {
        let h = |k: u32| noise(4000 + i * 11 + k);
        let speed = 10. + 9. * h(0);
        let z = (h(1) * 46. + p.now * speed).rem_euclid(46.) - 38.;
        let a = h(2) * TAU + p.now * 0.12 + z * 0.035;
        let r = 1.9 + 2.9 * h(3).sqrt();
        let at = sky + vec3(a.cos() * r, a.sin() * r, z);
        let near = ((6.0 - z) / 5.).clamp(0., 1.) * ((z + 38.) / 9.).clamp(0., 1.);
        let hue = [PEARL, LILAC, MINT, ROSE, GOLD][(h(4) * 4.99) as usize];
        if i % 3 == 0 {
            let twinkle = 0.6 + 0.4 * (p.now * 6. + h(5) * TAU).sin();
            p.spot(
                Shape::Star,
                at,
                0.09 + 0.10 * h(6),
                h(5) * TAU,
                hue,
                near * twinkle,
            );
        } else {
            p.streak(
                at,
                Vec3::Z * (0.35 + 0.05 * speed),
                0.022 + 0.018 * h(6),
                hue,
                near * 0.85,
            );
        }
    }
    let elapsed = game.travel_time().unwrap_or(FLY);
    for i in 0..DUST.len() {
        let at = star(i, elapsed);
        if game.passage.dust & (1 << i) != 0 || !(-34. ..2.5).contains(&(at.z - sky.z)) {
            continue;
        }
        let near = ((at.z - sky.z + 34.) / 10.).clamp(0., 1.);
        p.halo(at, 1.25, GOLD, 0.62 * near);
        p.spot(
            Shape::Star,
            at - Vec3::Z * 0.3,
            1.15,
            p.now * 0.4,
            GOLD,
            0.55 * near,
        );
        for k in 0..12u32 {
            let u = (p.now * 1.1 + k as f32 / 12.).fract();
            let b = k as f32 * 2.4 + p.now;
            let tail = at + vec3(b.cos() * 0.22 * u, b.sin() * 0.22 * u, -0.3 - 3.2 * u);
            p.spot(
                Shape::Star,
                tail,
                0.15 * (1. - u),
                b,
                PEARL.lerp(GOLD, u),
                near * (1. - u),
            );
        }
    }
}

/// Stars fly apart where Leonie caught one.
fn burst(p: &mut Painter, game: &Journey, age: u64) {
    let u = age as f32 / 90.;
    if u >= 1. {
        return;
    }
    let center = game.player.feet + vec3(0., 0.7, 0.3);
    p.spot(Shape::Ring, center, 0.4 + 2.2 * u, u, GOLD, (1. - u) * 0.9);
    p.halo(center, 1.2 + u, GOLD, (1. - u) * 0.8);
    for i in 0..40u32 {
        let h = |k: u32| noise(7000 + i * 11 + k);
        let a = i as f32 * 2.4;
        let far = (1. - (1. - u).powi(3)) * (0.7 + 1.5 * h(0));
        let at = center + vec3(a.cos() * far, a.sin() * far - 0.3 * u * u, 0.7 * h(1) * u);
        let hue = [GOLD, PEARL, ROSE][i as usize % 3];
        p.spot(
            Shape::Star,
            at,
            0.15 * (1. - u * u),
            a + u * 3.,
            hue,
            1. - u,
        );
    }
}

/// The bud, the breath of the wood behind the gate and the warm wind
/// Sunbeams, fireflies and pollen on the clearing in the Whispering Woods
fn glade(p: &mut Painter, game: &Journey) {
    use crate::glade::{self, CENTER, DOOR, DOOR_YAW, FLOWERS, HILL, MOUTH};
    let ahead = p.ahead;
    // Light falls slantwise through the gaps in the leaves.
    for (i, (x, z, wide)) in [
        (-3.4, -2.6, 0.75),
        (-0.6, -4.4, 0.95),
        (2.9, -3.2, 0.70),
        (4.6, -0.6, 0.55),
        (-5.0, 0.4, 0.50),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = CENTER + vec3(x, 0.05, z);
        let fall = vec3(1.9, -7.4, -1.2);
        let side = fall.cross(p.eye - foot).normalize_or_zero() * wide;
        let calm = 0.75 + 0.25 * (p.now * 0.21 + i as f32 * 1.9).sin();
        p.sheet.quad(
            Shape::Beam,
            foot - fall * 0.5 - p.origin,
            side,
            fall * -0.5,
            (vec3(1.0, 0.94, 0.62) * 0.15 * calm).extend(1.),
        );
    }
    fireflies(
        p,
        161,
        70,
        CENTER + Vec3::Y * 1.4,
        vec3(8.5, 1.5, 7.5),
        [MINT, GOLD, vec3(0.70, 1.0, 0.62)],
    );
    // Seeds with small umbrellas are carried along by the breath of the hill.
    for m in p.field(
        173,
        70,
        CENTER + Vec3::Y * 1.9,
        vec3(9., 2.4, 8.),
        vec3(0.10, 0.05, 0.06),
    ) {
        let hue = PEARL.lerp(GOLD, 0.6 * m.second);
        p.spot(
            Shape::Dot,
            m.at,
            0.022 + 0.014 * m.seed,
            0.,
            hue,
            0.65 * m.fade,
        );
    }
    // Pollen puffs out of his nose whenever he breathes out.
    let blow = game.blows(ahead);
    let head = game.bear_head(ahead);
    if blow > 0.01 {
        for i in 0..22u32 {
            let h = |k: u32| noise(7700 + i * 13 + k);
            let u = (p.now * (0.42 + 0.2 * h(0)) + h(1)).fract();
            let out = vec3((h(2) - 0.5) * 0.9 * u, 0.02 + 0.30 * u * u, 1.20 + 1.0 * u);
            let at = head.transform_point(out);
            let hue = PEARL.lerp(vec3(1.0, 0.94, 0.55), h(3));
            let alpha = 0.75 * blow * (u * PI).sin();
            p.spot(Shape::Dot, at, 0.020 + 0.022 * u, 0., hue, alpha);
        }
    }
    // The way back shines a little, more when they come close.
    let near = 1. - ease(game.player.feet.xz().distance(DOOR.xz()), 1.6, 4.);
    let out = Quat::from_rotation_y(DOOR_YAW);
    for i in 0..18u32 {
        let h = |k: u32| noise(7900 + i * 17 + k);
        let u = (p.now * (0.09 + 0.06 * h(0)) + h(1)).fract();
        let a = TAU * h(2);
        let r = 0.55 * h(3).sqrt() + 0.35 * u;
        let at = DOOR + out * vec3(a.cos() * r, MOUTH + a.sin() * r + 0.3 * u, 1.9 * u - 0.2);
        let hue = [ROSE, GOLD, PEARL][i as usize % 3];
        let alpha = (0.45 + 0.45 * near) * (u * PI).sin();
        p.spot(Shape::Star, at, 0.05 + 0.05 * h(4), a + p.now, hue, alpha);
    }
    // Awake flowers sprinkle their light.
    for i in 0..FLOWERS {
        let glow = game.flower_glow(i, ahead);
        if glow < 0.05 {
            continue;
        }
        let blossom = game.flower_head(i, ahead);
        let hue = [ROSE, LILAC, GOLD][glade::flower(i).kind];
        for k in 0..14u32 {
            let h = |m: u32| noise(8100 + i as u32 * 211 + k * 11 + m);
            let u = (p.now * (0.22 + 0.16 * h(0)) + h(1)).fract();
            let a = TAU * h(2);
            let r = 0.15 + 0.75 * h(3);
            let at = blossom.transform_point(vec3(a.cos() * r, a.sin() * r, 0.25 + 0.8 * u))
                - Vec3::Y * 0.9 * u * u;
            let color = if k % 3 == 0 { PEARL } else { hue };
            let alpha = glow * (u * PI).sin();
            p.spot(
                Shape::Star,
                at,
                0.045 + 0.05 * h(4),
                a + p.now,
                color,
                alpha,
            );
        }
    }
    // All of them together let it rain petals and light.
    if let Some(t) = game.chorus(ahead) {
        let share = ease(t, 60., 260.);
        petals(
            p,
            181,
            90,
            CENTER + Vec3::Y * 2.2,
            vec3(6.6, 2.4, 6.),
            share,
        );
        let song = share - ease(t, 700., 1100.);
        for i in 0..80u32 {
            let h = |k: u32| noise(8800 + i * 13 + k);
            let u = (p.now * (0.10 + 0.08 * h(0)) + h(1)).fract();
            let a = TAU * h(2) + p.now * 0.12;
            let r = 1.2 + 4.8 * h(3);
            let at = CENTER + vec3(a.cos() * r, 0.3 + 3.6 * u, a.sin() * r);
            let hue = [GOLD, ROSE, MINT, LILAC][i as usize % 4];
            p.spot(Shape::Star, at, 0.09, a, hue, song * (u * PI).sin());
        }
    }
    // And moss glitters where the wave has reached the sleeping bear.
    let stir = game.stirring(ahead);
    if stir > 0.01 {
        for i in 0..30u32 {
            let h = |k: u32| noise(9300 + i * 11 + k);
            let u = (p.now * (0.25 + 0.2 * h(0)) + h(1)).fract();
            let (x, z) = ((h(2) - 0.5) * 4.2, (h(3) - 0.5) * 2.8);
            if let Some((at, up)) = glade::moss(x, z) {
                let at = HILL + at + up * (0.12 + 0.7 * u);
                let hue = [MINT, GOLD, PEARL][i as usize % 3];
                let alpha = stir * (u * PI).sin();
                p.spot(Shape::Star, at, 0.075, h(4) * TAU, hue, alpha);
            }
        }
    }
}

fn gate_air(p: &mut Painter, game: &Journey) {
    use crate::{
        gate::{GATE, WIND},
        homes,
    };
    let ahead = p.ahead;
    // Sparks gather around the bud while it glows, and fly apart when it opens.
    let bud = game.bud_frame(ahead);
    let middle = bud.transform_point(Vec3::Z * 0.42);
    let felt = game.opening().map_or(0., |t| {
        ease(t as f32, 10., 110.) - ease(t as f32, 300., 460.)
    });
    let glow = game.glimmer(ahead).max(felt);
    let open = game.wood(ahead);
    if glow > 0.01 {
        for i in 0..34u32 {
            let h = |k: u32| noise(6100 + i * 13 + k);
            let u = (p.now * (0.35 + 0.3 * h(0)) + h(1)).fract();
            let a = TAU * h(2) + p.now * (0.8 + h(3));
            let r = (0.30 + 0.75 * h(4)) * (1. + 1.1 * open) * (1. - 0.55 * u);
            let at = middle + vec3(a.cos() * r, (u - 0.45) * 1.3, a.sin() * r * 0.7);
            let hue = [MINT, GOLD, PEARL][i as usize % 3];
            p.spot(Shape::Star, at, 0.12, a, hue, glow * (u * PI).sin());
        }
    }
    if open > 0.01 {
        // Seeds and little lights drift out of the wood.
        for i in 0..26u32 {
            let h = |k: u32| noise(6500 + i * 17 + k);
            let u = (p.now * (0.07 + 0.06 * h(0)) + h(1)).fract();
            let a = TAU * h(2);
            let r = 0.62 * h(3).sqrt() + 0.55 * u;
            let wave = 0.12 * (p.now * (0.7 + h(4)) + a).sin();
            let at = GATE + vec3(a.cos() * r + wave, a.sin() * r + 0.5 * u, -0.5 + 2.6 * u);
            let hue = [MINT, GOLD, PEARL][i as usize % 3];
            let alpha = 0.85 * (u * PI).sin() * open;
            let shape = if i % 2 == 0 { Shape::Dot } else { Shape::Star };
            p.spot(shape, at, 0.05 + 0.05 * h(5), a + p.now, hue, alpha);
        }
    }
    let wind = ease(game.greening(ahead), 0.6, 0.95);
    if wind > 0. {
        let near = 1. - ease(game.player.feet.xz().distance(WIND.xz()), 1.0, 2.6);
        for i in 0..72u32 {
            let h = |k: u32| noise(6900 + i * 19 + k);
            let u = (p.now * (0.16 + 0.10 * h(0)) + h(1)).fract();
            let a = TAU * h(2) + p.now * (1.5 + 0.5 * h(3)) + u * 5.;
            let r = 0.72 - 0.30 * u + 0.10 * h(4);
            let at = WIND + vec3(a.cos() * r, 0.08 + 3.3 * u, a.sin() * r);
            let hue = [GOLD, ROSE, PEARL][i as usize % 3];
            let alpha = (0.75 + 0.25 * near) * (u * PI).sin().sqrt() * wind;
            let shape = if i % 3 == 0 { Shape::Star } else { Shape::Dot };
            p.spot(shape, at, 0.07 + 0.08 * h(5), a, hue, alpha);
        }
        // Not in front of her face
        p.halo(
            WIND + Vec3::Y * 0.1,
            1.1,
            GOLD,
            0.24 * (1. - 0.7 * near) * wind,
        );
    }
    if game.rising() {
        for i in 0..24u32 {
            let h = |k: u32| noise(7300 + i * 23 + k);
            let u = (p.now * (0.9 + 0.5 * h(0)) + h(1)).fract();
            let a = TAU * h(2) + p.now * 3. + u * 4.;
            let r = 0.45 + 0.35 * h(3);
            let at = game.player.feet + vec3(a.cos() * r, -0.9 + 2.3 * u, a.sin() * r);
            let hue = [GOLD, ROSE, PEARL][i as usize % 3];
            p.spot(Shape::Star, at, 0.11, a, hue, (u * PI).sin());
        }
    }
    // Fips is at home.
    if let Some(t) = game.moving() {
        let u = (t as f32 + ahead - homes::IN as f32) / 120.;
        let door = homes::HOUSE + vec3(-0.55, 0.55, 0.);
        sparkle(p, 7700, door, u, 1.25, 22, GOLD);
        sparkle(p, 7800, door, u * 0.8, 0.9, 14, ROSE);
    }
}

fn island(p: &mut Painter, game: &Journey) {
    let center = portal::CENTER;
    fireflies(
        p,
        61,
        64,
        center + Vec3::Y * 1.5,
        vec3(6.6, 1.6, 6.4),
        [GOLD, ROSE, MINT],
    );
    for m in p.field(
        71,
        90,
        center + Vec3::Y * 1.2,
        vec3(11., 4.6, 10.),
        vec3(0.06, 0.10, 0.),
    ) {
        let on = (p.now * (0.7 + m.seed) + m.second * TAU)
            .sin()
            .max(0.)
            .powi(4);
        let hue = PEARL.lerp(LILAC, m.second);
        p.spot(
            Shape::Star,
            m.at,
            0.07 + 0.09 * m.seed,
            m.seed,
            hue,
            on * m.fade * 0.9,
        );
    }
    if game.passage.bloomed {
        let share = game
            .passage
            .first_bloom
            .map_or(1., |t| ease((game.tick - t) as f32, 40., 260.));
        petals(
            p,
            81,
            110,
            portal::TREE + vec3(0., 2.7, 1.6),
            vec3(6.4, 3.1, 5.2),
            share,
        );
    }
    gate_air(p, game);
    // A wave runs up the trunk and opens the crown.
    if let Some(tick) = game.passage.bloom_tick {
        let u = (game.tick - tick) as f32 / 210.;
        if u < 1. {
            let tree = portal::TREE;
            for i in 0..90u32 {
                let h = |k: u32| noise(9000 + i * 11 + k);
                let v = (u * 1.5 - h(0) * 0.5).clamp(0., 1.);
                let a = i as f32 * 2.4 + u * 6.;
                let r = 0.75 + 2.9 * v * v * h(1);
                let at = tree + vec3(a.cos() * r, 0.2 + 5.2 * v, a.sin() * r * 0.6 + 0.4);
                let hue = [GOLD, ROSE, PEARL, LILAC][i as usize % 4];
                p.spot(Shape::Star, at, 0.16 * (v * PI).sin(), a, hue, 1.);
            }
            p.halo(
                tree + Vec3::Y * 3.2,
                3.4 + 2. * u,
                ROSE,
                0.4 * (u * PI).sin(),
            );
        }
    }
}
