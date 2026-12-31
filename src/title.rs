//! The start screen: a small performance above the island of the Heart Tree. The
//! tree blossoms in front of a huge moon, Leonie and Ina fly around it and plump
//! letters hop into the picture. It plays on a journey of its own; starting the
//! game replaces that journey by the saved one.
use crate::{
    Journey, Menu, heart::ease, motes::Halo, portal::CENTER, props::Prop, view::Presenting,
};
use bevy::{
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use std::f32::consts::PI;

pub struct Titles;
impl Plugin for Titles {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ready>()
            .add_systems(Startup, (raise, veil))
            .add_systems(FixedUpdate, perform.in_set(crate::movement::Phase::Action))
            .add_systems(Update, (soften, lift.after(Presenting)))
            .add_systems(
                PostUpdate,
                hang.after(Presenting).before(TransformSystems::Propagate),
            );
    }
}

/// The clock of the performance starts here, so nothing on the island is younger.
const START: u64 = 1000;
/// Seconds until the letters appear and until the tree opens its blossoms
const LETTERS_AT: f32 = 0.9;
const BLOOM_AT: f32 = 2.1;

fn seconds(game: &Journey) -> f32 {
    (game.tick.max(START) - START) as f32 * 0.01
}

fn opening() -> Journey {
    let mut game = Journey::checkpoint(true);
    game.tick = START;
    game.passage.route = crate::location::Route::Island;
    game.heart.glide = true;
    game.player.grounded = false;
    (game.player.feet, game.player.yaw) = flight(0.);
    game.player.previous = game.player.feet;
    game.heart.companion = beside(0.);
    game
}

/// Seconds for one round
const ROUND: f32 = 33.;

/// Where Leonie flies: she dances in front of the moon, circles the tree and
/// comes close to the viewer on her way back.
fn path(s: f32) -> Vec3 {
    // Place relative to the island and the share of the round at which she is there
    const WAY: [(f32, [f32; 3]); 10] = [
        (0.00, [-1.72, 1.52, 11.0]),
        (0.24, [-1.55, 1.66, 11.05]),
        (0.46, [-1.62, 1.46, 10.9]),
        (0.54, [1.90, 1.80, 7.8]),
        (0.61, [7.00, 3.60, -1.1]),
        (0.68, [6.10, 5.40, -6.2]),
        (0.75, [1.20, 2.80, -6.4]),
        (0.82, [-3.30, 1.30, -2.4]),
        (0.89, [-3.00, 0.60, 3.1]),
        (0.95, [-2.10, 0.95, 8.2]),
    ];
    let u = (s / ROUND).rem_euclid(1.);
    let n = WAY.len();
    let i = WAY.iter().rposition(|(at, _)| *at <= u).unwrap_or(0);
    let node = |k: isize| {
        let j = (i as isize + k).rem_euclid(n as isize) as usize;
        let lap = (i as isize + k).div_euclid(n as isize) as f32;
        (WAY[j].0 + lap, Vec3::from(WAY[j].1))
    };
    let ((t0, a), (t1, b), (t2, c), (t3, d)) = (node(-1), node(0), node(1), node(2));
    // Hermite curve through uneven times, so she neither stops nor jerks,
    // and long stays beside short ways do not swing past their place.
    let calm = |h: f32, k: f32| h.min(k) / h.max(k);
    let m1 = (c - a) / (t2 - t0) * calm(t1 - t0, t2 - t1);
    let m2 = (d - b) / (t3 - t1) * calm(t2 - t1, t3 - t2);
    let (h, f) = (t2 - t1, (u - t1) / (t2 - t1));
    let (f2, f3) = (f * f, f * f * f);
    CENTER
        + b * (2. * f3 - 3. * f2 + 1.)
        + m1 * h * (f3 - 2. * f2 + f)
        + c * (3. * f2 - 2. * f3)
        + m2 * h * (f3 - f2)
}

