//! Synthetic, device-free scenarios using the same fixed schedules as play.
use super::*;
use crate::{controls::Page, glade, portal};
use avian3d::prelude::{Collider, RigidBody};
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
enum Route {
    Opening,
    Garden,
    Flight,
    Clearing,
}

impl Route {
    fn fixture(self) -> Journey {
        match self {
            Self::Opening => Journey::default(),
            Self::Garden => Journey::checkpoint(false),
            Self::Flight => {
                let mut game = Journey::checkpoint(true);
                game.lumies.rescue(crate::lumies::Lumie::Fips, game.tick);
                game.tick += 700;
                game.player.feet = portal::ARCH + Vec3::Z * 0.23;
                game.player.previous = game.player.feet;
                game.try_portal(Vec2::NEG_Y);
                game
            }
            Self::Clearing => {
                let mut game = Journey::checkpoint(true);
                game.passage.bloomed = true;
                game.passage.luna = true;
                game.passage.home = true;
                game.passage.gate = true;
                game.lumies.saved = 7;
                game.stage_glade(glade::HILL + vec3(-0.25, 0.01, 3.));
                game
            }
        }
    }

    fn length(self) -> u64 {
        match self {
            Self::Opening => 200,
            Self::Garden => 100,
            Self::Flight => 1700,
            Self::Clearing => 400,
        }
    }
}

#[derive(Resource)]
struct Run {
    route: Route,
    seed: u32,
    steering: Vec2,
    samples: Vec<Sample>,
    rewards: Vec<portal::DustCollected>,
}

fn inject(mut run: ResMut<Run>, game: Res<Journey>, mut input: ResMut<Actions>) {
    *input = default();
    let n = run.samples.len() as u64;
    match run.route {
        Route::Opening => {
            if n == 4 || n == 96 {
                input.jump = Some(game.tick);
            }
            // Small stick corrections from a counter-based seed. No frame or OS state.
            let bits = run.seed.wrapping_add(n as u32).wrapping_mul(2654435761);
            input.direction.x = ((bits >> 24) as f32 - 128.) / 512.;
        }
        Route::Garden => input.interact = n == 0,
        Route::Flight => {
            let t = n + 1;
            if (portal::FLY..portal::DESCEND).contains(&t) {
                let i = (((t - portal::FLY) + 15) / 102).saturating_sub(1).min(7) as usize;
                input.direction =
                    ((portal::DUST[i] - run.steering) * vec2(1., -1.) / 0.041).clamp_length_max(1.);
                run.steering += input.direction * vec2(1., -1.) * 0.041;
            }
        }
        Route::Clearing => input.direction = Vec2::NEG_Y,
    }
}

#[derive(Debug, PartialEq, Default)]
struct Sample {
    tick: u64,
    feet: IVec3,
    companion: IVec3,
    vertical: i32,
    grounded: bool,
    scene: Option<u64>,
    listening: Option<u64>,
    dust: u8,
    saved: crate::portal::IslandSave,
    progress: crate::settings::Progress,
}

fn sample(
    mut messages: MessageReader<portal::DustCollected>,
    mut run: ResMut<Run>,
    game: Res<Journey>,
    profiles: Res<Profiles>,
) {
    run.rewards.extend(messages.read().copied());
    let mm = |v: Vec3| (v * 1000.).round().as_ivec3();
    let mut saved = profiles.islands[0];
    // R2 recorded the live bear reveal as completed immediately. Compare that
    // visual state against the original trace and check the new save fence too.
    if game.listening().is_some() {
        assert!(!saved.bear, "unfinished first encounter persisted");
        saved.bear = game.passage.bear;
    }
    run.samples.push(Sample {
        tick: game.tick,
        feet: mm(game.player.feet),
        companion: mm(game.heart.companion),
        vertical: (game.player.vertical_speed() * 1000.).round() as i32,
        grounded: game.player.grounded,
        scene: game.scene(),
        listening: game.listening(),
        dust: game.passage.dust,
        saved,
        progress: profiles.progress[0],
    });
}

/// Check the actual fixed observers before the next tick in the same frame.
fn verify_flashes(world: &World) {
    let run = world.resource::<Run>();
    let tick = run.samples.last().unwrap().tick;
    let expected: Vec<_> = run
        .rewards
        .iter()
        .copied()
        .filter(|e| e.tick == tick)
        .collect();
    let flashes = world
        .resource::<motes::Bursts>()
        .at(tick)
        .collect::<Vec<_>>();
    assert_eq!(flashes, expected, "effects at tick {tick}");
}

