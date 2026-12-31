use crate::play::Toy;
use crate::{
    Menu,
    movement::{BED, EXIT, Goal, Interaction, Journey, SPARKS, TENT},
};
use crate::{
    garden,
    glide::Flight,
    heart::{self, ease},
    playground::{self, Play},
};
use bevy::prelude::*;

pub struct Presentation;
impl Plugin for Presentation {
    fn build(&self, app: &mut App) {
        app.init_resource::<Flight>().add_systems(
            Update,
            (
                crate::room::bind_bedroom,
                present,
                portrait_focus,
                crate::room::lumies::animate,
            )
                .chain()
                .in_set(Presenting),
        );
    }
}

/// Effects that follow Leonie run after her body has moved.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Presenting;

#[derive(Component)]
pub enum Part {
    Camera,
    Moss,
    Glint(usize),
    Wave(usize),
    Player,
    Curtains,
    Fairy(usize),
    Friend(Toy, Transform),
    WoodCat,
    CatEye,
    Pillow,
    Mattress,
    /// Wing of the big felt butterfly on the wall, −1 left
    WallWing(f32),
    /// Something that hangs on a thread
    Mobile(u8),
    /// Upholstery in the flat
    Seat(crate::home::Spring),
    /// A pillow on the big bed and the place where it rests
    Plump(Vec3),
    BounceHeart(u8),
    Roof,
    Guide,
    Spark(usize),
    Heart(usize),
}

/// A pillow gives way below a child and hops along when she jumps beside it. It lies
/// on a bed of the height `bed`; `lift` is how far a jump has thrown it up.
fn plump(t: &mut Transform, rest: f32, bed: f32, middle: f32, pos: Vec3, lift: f32) {
    let contact = (1. - pos.distance(t.translation.with_y(bed)) / 0.6).max(0.);
    t.scale = Vec3::new(
        1. + 0.16 * contact,
        1. - 0.60 * contact,
        1. + 0.15 * contact,
    );
    t.translation.y = rest - 0.068 * contact + lift * (1. - contact);
    t.rotation = Quat::from_rotation_z(lift * (t.translation.x - middle));
}

// Start each selection with a hop, a smaller rebound, then a short rest.
// Use simulation ticks so pausing also freezes the toy.
fn animate_selection(t: &mut Transform, toy: Toy, ticks: u64) {
    let (phase, height, tilt) = match ticks % 140 {
        n @ 0..48 => (n as f32 / 48., 0.26, 0.21),
        n @ 48..68 => ((n - 48) as f32 / 20., 0.045, 0.055),
        _ => return,
    };
    let arc = 4. * phase * (1. - phase);
    let wiggle = tilt * arc * (std::f32::consts::TAU * phase).sin();

    // Most plush models have their origin at the feet. Rock around the middle
    // so the taller toys don't swing into their neighbours.
    let pivot = Vec3::Y * (toy.centre() * t.scale.y);
    let centre = t.rotation * pivot;
    t.rotation *= Quat::from_rotation_z(wiggle);
    t.translation += Vec3::Y * (height * arc) + centre - t.rotation * pivot;
}

// Soften distant scenery during the scripted close-ups only. During play
// even the farthest landing and collectibles stay in focus.
fn portrait_focus(
    mut commands: Commands,
    game: Res<Journey>,
    mut cameras: Query<
        (Entity, Option<&mut bevy::post_process::dof::DepthOfField>),
        With<Camera3d>,
    >,
) {
    use bevy::post_process::dof::{DepthOfField, DepthOfFieldMode};
    for (entity, effect) in &mut cameras {
        let Some(tick) = game.scene() else {
            if effect.is_some() {
                commands.entity(entity).remove::<DepthOfField>();
            }
            continue;
        };
        let s = tick as f32 * 0.01;
        let distance = heart::camera(s).1.length();
        let settings = DepthOfField {
            mode: DepthOfFieldMode::Gaussian,
            focal_distance: distance,
            aperture_f_stops: 0.46,
            max_circle_of_confusion_diameter: 18.,
            max_depth: 18.,
            ..default()
        };
        if let Some(mut lens) = effect {
            *lens = settings;
        } else {
            commands.entity(entity).insert(settings);
        }
    }
}