/// Leonie's place and the direction she looks to
fn flight(s: f32) -> (Vec3, f32) {
    let at = path(s);
    let v = (path(s + 0.12) - path(s - 0.12)) / 0.24;
    // She looks at the viewer while she dances, and ahead when she sets off.
    let to = eye(s) - at;
    let dance = to.xz().normalize() * 1.1 + vec2(0.25 * (s * 0.7).sin(), 0.);
    let along = v.xz() * ease(v.xz().length(), 0.7, 2.2);
    let look = dance * (1. - ease(v.xz().length(), 0.8, 2.4)) + along;
    (at, look.x.atan2(look.y))
}

/// Ina follows a moment later, on the side of the viewer.
fn beside(s: f32) -> Vec3 {
    let at = path(s - 0.42);
    let v = path(s) - at;
    let away = ease(v.length(), 0.2, 0.9);
    let rest = vec3(0.90, 0.46 + 0.10 * (s * 1.7).sin(), 0.22);
    let behind = vec3(0.30, 0.42, 0.55);
    at + rest.lerp(behind, away)
}

/// The models are there. The performance waits behind the veil until then.
#[derive(Resource, Default)]
struct Ready(bool);

fn perform(mut game: ResMut<Journey>, menu: Res<Menu>, ready: Res<Ready>, mut on: Local<bool>) {
    if !menu.at_title() {
        *on = false;
        return;
    }
    if !*on {
        *on = true;
        *game = opening();
        return;
    }
    if !ready.0 {
        return;
    }
    game.tick += 1;
    let s = seconds(&game);
    let (feet, yaw) = flight(s);
    game.player.previous = game.player.feet;
    game.player.feet = feet;
    let turn = yaw - game.player.yaw;
    game.player.yaw += turn.sin().atan2(turn.cos()) * 0.06;
    // Ina looks where they fly, and at Leonie while she dances.
    game.player.speed = if feet.distance(game.player.previous) > 0.014 {
        1.
    } else {
        0.
    };
    game.heart.companion = beside(s);
    if !game.passage.bloomed && s >= BLOOM_AT {
        game.passage.bloomed = true;
        game.passage.first_bloom = Some(game.tick);
        game.passage.bloom_tick = Some(game.tick);
    }
}

/// Direction of the moon, right above the crown of the tree
pub const MOON: Vec3 = vec3(0.375, 0.190, -1.);

fn eye(s: f32) -> Vec3 {
    // From high above the clouds down to the island
    let far = 1. - ease(s, -0.6, 5.2);
    CENTER
        + vec3(
            -4.6 + 0.50 * (s * 0.13).sin(),
            2.5 + 0.22 * (s * 0.19).sin(),
            16.6 + 0.35 * (s * 0.11).cos(),
        )
        + vec3(-3.5, 4.8, 13.) * far * far
}

/// Focus of the camera and the way from there to the eye
pub fn camera(now: f32) -> (Vec3, Vec3) {
    let s = (now - START as f32 * 0.01).max(0.);
    let eye = eye(s);
    let focus = CENTER + vec3(-2.35, 3.25, -2.25);
    (focus, eye - focus)
}

/// The light of the letters. It is too weak to reach the island.
#[derive(Component)]
struct Lamp;

/// One of the letters, or the heart above the i
#[derive(Component, Clone, Copy)]
pub(crate) struct Letter {
    index: usize,
    /// Middle of its foot in heights of a small letter, from the lower left corner
    at: Vec2,
    heart: bool,
}

/// Half widths from art/titel/build.py
const LETTERS: [f32; 10] = [
    0.696, 0.643, 0.675, 0.625, 0.205, 0.643, 0.733, 0.525, 0.625, 0.730,
];
/// The whole lettering in heights of a small letter
const SIZE: Vec2 = vec2(8.0, 5.2);
/// Share of the height of the window that it takes, and its distance to the edges
pub const TALL: f32 = 0.415;
pub const LEFT: f32 = 0.055;
pub const TOP: f32 = 0.035;