fn headless(route: Route, seed: u32) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        AssetPlugin::default(),
        PhysicsPlugins::default(),
        movement::Movement,
        sound::Listening,
        motes::Flashes,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Profiles>()
    .init_resource::<Actions>()
    .init_resource::<Menu>()
    .insert_resource(route.fixture())
    .insert_resource(Run {
        route,
        seed,
        steering: Vec2::ZERO,
        samples: vec![],
        rewards: vec![],
    })
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
    .add_plugins(crate::clock::Clocks)
    .add_systems(FixedLast, (sample, verify_flashes).chain());
    app.world_mut().resource_mut::<Menu>().open(Page::Playing);
    for (at, size, turn) in crate::room::loft().into_iter().chain([(
        Vec3::NEG_Y * 0.5,
        vec3(40., 1., 40.),
        Quat::IDENTITY,
    )]) {
        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(size.x, size.y, size.z),
            Transform::from_translation(at).with_rotation(turn),
        ));
    }
    app.finish();
    app.cleanup();
    app.update();
    app
}

// Production drains the audio queue once per frame. A pickup early in a
// catch-up frame must still be audible after all subsequent ticks.
fn replay(route: Route, seed: u32, hz: u64) -> Vec<Sample> {
    let mut app = headless(route, seed);
    app.add_systems(FixedFirst, inject);
    let mut delivered = 0;
    let mut elapsed = Duration::ZERO;
    for frame in 1..=route.length() * hz / 100 {
        if frame == hz / 2 || frame == hz * 21 / 4 {
            check_pause(&mut app);
        }
        let now = Duration::from_nanos(frame * 1_000_000_000 / hz);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(now - elapsed));
        app.update();
        let count = sound::take_dust_cues(app.world_mut());
        let total = app.world().resource::<Run>().rewards.len();
        assert_eq!(
            count,
            total - delivered,
            "{route:?} audio at {hz} Hz, frame {frame}"
        );
        delivered = total;
        elapsed = now;
    }
    let run = app.world_mut().remove_resource::<Run>().unwrap();
    verify_rewards(route, &run.samples, &run.rewards).unwrap();
    let trace = run.samples;
    assert_eq!(trace.len() as u64, route.length(), "{route:?} at {hz} Hz");
    trace
}

const ROUTES: [Route; 4] = [
    Route::Opening,
    Route::Garden,
    Route::Flight,
    Route::Clearing,
];
const SEED: u32 = 731;

impl Route {
    fn reference(self) -> &'static str {
        match self {
            Route::Opening => include_str!("../tests/fixtures/r3/opening.txt"),
            Route::Garden => include_str!("../tests/fixtures/r3/garden.txt"),
            Route::Flight => include_str!("../tests/fixtures/r3/flight.txt"),
            Route::Clearing => include_str!("../tests/fixtures/r3/clearing.txt"),
        }
    }
}

impl Sample {
    fn row(&self) -> String {
        let age = |t: Option<u64>| t.map_or_else(|| "-".to_owned(), |t| t.to_string());
        let [x, y, z] = self.feet.to_array();
        let [a, b, c] = self.companion.to_array();
        let p = self.saved;
        format!(
            "{} {x} {y} {z} {a} {b} {c} {} {} {} {} {} {} {} {} {} {} {} {} {:?}",
            self.tick,
            self.vertical,
            u8::from(self.grounded),
            age(self.scene),
            age(self.listening),
            self.dust,
            u8::from(p.here),
            p.dust,
            u8::from(p.bloomed),
            u8::from(p.luna),
            u8::from(p.home),
            u8::from(p.gate),
            u8::from(p.bear),
            self.progress
        )
    }
}

#[test]
fn same_inputs_match_r2_tick_for_tick() {
    for route in ROUTES {
        for hz in [30, 60, 120, 60] {
            let actual = replay(route, SEED, hz);
            let mut rows = route.reference().lines();
            for s in &actual {
                assert_eq!(
                    Some(s.row().as_str()),
                    rows.next(),
                    "{route:?} at {hz} Hz, seed {SEED}, tick {}: {s:?}",
                    s.tick
                );
            }
            assert!(rows.next().is_none(), "{route:?} trace stopped early");
        }
    }
}

