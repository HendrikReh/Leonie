//! Run the production adapters and fixed clock against a disposable campaign.
use super::*;
use crate::{
    controls::{MouseInput, read_companion, read_input},
    intent::{Actor, CompanionInput, Intent, Orders, Pilot},
};
use std::fs;

fn tick(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}
fn game(app: &App) -> &Journey {
    app.world().resource::<Journey>()
}

#[test]
fn ina_handoff_resumes_ai_without_leaking_actions_or_writing_another_campaign() {
    let dir = std::env::temp_dir().join(format!("leonie-handoff-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut app = headless(Route::Opening, SEED);
    app.insert_resource(Profiles::fixture(dir.join("settings.json")))
        .insert_resource(Journey::checkpoint(true))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            10,
        )))
        .init_resource::<MouseInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(PreUpdate, (read_input, read_companion).chain());
    let saved = |app: &App| {
        let p = app.world().resource::<Profiles>();
        assert!(p.reload().resume().awake());
        ["global", "p01", "p02"]
            .map(|id| fs::read(dir.join("Profiles-v2").join(id).join("current.json")).unwrap())
    };
    tick(&mut app, 20);
    assert!(matches!(
        app.world().resource::<Orders>().ina,
        Intent::Automatic
    ));
    let before = saved(&app);
    let at = game(&app).heart.companion;
    let feet = game(&app).player.feet;
    let mut pad = Gamepad::default();
    for button in [
        GamepadButton::DPadRight,
        GamepadButton::Start,
        GamepadButton::South,
        GamepadButton::West,
        GamepadButton::North,
    ] {
        pad.digital_mut().press(button);
    }
    pad.analog_mut().set(GamepadAxis::RightStickX, 1.);
    let id = app.world_mut().spawn((pad, Pilot(Actor::Ina))).id();
    tick(&mut app, 25);
    assert!(matches!(
        app.world().resource::<Orders>().ina,
        Intent::Directed(_)
    ));
    assert!(game(&app).heart.companion.x > at.x + 1.);
    assert_eq!(game(&app).player.feet, feet);
    assert_eq!(game(&app).look.bearing(), 0.);
    assert!(game(&app).heart.pulse.is_none());
    assert_eq!(app.world().resource::<Menu>().page, Page::Playing);
    tick(&mut app, 80);
    assert!(game(&app).heart.companion.xz().distance(feet.xz()) <= 4.001);
    app.world_mut().resource_mut::<Menu>().open(Page::Pause);
    let paused = game(&app).heart.companion;
    app.world_mut().despawn(id);
    tick(&mut app, 3);
    assert_eq!(game(&app).heart.companion, paused);
    assert!(app.world().resource::<CompanionInput>().0.is_none());
    app.world_mut().resource_mut::<Menu>().open(Page::Playing);
    tick(&mut app, 65);
    assert!(matches!(
        app.world().resource::<Orders>().ina,
        Intent::Automatic
    ));
    assert!(game(&app).heart.companion.distance(at) < 0.02);
    // A portal-scale separation reunites even with a pad still assigned.
    app.world_mut().resource_mut::<Journey>().heart.companion += Vec3::X * 20.;
    let id = app
        .world_mut()
        .spawn((Gamepad::default(), Pilot(Actor::Ina)))
        .id();
    tick(&mut app, 1);
    assert!(game(&app).heart.companion.distance(at) < 0.02);
    app.world_mut().despawn(id);
    tick(&mut app, 1);
    assert!(matches!(
        app.world().resource::<Orders>().ina,
        Intent::Automatic
    ));
    assert_eq!(before, saved(&app));
    app.insert_resource(Journey::checkpoint(false));
    app.world_mut()
        .spawn((Gamepad::default(), Pilot(Actor::Ina)));
    tick(&mut app, 1);
    assert!(matches!(
        app.world().resource::<Orders>().ina,
        Intent::Automatic
    ));
    assert!(!game(&app).awake());
    drop(app);
    fs::remove_dir_all(dir).unwrap();
}