impl Journey {
    /// What the camera looks at in the bedroom, and from where
    pub(crate) fn bedroom_view(&self, pos: Vec3) -> (Vec3, Vec3) {
        let eye = self.watched(pos);
        let focus = Vec3::new(
            eye.x * 0.73,
            0.63 + pos.y.min(BED) * 0.63 + 0.21 * f32::from(self.bounce.level),
            eye.z * 0.56 - 0.18,
        );
        // Ease closer at the entrance while keeping the direction of travel stable.
        let approach = (2.12 - eye.xz().distance(TENT.xz())).clamp(0., 1.);
        let close = approach * approach * (3. - 2. * approach);
        let centre = TENT + Vec3::new(0., 0.82 + pos.y * 0.35, 0.24);
        (
            focus.lerp(centre, close),
            Vec3::new(0., 5.18, 7.44).lerp(Vec3::new(0., 3.03, 3.97), close),
        )
    }
}

fn present(
    game: Res<Journey>,
    menu: Res<Menu>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    mut selection: Local<Option<(Toy, u64)>>,
    mut flight: ResMut<Flight>,
) {
    if menu.paused() {
        return;
    }
    flight.step(&game);
    let pos = game.previous.lerp(game.feet, fixed.overstep_fraction());
    let facing = Quat::from_rotation_y(game.yaw);
    let walk = game.speed.min(2.) * 0.5;
    let climbing = game.climbing();
    let swing = game.step.sin() * if climbing { 1. } else { walk };
    let bob = if !game.airborne() && !climbing {
        swing.abs() * 0.055
    } else {
        0.
    };
    let now = game.tick as f32 * 0.01;
    let level = f32::from(game.bounce.level);
    let age = (game.tick - game.bounce.contact) as f32 * 0.01;
    let soft = crate::home::spring(game.bounce.origin);
    let spring = if level > 0. {
        -(age * 32.).sin() * (1. - age * 3.).max(0.).powi(2) * (0.055 + level * 0.005)
    } else {
        0.
    };
    // What lies loosely on a bed
    let hop = if level > 0. && age < 0.44 {
        (age * std::f32::consts::PI / 0.44).sin() * (0.05 + level * 0.036)
    } else {
        0.
    };
    let crawl = game.crawling();
    let scene = game.scene().map(|t| t as f32 * 0.01);
    let s = scene.unwrap_or(-1.);
    let hug = game.goal == Goal::Hug;
    let stride = game.heart.step.sin() * walk;
    // The story has its own small heart of lights. Keep the much larger
    // interactive pulse out of the close-ups.
    let pulse = game
        .heart
        .pulse
        .map(|(start, point)| ((game.tick - start) as f32 * 0.01, point));
    *selection = match game.interaction() {
        Some(Interaction::Pickup(id)) => match *selection {
            Some((last, start)) if last == id && start <= game.tick => Some((id, start)),
            _ => Some((id, game.tick)),
        },
        _ => None,
    };
    let nudge = game.cat.last_push.map_or(Vec2::ZERO, |(start, dir)| {
        let age = (game.tick - start) as f32 * 0.01;
        dir * (1. - age * 2.6).max(0.) * (age * 21.).cos()
    });
    for (part, mut t, mut visible) in &mut parts {
        match *part {
            Part::Camera => {
                let overview = menu.at_title();
                let (focus, offset) = if overview {
                    crate::title::camera(now)
                } else if let Some(t) = game.travel_time() {
                    game.flight_camera(t)
                } else if let Some(t) = game.meeting() {
                    game.meeting_camera(t as f32)
                } else if let Some(t) = game.moving() {
                    game.house_camera(t as f32)
                } else if let Some(t) = game.opening() {
                    game.gate_camera(t as f32)
                } else if let Some(t) = game.listening() {
                    game.hill_camera(t as f32)
                } else if let Some(t) = game.owl_scene() {
                    game.owl_camera(t as f32, pos)
                } else if let Some(view) = game.passing_view() {
                    view
                } else if game.passage.island && !hug {
                    let center = crate::portal::CENTER;
                    let focus = center
                        + vec3(
                            (pos.x - center.x) * 0.63,
                            crate::portal::ISLAND_FOCUS + pos.y * 0.36,
                            pos.z * 0.57 - 0.98,
                        );
                    // Beside the blossoms of the Heart Tree it comes along.
                    let near = game.climb_camera(pos);
                    let close = ease(game.look.close(), 0., 1.);
                    (
                        focus.lerp(near.0, close),
                        crate::portal::ISLAND_VIEW.lerp(near.1, close),
                    )
                } else if game.passage.glade && !hug {
                    game.glade_view(pos)
                } else if let Some(t) = game.scene() {
                    crate::heart::camera(t as f32 * 0.01)
                } else if let Some(view) = game.round_view(pos) {
                    view
                } else if crawl {
                    (
                        Vec3::new(pos.x * 0.60 - 1.54, 0.61, pos.z.min(-2.2)),
                        Vec3::new(0., 0.72, 3.88),
                    )
                } else if let Some(Interaction::Play(Play::Swing(_))) = game.riding() {
                    // Low and close, so that the feet fly into the sky.
                    let middle = playground::show::swing_middle();
                    let along = (pos - middle) * vec3(0.30, 0.22, 0.);
                    (middle + along, vec3(6.2, 1.5, 3.5))
                } else if game.outside() && !hug {
                    // Behind the arch the picture belongs to the playground.
                    let eye = game.watched(pos);
                    let far = eye.x - garden::X;
                    let there = ease(far, 8.6, 13.4);
                    let x = garden::X + (far * 0.81).lerp(16.4 + (far - 16.4) * 0.74, there);
                    let focus = Vec3::new(
                        x,
                        1.42 + 0.3 * pos.y,
                        garden::Z + (eye.z - garden::Z) * 0.77 - 1.24,
                    );
                    // The cakes are small, so it comes closer at the sandbox.
                    let sand = if game.in_round() {
                        0.
                    } else {
                        playground::sand::near(pos)
                    };
                    (
                        focus.lerp(pos + vec3(0., 0.42, 0.35), sand),
                        Vec3::new(0., 5.05, 9.62).lerp(vec3(0., 3.7, 4.9), sand),
                    )
                } else if game.in_home() && !hug {
                    let tight = pos.x >= crate::home::EAST || pos.z >= crate::home::KITCHEN;
                    let far = if tight {
                        vec3(0., 5.4, 4.1)
                    } else {
                        vec3(0., 6.6, 6.4)
                    };
                    // Closer to the nose that looks out of the foam, to wet hands and
                    // to the shower
                    let ahead = fixed.overstep_fraction();
                    let close = game.soak(0.).max(0.8 * game.settled(ahead));
                    let close = close.max(0.45 * game.enjoys(ahead));
                    (
                        game.watched(pos).with_y(0.66 + pos.y * 0.48),
                        far.lerp(vec3(0., 3.1, 3.6), close),
                    )
                } else if hug {
                    (pos + Vec3::Y * 0.74, Vec3::new(0., 0.85, 3.62))
                } else {
                    let (focus, offset) = game.bedroom_view(pos);
                    let (wide, far) = game.glance_view();
                    let glance = game.glance();
                    (focus.lerp(wide, glance), offset.lerp(far, glance))
                };
                let (focus, offset) = if overview {
                    (focus, offset)
                } else {
                    game.orbit(pos, focus, offset)
                };
                let change_room = (t.translation.x - focus.x).abs() > 20.
                    || (t.translation.z - focus.z - offset.z).abs() > 9.;
                let k = if overview || change_room || scene.is_some() && s > 0.9 {
                    1.
                } else {
                    1. - (-7.8 * time.delta_secs()).exp()
                };
                let dest = Transform::from_translation(focus + offset).looking_at(focus, Vec3::Y);
                t.translation = t.translation.lerp(dest.translation, k);
                t.rotation = t.rotation.slerp(dest.rotation, k);
            }
            Part::Fairy(i) => {
                let w = (now * 4. - i as f32 * 0.67).sin();
                t.scale = Vec3::splat(if crawl { 0.15 + 0.045 * w } else { 0.095 });
            }
            Part::Curtains => {
                *visible = if crawl {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            Part::Player | Part::Friend(Toy::Ina, _) if crate::actors::paired(&game).is_some() => {
                let turned = Quat::from_rotation_y(game.look.bearing());
                *t = Transform::from_translation(pos + turned * Vec3::X * 0.43)
                    .with_rotation(turned);
            }
            Part::Moss => {
                let f = ease(s, 0.3, 2.8) - ease(s, 36., 38.);
                *visible = if f > 0. {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                t.scale = Vec3::splat(f);
            }
            Part::Glint(i) => {
                let u = ease(s, 37.95, 40.3);
                let fade = u * (1. - ease(s, 43.6, 46.4));
                *visible = if fade > 0. {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if fade <= 0. {
                    continue;
                }
                let a = std::f32::consts::TAU * i as f32 / 48.;
                let shape = vec3(
                    16. * a.sin().powi(3),
                    13. * a.cos() - 5. * (2. * a).cos() - 2. * (3. * a).cos() - (4. * a).cos(),
                    0.,
                );
                t.translation = heart::PLACE
                    + Vec3::X * 0.43
                    + vec3(-0.185, 0.689, 0.282).lerp(vec3(0.134, 1.085, 0.04), u)
                    + shape * (0.011 * (0.15 + u));
                t.scale = Vec3::splat(0.021 * fade * (1. + 0.26 * (a * 5. + s * 4.).sin()));
            }
            Part::Player => {
                let (offset, turn) = flight.body(facing);
                let pose = game.play_pose();
                t.translation =
                    pos + offset + Vec3::Y * (0.006 + if game.grounded { spring } else { 0. });
                t.translation.y -= game.foam_depth(fixed.overstep_fraction());
                let impact = game.magic.impact.map_or(0., |(start, _)| {
                    let u = ((game.tick - start) as f32 / 26.).min(1.);
                    0.17 * (u * std::f32::consts::PI).sin()
                });
                t.scale = Vec3::new(1. + impact * 0.42, 1. - impact, 1. + impact * 0.42);
                if let Some(pose) = &pose {
                    // The seat has to stay under her while the clock runs on.
                    t.translation = pos;
                    t.rotation = pose.turn * facing;
                    continue;
                }
                t.rotation = turn
                    * Quat::from_rotation_x(if hug {
                        0.12
                    } else if game.magic.slamming {
                        -0.21
                    } else {
                        0.
                    });
            }
            Part::Heart(i) => {
                let elapsed = (game.tick - game.hug_start) as f32 * 0.01 - i as f32 * 0.23;
                *visible = if hug && (0.0..1.0).contains(&elapsed) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                let place = Vec3::new((i as f32 - 1.) * 0.38, 1.32 + elapsed * 0.57, 0.02);
                t.rotation = Quat::from_rotation_y(game.look.bearing());
                t.translation = pos + t.rotation * place;
                t.scale = Vec3::splat((elapsed * std::f32::consts::PI).sin().max(0.));
            }
            Part::Wave(index) => {
                *visible = Visibility::Hidden;
                if let Some((age, origin)) = pulse
                    && (0.0..1.55).contains(&age)
                {
                    let radius = if game.magic.big { 5.5 } else { 3. };
                    let u = age / 1.55;
                    let a = index as f32 * std::f32::consts::TAU / 18. + u;
                    *visible = Visibility::Inherited;
                    t.translation = origin
                        + Vec3::new(
                            radius * u * a.cos(),
                            0.55 + 0.38 * (u * std::f32::consts::PI).sin(),
                            radius * u * a.sin(),
                        );
                    t.scale = Vec3::splat((u * std::f32::consts::PI).sin());
                }
            }
            Part::Friend(Toy::Ina, _) if game.awake() => {
                if let Some((_, yaw)) = game.ina_meets() {
                    let bob = 0.014 * (now * 3.).sin();
                    let k = 1. - (-8. * time.delta_secs()).exp();
                    *t = Transform::from_translation(game.heart.companion + Vec3::Y * bob)
                        .with_rotation(t.rotation.slerp(Quat::from_rotation_y(yaw), k));
                    continue;
                }
                if game.in_round() {
                    *t = game.ina_plays_round(fixed.overstep_fraction());
                    if !game.drawn(game.heart.companion.xz()) {
                        t.scale = Vec3::ZERO; // Her room is not in the picture.
                    }
                    continue;
                }
                if let Some((point, scale, yaw)) = game.performance() {
                    *t = Transform::from_translation(point)
                        .with_scale(Vec3::splat(scale))
                        .with_rotation(
                            Quat::from_rotation_y(yaw)
                                * Quat::from_rotation_z((now * 8.).sin() * 0.13),
                        );
                    continue;
                }
                if let Some((_, turn)) = game.ina_seat() {
                    *t = Transform::from_translation(
                        game.heart.companion + Vec3::Y * 0.05 * stride.abs(),
                    )
                    .with_rotation(turn);
                    continue;
                }
                let waits = game.ina_waits().filter(|(p, _)| {
                    p.distance(game.heart.companion.xz()) < 0.1 // She has arrived.
                });
                let yaw = if let Some((_, Some(away))) = waits {
                    away
                } else if walk > 0.1 {
                    game.yaw
                } else {
                    let base = game.look.bearing();
                    let side = Quat::from_rotation_y(-base) * (pos - game.heart.companion);
                    base + side.x.clamp(-0.55, 0.55)
                };
                *t = Transform::from_translation(
                    game.heart.companion
                        + Vec3::Y * (0.012 * (now * 3.).sin() + 0.075 * stride.abs()),
                )
                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(stride * 0.16));
                // Land from the last shared pose and grow into the companion
                // scale without delaying input or moving the gameplay anchor.
                if let Some(wake) = game.heart.release {
                    let elapsed = (game.tick - wake) as f32 * 0.01;
                    if elapsed < 0.72 {
                        let u = ease(elapsed, 0., 0.72);
                        t.scale = Vec3::splat(0.5 + 0.5 * u);
                        t.translation = (heart::PLACE + vec3(0.167, 0.696, 0.125))
                            .lerp(t.translation, u)
                            + Vec3::Y * (0.66 * u * (1. - u));
                        t.rotation = Quat::from_rotation_y(-1.6).slerp(t.rotation, u);
                    }
                }
            }
            Part::Friend(id, home) => {
                *t = home;
                if game.friends.held == Some(id) {
                    // On the lap while she sits, else on her back
                    let toy = game.play_ride().map(|r| r.kind);
                    let sits = matches!(toy, Some(Play::Swing(_) | Play::Chute));
                    let offset = if sits || game.seated() {
                        Vec3::new(0., 0.27, 0.19)
                    } else if toy.is_some() {
                        Vec3::new(0.13, 0.46, -0.25)
                    } else if climbing {
                        Vec3::new(0.18, 0.52, -0.36)
                    } else if hug {
                        Vec3::new(0., 0.62, 0.265)
                    } else {
                        Vec3::new(0., 0.57 + bob * 0.35, 0.30)
                    };
                    t.scale = home
                        .scale
                        .min(Vec3::splat(if id == Toy::Ina { 1. } else { 0.64 }));
                    let facing = game.play_pose().map_or(facing, |p| p.turn * facing);
                    t.rotation = facing
                        * Quat::from_rotation_z(if hug { 0.23 } else { -0.17 + swing * 0.11 });
                    t.translation =
                        pos + facing * offset - t.rotation * Vec3::Y * (id.centre() * t.scale.y);
                    if crawl {
                        // A firm seat on her back, swaying a little with her
                        let (seat, lean) = id.saddle();
                        t.rotation = facing
                            * Quat::from_rotation_z(swing * 0.05)
                            * Quat::from_rotation_x(-lean);
                        t.translation = pos + facing * seat;
                    }
                } else {
                    if let Some(spot) = game.friends.placed[id as usize] {
                        if (spot.y - BED).abs() < 0.02 || (spot.y - 0.07).abs() < 0.001 {
                            t.scale =
                                t.scale
                                    .min(Vec3::splat(if id == Toy::Ina { 1. } else { 0.76 }));
                        }
                        t.translation = spot + Vec3::Y * if id == Toy::Ina { 0.545 } else { 0. };
                        t.rotation = Quat::IDENTITY;
                        if game.stowed(spot.xz()) {
                            t.scale = Vec3::ZERO;
                            continue;
                        }
                    }
                    let surface = if soft.is_some() {
                        crate::home::SEAT
                    } else {
                        BED
                    };
                    let fall = game.friends.fell[id as usize]
                        .map(|(from, start)| (from, (game.tick - start) as f32 / 62.))
                        .filter(|f| f.1 < 1.);
                    if let Some((from, u)) = fall {
                        // Off a tower in a high arc, once around and back on its feet
                        let to = t.translation;
                        t.translation = from
                            .lerp(to, u)
                            .with_y(from.y + (to.y - from.y) * u * u + 1.7 * u * (1. - u));
                        let centre = Vec3::Y * id.centre() * t.scale.y;
                        t.rotation = Quat::from_rotation_z(
                            (from.x - to.x).signum()
                                * (1. - (1. - u).powi(2))
                                * std::f32::consts::TAU,
                        );
                        let lean = t.rotation * centre;
                        t.translation += centre - lean;
                    } else if level > 0.
                        && game.friends.placed[id as usize].is_some_and(|p| {
                            // On a pillow it sits a little higher.
                            (-0.03..0.2).contains(&(p.y - surface))
                                && crate::home::spring(p) == soft
                        })
                    {
                        // Follow the actual arc, including an early landing or a glide.
                        let arc = ((pos.y - surface - 0.01) / (1. + 0.25 * level)).clamp(0., 1.);
                        let distance = t.translation.xz().distance(game.bounce.origin.xz());
                        t.translation.y += arc * (0.39 + 0.20 * level) * (1. - 0.08 * distance);
                        t.rotation = Quat::from_rotation_z(
                            arc * (age * 7. + id as usize as f32).sin() * 0.22,
                        );
                    } else if let Some((selected, start)) = *selection
                        && selected == id
                    {
                        animate_selection(&mut t, id, game.tick - start);
                    }
                }
            }
            Part::WoodCat => {
                let p = game
                    .cat
                    .previous
                    .lerp(game.cat.position, fixed.overstep_fraction());
                t.translation = Vec3::new(p.x, 0.048, p.y);
                t.rotation =
                    Quat::from_rotation_z(-0.14 * nudge.x) * Quat::from_rotation_x(0.14 * nudge.y);
            }
            Part::CatEye => {
                // The painted pupil glides over the eyeball around its middle.
                let look = (pos.xz() - game.cat.position).normalize_or_zero();
                t.rotation = Quat::from_rotation_y(look.x * 0.16)
                    * Quat::from_rotation_x(0.10 - pos.y.min(2.) * 0.08);
                t.scale.y = 1. + nudge.length() * 0.4;
            }
            Part::WallWing(side) => {
                // Slow breaths, and a flutter now and then
                let calm = 0.10 + 0.09 * (now * 1.1).sin();
                let burst = (now * 0.45).sin().max(0.).powi(12);
                let angle = calm + 0.22 * burst * (0.5 + 0.5 * (now * 11.).sin());
                t.rotation = Quat::from_rotation_y(-side * angle);
            }
            Part::Mobile(i) => {
                let phase = f32::from(i) * 1.9;
                t.rotation = Quat::from_rotation_z(0.035 * (now * 0.9 + phase).sin())
                    * Quat::from_rotation_x(0.020 * (now * 0.7 + phase * 1.3).cos())
                    * Quat::from_rotation_y(0.55 * (now * 0.38 + phase).sin());
            }
            Part::Seat(own) => {
                let dip = if soft == Some(own) { spring } else { 0. };
                t.scale.y = 1. + dip / 0.31;
            }
            Part::Mattress => {
                t.scale.y = 1. + if soft.is_some() { 0. } else { spring / 0.12 };
                t.translation.y = BED - 0.12 + t.scale.y * 0.06;
            }
            Part::BounceHeart(i) => {
                let t_arc = (age - f32::from(i / 2) * 0.065) / 0.82;
                *visible = if !game.grounded
                    && level >= 3.
                    && i < game.bounce.level * 2
                    && (0.0..1.0).contains(&t_arc)
                {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *visible == Visibility::Hidden {
                    continue;
                }
                let side = if i % 2 == 0 { -1. } else { 1. };
                let spread = f32::from(i / 2);
                t.translation = game.bounce.origin
                    + Vec3::new(
                        side * (0.24 + t_arc * (1.9 - 0.28 * spread)),
                        0.18 + 4. * t_arc * (1. - t_arc) * (0.72 + spread * 0.29),
                        0.18,
                    );
                t.rotation = Quat::from_rotation_z(side * (t_arc - 0.5));
                t.scale = Vec3::splat((t_arc * std::f32::consts::PI).sin());
            }
            Part::Pillow => {
                let lift = if soft.is_none() { hop } else { 0. };
                plump(&mut t, 1.94, BED, -3.85, pos, lift);
            }
            Part::Plump(rest) => {
                use crate::home::{BIG_BED, SEAT, Spring};
                let lift = if soft == Some(Spring::BigBed) {
                    hop
                } else {
                    0.
                };
                plump(&mut t, rest.y, SEAT, BIG_BED.x, pos, lift);
            }
            Part::Roof => {
                *visible = if game.inside() || (pos.x > 2.65 && pos.z < TENT.z) {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            Part::Guide => {
                *visible = if game.goal == Goal::Follow
                    && !game.awake()
                    && game.scene().is_none()
                    && !crawl
                {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                let Some((tick, origin)) = game.guide else {
                    continue;
                };
                let start = origin
                    + if game.outside() {
                        Vec3::new(-0.6, 1.9, -1.25)
                    } else {
                        Vec3::new(0., 1.02, 0.48)
                    };
                let elapsed = (game.tick - tick) as f32 * 0.01;
                let goal = if game.in_home() {
                    game.home_target()
                } else if game.outside() {
                    game.garden.next_target(game.tick) + Vec3::Y * 1.25
                } else {
                    EXIT + Vec3::new(0., 1.48, 0.58)
                };
                let delta = goal - pos;
                // Loop back to the child if she explores elsewhere. Stay in camera range.
                let cycle = (elapsed - 0.65).max(0.) % 6.;
                let reach = if delta.length() > 4.2 {
                    3.4 - 2.6 * (1. - (cycle - 4.65).abs() / 1.32).max(0.)
                } else {
                    5.
                };
                let near = pos + Vec3::Y * 1.78;
                let target = near + (goal - near).clamp_length_max(reach);
                let f = if game.outside() {
                    (elapsed / 1.8).min(1.)
                } else {
                    ((elapsed - 0.5) / 2.3).clamp(0., 1.)
                };
                let waypoint = (start + target) * 0.5
                    + Vec3::new(-0.54, 1., if game.outside() { 0. } else { 1.2 });
                let dest = start.lerp(waypoint, f).lerp(waypoint.lerp(target, f), f)
                    + Vec3::new((now * 4.).sin() * 0.16, (now * 5.).sin() * 0.18, 0.) * f;
                let snap = elapsed < 0.08 || t.translation.distance(dest) > 8.;
                t.translation = t.translation.lerp(
                    dest,
                    if snap {
                        1.
                    } else {
                        1. - (-4. * time.delta_secs()).exp()
                    },
                );
                t.scale.x = 0.38 + (now * 12.).cos().abs() * 0.72;
            }
            Part::Spark(i) => {
                let captured = game.sparks[i];
                let age = game.last_spark.and_then(|(tick, p)| {
                    (p == SPARKS[i]).then_some((game.tick - tick) as f32 * 0.01)
                });
                *visible = if captured && age.is_none_or(|a| a > 0.45) {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
                let f = age.unwrap_or(0.).min(0.45);
                t.translation =
                    SPARKS[i] + Vec3::Y * ((now * 3. + i as f32).sin() * 0.09 + f * 2.7);
                t.rotation = Quat::from_rotation_z((now * 2. + i as f32).sin() * 0.27 + f * 5.);
                t.scale = Vec3::splat(1. - f * 2.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_jump_holds_the_rendered_frame_until_resume() {
        use crate::controls::Page;
        use bevy::time::{TimePlugin, TimeUpdateStrategy};
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(TimePlugin)
            .insert_resource(Time::<Fixed>::from_hz(100.))
            .init_resource::<Menu>()
            .init_resource::<Flight>()
            .add_systems(PreUpdate, crate::controls::pause_clock)
            .add_systems(Update, present);
        let mut game = Journey::checkpoint(true);
        game.leap(Vec3::Y * 4.);
        assert!(game.airborne());
        game.previous.y = 0.6;
        game.feet.y = 0.65;
        app.insert_resource(game);
        let parts = [
            Part::Player,
            Part::Friend(Toy::Ina, default()),
            Part::Camera,
            Part::WallWing(1.),
        ]
        .map(|part| {
            app.world_mut()
                .spawn((part, Transform::default(), Visibility::Inherited))
                .id()
        });
        let mut sample = |page, from_pause, millis| {
            let mut menu = app.world_mut().resource_mut::<Menu>();
            menu.open(page);
            menu.from_pause = from_pause;
            app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                millis,
            )));
            app.update();
            let world = app.world();
            (
                parts.map(|id| *world.get::<Transform>(id).unwrap()),
                world.resource::<Journey>().tick,
                world.resource::<Time<Fixed>>().overstep(),
                [crate::actors::Actor::Leonie, crate::actors::Actor::Ina]
                    .map(|actor| crate::actors::sample(actor, world.resource::<Journey>())),
            )
        };
        sample(Page::Playing, false, 0);
        let held = sample(Page::Playing, false, 16);
        assert_eq!(held.2, Duration::from_millis(6));
        for ms in [5, 27, 16, 113, 250] {
            assert_eq!(sample(Page::Pause, false, ms), held);
            assert_eq!(sample(Page::Options, true, ms), held);
        }
        let resumed = sample(Page::Playing, true, 80);
        assert_eq!((resumed.1, resumed.2, resumed.3), (held.1, held.2, held.3));
        for (now, before) in resumed.0.into_iter().zip(held.0) {
            assert_eq!(now.translation, before.translation);
            // Interpolation with weight zero may renormalize the quaternion.
            assert!(now.rotation.abs_diff_eq(before.rotation, 1e-6));
        }
        assert_ne!(sample(Page::Playing, true, 3).0, held.0);
        assert_ne!(sample(Page::Title, false, 13).2, held.2);
        assert_ne!(sample(Page::Options, false, 15).2, held.2);
    }

    #[test]
    fn only_friends_on_the_same_cushion_bounce_and_return_to_their_places() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Time<Fixed>>()
            .init_resource::<Journey>()
            .init_resource::<Menu>()
            .add_plugins(Presentation);
        let toys = [Toy::Cat, Toy::Ina, Toy::Bird];
        let ids = toys.map(|id| {
            app.world_mut()
                .spawn((
                    Part::Friend(id, default()),
                    Transform::default(),
                    Visibility::Inherited,
                ))
                .id()
        });
        let mut sample = |height: f32, level: u8| {
            let mut j = app.world_mut().resource_mut::<Journey>();
            j.tick += 25;
            j.grounded = height == 0.;
            j.feet = Vec3::new(-3.85, BED + 0.01 + height, -2.8);
            j.previous = j.feet;
            j.bounce.level = level;
            j.bounce.origin = j.feet;
            for (id, x) in toys.into_iter().zip([-5.25, -2.45, -3.85]) {
                j.friends.placed[id as usize] = Some(Vec3::new(
                    x,
                    if id == Toy::Bird { 0.07 } else { BED },
                    -3.36,
                ));
            }
            app.update();
            ids.map(|id| app.world().get::<Transform>(id).unwrap().translation)
        };
        let rest = sample(0., 0);
        let low = sample(1.25, 1);
        let high = sample(2.25, 5);
        for i in [0, 1] {
            assert!(low[i].y > rest[i].y + 0.4 && high[i].y > low[i].y + 0.5);
        }
        assert_eq!(high[2], rest[2]);
        assert_eq!(sample(0., 5), rest);

        let mut j = app.world_mut().resource_mut::<Journey>();
        let sofa = crate::home::SOFA;
        let seat = vec3(sofa.x, crate::home::SEAT + 0.02, sofa.y);
        j.friends.placed[Toy::Bird as usize] = Some(seat);
        j.bounce.origin = seat;
        j.feet = seat + Vec3::Y * 2.;
        j.previous = j.feet;
        app.update();
        let now = ids.map(|id| app.world().get::<Transform>(id).unwrap().translation);
        assert_eq!(now[..2], rest[..2]);
        assert!(now[2].y > seat.y + 0.5);
    }

    #[test]
    fn all_toys_rock_both_ways_and_land_at_their_original_position() {
        let home = Transform::from_xyz(1., 0.3, 0.).with_scale(Vec3::splat(0.8));
        for toy in Toy::ALL {
            let at = |ticks| {
                let mut pose = home;
                animate_selection(&mut pose, toy, ticks);
                pose
            };
            assert!(at(12).rotation.z > 0.06);
            assert!(at(36).rotation.z < -0.06);
            assert!((at(24).translation.y - home.translation.y - 0.26).abs() < 0.001);
            assert!(at(58).translation.y > home.translation.y);
            assert_eq!(at(68), home);
            assert_eq!(at(164), at(24));
        }
    }

    #[test]
    fn every_friend_sits_firmly_on_her_back_while_she_crawls() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Time<Fixed>>()
            .init_resource::<Journey>()
            .init_resource::<Menu>()
            .add_plugins(Presentation);
        for toy in Toy::ALL {
            let id = app
                .world_mut()
                .spawn((
                    Part::Friend(toy, default()),
                    Transform::default(),
                    Visibility::Inherited,
                ))
                .id();
            for (step, yaw) in [(0., 0.), (1.5, 0.), (4.6, 2.), (0.7, -2.6)] {
                let mut j = app.world_mut().resource_mut::<Journey>();
                j.feet = Vec3::new(crate::movement::DEN, 0.01, -3.1);
                j.previous = j.feet;
                j.friends.held = Some(toy);
                (j.step, j.yaw, j.speed) = (step, yaw, 2.);
                assert!(j.crawling());
                let feet = j.feet;
                app.update();
                let t = app.world().get::<Transform>(id).unwrap();
                let seat = Quat::from_rotation_y(-yaw) * (t.translation - feet);
                assert!(seat.distance(toy.saddle().0) < 0.001, "{toy:?} at {seat}");
                // Her back is between hip and neck, 38 to 45 cm above the floor.
                assert!((0.38..0.45).contains(&seat.y) && (-0.13..0.12).contains(&seat.z));
                assert!((t.rotation * Vec3::Y).y > 0.97, "{toy:?} tips over");
            }
            app.world_mut().despawn(id);
        }
    }

    #[test]
    fn changing_selection_restarts_the_hop_and_resets_the_previous_toy() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Time<Fixed>>()
            .init_resource::<Journey>()
            .init_resource::<Menu>()
            .add_plugins(Presentation);
        let world = app.world_mut();
        let cat = world
            .spawn((
                Part::Friend(Toy::Cat, default()),
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        let ina = world
            .spawn((
                Part::Friend(Toy::Ina, default()),
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        world.resource_mut::<Journey>().feet = TENT;
        let mut at = |tick, cycle| {
            let mut game = app.world_mut().resource_mut::<Journey>();
            game.tick = tick;
            if cycle {
                game.friends.cycle(TENT, 1);
            }
            app.update();
            [cat, ina].map(|id| app.world().get::<Transform>(id).unwrap().translation.y)
        };
        assert_eq!(at(99, false), [0., 0.]);
        assert!(at(111, false)[0] > 0.18);
        assert_eq!(at(112, true), [0., 0.]);
        assert_eq!(at(136, false), [0., 0.26]);
    }
}