fn check_pause(app: &mut App) {
    fn state(world: &World) -> (usize, u64, Vec3, Vec3, Option<u64>, Option<u64>, f32) {
        let game = world.resource::<Journey>();
        (
            world.resource::<Run>().samples.len(),
            game.tick,
            game.player.feet,
            game.heart.companion,
            game.scene(),
            game.listening(),
            world.resource::<crate::clock::Frame>().fraction(),
        )
    }
    let before = state(app.world());
    let start = app.world().resource::<Time<Real>>().elapsed();
    for page in [Page::Pause, Page::Options, Page::Playing] {
        let mut menu = app.world_mut().resource_mut::<Menu>();
        menu.from_pause = true;
        menu.open(page);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            137,
        )));
        app.update();
        assert_eq!(sound::take_dust_cues(app.world_mut()), 0);
        assert_eq!(state(app.world()), before, "pause boundary {page:?}");
        assert_eq!(
            app.world().resource::<crate::clock::Frame>().delta_secs(),
            0.
        );
    }
    assert!(app.world().resource::<Time<Real>>().elapsed() > start);
}

fn verify_rewards(
    route: Route,
    samples: &[Sample],
    rewards: &[portal::DustCollected],
) -> Result<(), String> {
    let mut dust = 0u8;
    let mut events = rewards.iter().peekable();
    for sample in samples {
        while let Some(event) = events.next_if(|e| e.tick == sample.tick) {
            let bit = 1u8 << event.index;
            if dust & bit != 0 {
                return Err(format!(
                    "{route:?} tick {} duplicate dust {}",
                    sample.tick, event.index
                ));
            }
            dust |= bit;
            if event.total != dust.count_ones() {
                return Err(format!("{route:?} tick {} reward order", sample.tick));
            }
        }
        if sample.dust != dust || sample.saved.dust != dust {
            return Err(format!(
                "{route:?} tick {} live or saved reward mismatch",
                sample.tick
            ));
        }
    }
    if let Some(extra) = events.next() {
        return Err(format!("{route:?} unexpected {extra:?}"));
    }
    Ok(())
}

#[test]
fn duplicate_reward_reports_route_tick_and_index() {
    let first = portal::DustCollected {
        tick: 1519,
        index: 0,
        total: 1,
    };
    let mut sample = Sample {
        tick: first.tick,
        dust: 1,
        ..default()
    };
    sample.saved.dust = 1;
    let samples = [sample];
    assert_eq!(verify_rewards(Route::Flight, &samples, &[first]), Ok(()));
    let failure = verify_rewards(Route::Flight, &samples, &[first, first]).unwrap_err();
    assert_eq!(failure, "Flight tick 1519 duplicate dust 0");
}

#[test]
fn catch_up_consumes_edges_once_and_keeps_holds() {
    let mut live = Actions {
        direction: Vec2::X,
        look: Vec2::Y,
        center: true,
        jump: Some(12),
        glide: true,
        slam: true,
        embrace: true,
        charge: true,
        interact: true,
        cycle: -1,
        place: true,
    };
    for tick in 0..4 {
        let input = live.take_tick();
        assert_eq!((input.direction, input.look), (Vec2::X, Vec2::Y));
        assert!(input.glide && input.embrace && input.charge);
        assert_eq!(
            [input.center, input.slam, input.interact, input.place],
            [tick == 0; 4]
        );
        assert_eq!(input.jump, (tick == 0).then_some(12));
        assert_eq!(input.cycle, if tick == 0 { -1 } else { 0 });
    }
}

#[test]
fn press_survives_empty_frame_then_launches_only_once() {
    let mut app = headless(Route::Opening, SEED);
    let frame = |app: &mut App, millis| {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            millis,
        )));
        app.update();
    };
    frame(&mut app, 40);
    let game = app.world().resource::<Journey>();
    assert_eq!(game.tick, 4);
    assert!(game.player.grounded);
    let start = game.player.feet;
    // Inject once into the real Actions resource. No FixedFirst script runs here.
    let mut live = app.world_mut().resource_mut::<Actions>();
    live.jump = Some(4);
    live.direction = Vec2::X;
    frame(&mut app, 5);
    assert_eq!(app.world().resource::<Journey>().tick, 4);
    assert_eq!(app.world().resource::<Actions>().jump, Some(4));
    frame(&mut app, 35);
    let world = app.world();
    assert_eq!(world.resource::<Actions>().jump, None);
    let samples = &world.resource::<Run>().samples[4..];
    assert_eq!(samples.len(), 4);
    assert!(samples.iter().all(|s| !s.grounded && s.vertical > 0));
    // Four walking ticks at 5 m/s, including the launch.
    let game = world.resource::<Journey>();
    assert!((game.player.feet.x - start.x - 0.20).abs() < 0.001);
    // A replayed press in mid-air would queue another jump for landing.
    assert!(
        !app.world_mut()
            .resource_mut::<Journey>()
            .player
            .jumps
            .land(8, default())
    );
}

mod handoff;
mod parity;
mod story;