fn places() -> [Vec2; 10] {
    let mut out = [Vec2::ZERO; 10];
    let mut x = 0.32;
    for (i, half) in LETTERS.into_iter().enumerate() {
        if i == 6 {
            x = 1.50;
        }
        x += half;
        out[i] = vec2(x, if i < 6 { 2.85 } else { 0.36 });
        x += half + if i == 6 { 0.42 } else { 0.10 };
    }
    out
}

fn raise(mut commands: Commands) {
    const NAMES: [&str; 10] = [
        "Buchstabe0",
        "Buchstabe1",
        "Buchstabe2",
        "Buchstabe3",
        "Buchstabe4",
        "Buchstabe5",
        "Buchstabe6",
        "Buchstabe7",
        "Buchstabe8",
        "Buchstabe9",
    ];
    let places = places();
    for (index, name) in NAMES.into_iter().enumerate() {
        let letter = Letter {
            index,
            at: places[index],
            heart: false,
        };
        commands.spawn((Prop(name), letter, Transform::default(), Visibility::Hidden));
    }
    commands.spawn((
        Lamp,
        PointLight {
            color: Color::srgb(1., 0.95, 0.90),
            range: 5.,
            radius: 0.25,
            ..default()
        },
        Transform::default(),
    ));
    commands.spawn((
        Prop("Titelherz"),
        Letter {
            index: 4,
            at: places[4] + Vec2::Y * 1.62,
            heart: true,
        },
        Halo {
            color: crate::glide::ROSE,
            size: 0.34,
            strength: 0.12,
        },
        Transform::default(),
        Visibility::Hidden,
    ));
}

/// The letters hang in the air right in front of the eye. Shadows of the scene
/// would only look like dirt on them.
fn soften(mut commands: Commands, letters: Query<&Children, (With<Letter>, Changed<Children>)>) {
    for children in &letters {
        for child in children {
            commands
                .entity(*child)
                .insert((NotShadowCaster, NotShadowReceiver));
        }
    }
}

/// Grows past its size and settles
fn pop(t: f32) -> f32 {
    if t <= 0. {
        0.
    } else {
        1. - (-6.5 * t).exp() * (11. * t).cos()
    }
}

type Eye<'w, 's> = Single<'w, 's, (&'static Transform, &'static Projection), With<Camera3d>>;
type Glow<'w, 's> = Single<
    'w,
    's,
    (&'static mut Transform, &'static mut PointLight),
    (With<Lamp>, Without<Camera3d>),
