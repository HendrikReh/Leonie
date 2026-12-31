//! Only this adapter knows about the input latch, profile storage and Avian.
use super::*;
use crate::intent::{Actor, CompanionInput, Orders};
use crate::portal::DustCollected;

pub(crate) struct Movement;
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Phase {
    Input,
    Action,
    Companion,
    Progress,
    Capture,
}
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Post {
    Observe,
    Solids,
}

fn playing(menu: Res<Menu>, game: Res<Journey>) -> bool {
    menu.page == Page::Playing && !game.access.hold
}

impl Plugin for Movement {
    fn build(&self, app: &mut App) {
        use Phase::*;
        app.init_resource::<Orders>()
            .init_resource::<CompanionInput>()
            .add_message::<DustCollected>()
            .configure_sets(
                FixedUpdate,
                (Input, Action, Companion, Progress, Capture).chain(),
            )
            .configure_sets(
                FixedPostUpdate,
                (Post::Observe, Post::Solids)
                    .chain()
                    .before(PhysicsSystems::First),
            )
            .add_systems(
                FixedUpdate,
                (
                    latch.in_set(Input),
                    simulate.in_set(Action),
                    companion.in_set(Companion),
                    progress.in_set(Progress),
                    capture.in_set(Capture),
                )
                    .run_if(playing),
            );
    }
}

/// Held values survive catch-up ticks. Each edge belongs to one fixed step.
fn latch(
    mut input: ResMut<Actions>,
    mut companion: ResMut<CompanionInput>,
    mut tick: ResMut<Orders>,
) {
    tick.set(Actor::Leonie, Some(&mut input));
    tick.set(Actor::Ina, companion.0.as_mut());
}

fn simulate(
    mut game: ResMut<Journey>,
    input: Res<Orders>,
    profiles: Res<Profiles>,
    mover: MoveAndSlide,
    time: Res<Time<Fixed>>,
    mut shape: Local<Option<Collider>>,
) {
    step(
        &mut game,
        &input.leonie,
        profiles.aids(),
        time.delta_secs(),
        |feet, v| {
            let capsule = shape.get_or_insert_with(|| Collider::capsule(RADIUS, 0.73));
            let mut grounded = false;
            let result = mover.move_and_slide(
                capsule,
                feet + CENTER,
                Quat::IDENTITY,
                v,
                time.delta(),
                &MoveAndSlideConfig::default(),
                &SpatialQueryFilter::default(),
                |hit| {
                    if hit.normal.y > 0.7 {
                        grounded = true;
                    }
                    MoveAndSlideHitResponse::Accept
                },
            );

            (result.position - CENTER, grounded)
        },
    );
}

fn companion(mut game: ResMut<Journey>, input: Res<Orders>) {
    game.finish_tick(&input.ina, input.leonie.charge);
}

fn progress(mut game: ResMut<Journey>, mut events: MessageWriter<DustCollected>) {
    if let Some(reward) = game.collect_dust() {
        events.write(reward);
    }
}

fn capture(
    mut game: ResMut<Journey>,
    mut profiles: ResMut<Profiles>,
    mut rewards: MessageReader<DustCollected>,
) {
    // During flight only dust can change garden progress. Snapshot all bits
    // together, including prior achievements, after the synchronous award.
    let picked_up = rewards.read().count() > 0;

    if game.bricks.dirty {
        profiles.remember_bricks(&game);
        game.bricks.dirty = false;
    }
    if game.playground.sand.dirty {
        profiles.remember_sand(&game);
        game.playground.sand.dirty = false;
    }
    // Reveals are visible immediately, but only the final tick commits them.
    if game.in_tunnel() && !picked_up {
        return;
    }
    if game.awake() {
        profiles.remember_garden(
            game.magic.hearts,
            game.lumies.saved,
            &game.checkpoint_passage(),
        );
    } else if game.garden.complete(game.tick) {
        profiles.remember(crate::settings::Progress::Stone);
    }
}