>;
type Hung<'w, 's> = Query<
    'w,
    's,
    (
        &'static Letter,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<Camera3d>, Without<Lamp>),
>;

fn hang(
    (game, menu): (Res<Journey>, Res<Menu>),
    frame: Res<crate::clock::Frame>,
    time: Res<Time<Real>>,
    mut shown: Local<f32>,
    camera: Eye,
    mut lamp: Glow,
    mut letters: Hung,
) {
    // The settings need the place of the letters.
    let goal = if menu.page == crate::controls::Page::Title {
        1.
    } else {
        0.
    };
    let step = time.delta_secs().min(0.05) * 5.;
    *shown = if menu.at_title() {
        *shown + (goal - *shown).clamp(-step, step)
    } else {
        0.
    };
    let (view, projection) = *camera;
    let Projection::Perspective(lens) = projection else {
        return;
    };
    let s = seconds(&game) + frame.fraction() * 0.01;
    const FAR: f32 = 4.2;
    let high = 2. * FAR * (lens.fov * 0.5).tan();
    let unit = TALL * high / SIZE.y;
    let corner = vec2(
        (LEFT - 0.5) * high * lens.aspect_ratio,
        (0.5 - TOP - TALL) * high,
    );
    lamp.0.translation = view.transform_point(vec3(corner.x + 0.9, 1.75, -2.3));
    lamp.1.intensity = 210_000. * *shown;
    for (letter, mut t, mut visible) in &mut letters {
        let i = letter.index as f32;
        let wait = LETTERS_AT + 0.10 * i + if letter.heart { 0.40 } else { 0. };
        let size = pop(s - wait) * *shown * *shown;
        visible.set_if_neq(if size > 0.01 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if size <= 0.01 {
            continue;
        }
        // Every nine seconds a hop runs through the names.
        let hop = ((s - 6. - 0.11 * i).rem_euclid(9.) / 0.62).min(1.);
        let hop = if s > 6. { (hop * PI).sin() } else { 0. };
        let sway = s * 1.25 - i * 0.7;
        let lean = 0.065 * (i * 2.4 + 0.6).sin();
        let mut scale = unit * size;
        if letter.heart {
            let beat = (s * 1.15).fract();
            let thump = |at: f32| (-((beat - at) / 0.07).powi(2)).exp();
            scale *= 1. + 0.13 * thump(0.16) + 0.08 * thump(0.36);
        }
        let at = corner + (letter.at + vec2(0., 0.035 * sway.sin() + 0.26 * hop)) * unit;
        let turn = Quat::from_rotation_z(lean + 0.022 * (sway * 0.8).sin())
            * Quat::from_rotation_y(0.16 * (sway * 0.6).sin() + 0.10)
            * Quat::from_rotation_x(-0.05 + 0.16 * hop);
        *t = Transform {
            translation: view.translation + view.rotation * at.extend(-FAR),
            rotation: view.rotation * turn,
            scale: vec3(scale * (1. - 0.08 * hop), scale * (1. + 0.08 * hop), scale),
        };
    }
}

/// The upper edge of a letter catches the light now and then: place, size, angle
pub fn glint(game: &Journey, letter: &Letter, at: &GlobalTransform) -> (Vec3, f32, f32) {
    let s = seconds(game);
    let t = at.compute_transform();
    let turn =
        (s * 0.42 + letter.index as f32 * 0.37 + if letter.heart { 0.5 } else { 0. }).fract();
    let on = (turn * PI / 0.22).sin() * f32::from(turn < 0.22);
    let spot = if letter.heart {
        vec3(-0.12, 0.12, 0.30)
    } else {
        let tall = if matches!(letter.index, 0 | 6 | 7) {
            1.5
        } else {
            0.98
        };
        vec3(-0.6 * LETTERS[letter.index] + 0.1, tall, 0.34)
    };
    (t.transform_point(spot), t.scale.x * 0.62 * on, s * 0.5)
}

/// Covers the picture until the models are there, and between title and game
#[derive(Component)]
struct Veil;

const NIGHT: Color = Color::srgb(0.10, 0.05, 0.22);
const DAWN: Color = Color::srgb(1., 0.95, 0.90);

fn veil(mut commands: Commands) {
    commands.spawn((
        Veil,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(NIGHT),
        GlobalZIndex(20),
        Pickable::IGNORE,
    ));
}

#[derive(Default)]
struct Curtain {
    title: Option<bool>,
    frames: u32,
    cover: f32,
    color: Option<Color>,
}

fn lift(
    (game, menu): (Res<Journey>, Res<Menu>),
    time: Res<Time<Real>>,
    letters: Query<&Children, With<Letter>>,
    rigs: Query<&crate::actors::Rig>,
    mut veil: Single<(&mut BackgroundColor, &mut Visibility), With<Veil>>,
    mut state: Local<Curtain>,
    mut ready: ResMut<Ready>,
) {
    // Give the graphics card a few frames to prepare the surfaces, too.
    if !ready.0 {
        let there = !game.access.island_blocked
            && !game.access.garden_blocked
            && letters.iter().count() == LETTERS.len() + 1
            && rigs.iter().count() > 1;
        state.frames += u32::from(there);
        state.cover = 1.;
        ready.0 = !menu.at_title()
            || game.access.failed
            || state.frames >= 24
            || time.elapsed_secs() > 20.;
    }
    let title = menu.at_title();
    if state.title.replace(title).is_some_and(|was| was != title) {
        state.cover = 1.;
        state.color = Some(if title { NIGHT } else { DAWN });
    } else if ready.0 {
        state.cover = (state.cover - time.delta_secs().min(0.05) / 0.9).max(0.);
    }
    if game.access.hold && !game.access.failed && menu.page == crate::controls::Page::Playing {
        state.cover = 1.;
    }
    let (color, visible) = &mut *veil;
    let f = state.cover;
    color.0 = state
        .color
        .unwrap_or(NIGHT)
        .with_alpha(f * f * (3. - 2. * f));
    visible.set_if_neq(if f > 0. {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::TREE;

    #[test]
    fn title_keeps_moving_after_pause_and_in_its_settings() {
        use crate::controls::Page;
        use bevy::time::{TimePlugin, TimeUpdateStrategy};
        let mut app = App::new();
        app.add_plugins(TimePlugin)
            .init_resource::<Menu>()
            .init_resource::<Journey>()
            .insert_resource(Ready(true))
            .insert_resource(TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(40),
            ))
            .add_plugins(crate::clock::Clocks)
            .add_systems(FixedUpdate, perform);
        app.world_mut().resource_mut::<Menu>().open(Page::Pause);
        app.update();
        app.world_mut().resource_mut::<Menu>().open(Page::Title);
        app.update();
        app.update();
        let start = app.world().resource::<Journey>().player.feet;
        app.update();
        let next = app.world().resource::<Journey>().player.feet;
        assert_ne!(start, next);
        app.world_mut().resource_mut::<Menu>().open(Page::Options);
        app.update();
        assert_ne!(next, app.world().resource::<Journey>().player.feet);
    }

    #[test]
    fn the_flight_is_smooth_closed_and_never_touches_the_tree() {
        let mut last = path(0.);
        let mut speed = path(0.01) - last;
        for i in 1..=(ROUND as usize * 100 + 50) {
            let at = path(i as f32 * 0.01);
            let v = at - last;
            assert!(v.length() < 0.06, "{i}: {}", v.length());
            assert!((v - speed).length() < 0.004, "{i}");
            // The trunk with its branches is as wide as the crown above.
            let from = at - TREE;
            assert!(from.xz().length() > 1.9 || from.y > 6.5, "{i}: {from}");
            (last, speed) = (at, v);
        }
        assert!(path(0.).distance(path(ROUND)) < 1e-3);
    }

    #[test]
    fn the_performance_ends_with_the_first_page_of_the_game() {
        let mut app = App::new();
        app.init_resource::<Menu>()
            .init_resource::<Journey>()
            .insert_resource(Ready(true))
            .add_systems(Update, perform);
        for _ in 0..600 {
            app.update();
        }
        let game = app.world().resource::<Journey>();
        assert!(game.at_tree() && game.passage.bloomed && !game.player.grounded);
        assert!(app.world().resource::<Menu>().at_title());
        *app.world_mut().resource_mut::<Journey>() = default();
        app.world_mut()
            .resource_mut::<Menu>()
            .open(crate::controls::Page::Playing);
        app.update();
        let game = app.world().resource::<Journey>();
        assert!(!game.passage.island() && !game.awake() && game.tick == 0);
        // Back at the title it starts from the beginning.
        app.world_mut()
            .resource_mut::<Menu>()
            .open(crate::controls::Page::Title);
        app.update();
        assert_eq!(app.world().resource::<Journey>().tick, START);
    }

    #[test]
    fn letters_stay_inside_their_corner() {
        for (i, at) in places().into_iter().enumerate() {
            assert!(at.x - LETTERS[i] > 0. && at.x + LETTERS[i] < SIZE.x, "{i}");
            assert!(at.y > 0.2 && at.y + 2.0 < SIZE.y, "{i}");
        }
    }
}
