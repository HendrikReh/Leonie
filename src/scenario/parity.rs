//! Same semantic outcome from all three device adapters and the real fixed schedule.
use super::*;
use crate::{
    actions::{Action, Cycle},
    controls::{Click, MouseInput},
    movement::{Interaction, TENT},
    play::Toy,
    playground::Play,
    settings::Device,
};

fn press(app: &mut App, device: Device, action: Action) {
    let (key, button) = match action {
        Action::Use => (KeyCode::KeyE, GamepadButton::North),
        Action::Next => (KeyCode::KeyR, GamepadButton::RightTrigger),
        Action::Place => (KeyCode::KeyF, GamepadButton::West),
        Action::Stomp => (KeyCode::KeyC, GamepadButton::East),
        _ => unreachable!(),
    };
    let world = app.world_mut();
    let game = world.resource::<Journey>();
    let available = game.available();
    assert!(
        crate::ui::mouse_actions(game, &available)
            .iter()
            .any(|(target, _)| *target == Click::Do(action)),
        "missing {action:?} in {available:?}"
    );
    match device {
        Device::Keyboard => {
            world.resource_mut::<ButtonInput<KeyCode>>().press(key);
        }
        Device::Controller => {
            let mut pad = Gamepad::default();
            pad.digital_mut().press(button);
            if let Some(mut existing) = world.query::<&mut Gamepad>().iter_mut(world).next() {
                existing.digital_mut().press(button);
            } else {
                world.spawn(pad);
            }
        }
        Device::Mouse => world.resource_mut::<MouseInput>().tap(action),
        _ => unreachable!(),
    }
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        10,
    )));
    app.update();
    assert_eq!(app.world().resource::<Menu>().page, Page::Playing);
}

#[test]
fn targets_and_outcomes_do_not_depend_on_device_or_tips() {
    for device in [Device::Keyboard, Device::Mouse, Device::Controller] {
        for awake in [false, true] {
            for tips in [false, true] {
                let mut app = headless(Route::Opening, SEED);
                app.init_resource::<MouseInput>()
                    .init_resource::<ButtonInput<KeyCode>>()
                    .add_systems(PreUpdate, controls::read_input);
                let mut profiles = app.world_mut().resource_mut::<Profiles>();
                profiles.preferences[0].device = device;
                profiles.preferences[0].tips = tips;
                for (i, (feet, action)) in [
                    (TENT, Action::Next),
                    (TENT, Action::Use),
                    (vec3(5.72, 0.01, 3.12), Action::Use),
                    (garden::at(14.1, 0.01, 3.05), Action::Use),
                    (garden::at(18.9, 1., 3.6), Action::Stomp),
                    (TENT, Action::Place),
                ]
                .into_iter()
                .enumerate()
                {
                    let mut game = if awake {
                        Journey::checkpoint(true)
                    } else {
                        Journey::default()
                    };
                    game.player.feet = feet;
                    game.player.previous = feet;
                    game.player.grounded = action != Action::Stomp;
                    if action == Action::Place {
                        game.friends.pickup(Toy::Cat);
                    }
                    let before = game.available();
                    if i < 2 {
                        assert_eq!(before.cycle, Some(Cycle::Friends));
                        assert_eq!(voice::Line::hint(&game), Some(voice::Line::Choose));
                    }
                    app.insert_resource(game);
                    // Reset synthetic device state between independent fixtures.
                    let world = app.world_mut();
                    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
                    for mut pad in world.query::<&mut Gamepad>().iter_mut(world) {
                        pad.digital_mut().reset_all();
                    }
                    press(&mut app, device, action);
                    let game = app.world().resource::<Journey>();
                    match i {
                        0 => assert_ne!(game.interaction(), before.primary),
                        1 => assert_eq!(game.friends.held.map(Interaction::Pickup), before.primary),
                        2 => {
                            assert_eq!(before.primary, Some(Interaction::Chest));
                            assert!(game.bricks.carried.is_some());
                        }
                        3 => assert_eq!(game.play_ride().map(|r| r.kind), Some(Play::Swing(0))),
                        4 => assert!(game.magic.slamming),
                        _ => assert!(game.friends.held.is_none()),
                    }
                }
            }
        }
    }
}

#[test]
fn nearby_toy_precedes_chest_and_sand_marker_disambiguates() {
    let mut game = Journey::default();
    game.player.feet = vec3(5.72, 0.01, 3.12);
    game.friends.placed[Toy::Cat as usize] = Some(game.player.feet);
    assert!(game.at_chest());
    assert_eq!(
        game.available().primary,
        Some(Interaction::Pickup(Toy::Cat))
    );
    game.player.feet = playground::SAND + vec3(0., playground::SAND_TOP + 0.01, 0.02);
    game.play_along();
    let spot = game.playground.sand.spot.unwrap();
    let marked = playground::SAND + vec3(spot.x, 0.15, spot.y);
    game.friends.placed[Toy::Cat as usize] = Some(marked);
    assert_eq!(
        game.available().primary,
        Some(Interaction::Pickup(Toy::Cat))
    );
    game.friends.placed[Toy::Bird as usize] = Some(game.player.feet);
    assert_eq!(game.friends.choice(game.player.feet), Some(Toy::Bird));
    assert_eq!(
        game.available().primary,
        Some(Interaction::Pickup(Toy::Cat))
    );
    assert_eq!(game.available().cycle, None);
    game.friends.placed[Toy::Bunny as usize] = Some(marked + Vec3::X * 0.36);
    assert_eq!(game.available().cycle, Some(Cycle::Friends));
    game.cycle_target(Cycle::Friends, 1);
    assert_eq!(
        game.available().primary,
        Some(Interaction::Pickup(Toy::Bunny))
    );
    game.cycle_target(Cycle::Friends, -1);
    assert_eq!(
        game.available().primary,
        Some(Interaction::Pickup(Toy::Cat))
    );
    game.friends.placed[Toy::Bunny as usize] = None;
    game.friends.placed[Toy::Cat as usize] = Some(marked + Vec3::X * 0.8);
    assert_eq!(game.available().primary, Some(Interaction::Play(Play::Dig)));
    assert_eq!(game.available().cycle, Some(Cycle::Sand));
}

#[test]
fn bath_and_washing_do_not_depend_on_device() {
    use crate::wash::Stay;
    let places = [
        (vec3(2.6, 0.01, 6.1), Interaction::Tub),
        (vec3(1.4, 0.01, 5.78), Interaction::Sit(1)),
        (vec3(4.8, 0.01, 6.75), Interaction::Hands(1)),
        (vec3(5.5, 0.01, 5.2), Interaction::Shower),
    ];
    for device in [Device::Keyboard, Device::Mouse, Device::Controller] {
        for (feet, action) in places {
            let mut app = headless(Route::Opening, SEED);
            app.init_resource::<MouseInput>()
                .init_resource::<ButtonInput<KeyCode>>()
                .add_systems(PreUpdate, controls::read_input);
            app.world_mut().resource_mut::<Profiles>().preferences[0].device = device;
            let mut game = Journey::default();
            game.player.feet = feet;
            game.player.previous = feet;
            // A friend comes along, except when both hands are needed.
            let friend = matches!(action, Interaction::Tub | Interaction::Sit(_));
            if friend {
                game.friends.pickup(Toy::Cat);
            }
            assert_eq!(game.available().primary, Some(action));
            app.insert_resource(game);
            press(&mut app, device, Action::Use);
            let release = |app: &mut App, ticks: u32| {
                for _ in 0..ticks {
                    let world = app.world_mut();
                    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
                    *world.resource_mut::<MouseInput>() = default();
                    for mut pad in world.query::<&mut Gamepad>().iter_mut(world) {
                        pad.digital_mut().reset_all();
                    }
                    app.update();
                }
            };
            if action == Interaction::Shower {
                assert!(app.world().resource::<Journey>().wash.rain.is_some());
                continue;
            }
            release(&mut app, 80);
            let game = app.world().resource::<Journey>();
            match action {
                Interaction::Tub => assert!(game.in_foam()),
                Interaction::Sit(i) => assert_eq!(game.staying(), Some(Stay::Loo(i))),
                _ => assert_eq!(game.staying(), Some(Stay::Basin(1))),
            }
            // Nobody puts a friend down or stomps in there.
            let available = game.available();
            assert!(game.occupied() && available.secondary.is_none() && !available.stomp);
            assert_eq!(game.friends.held.is_some(), friend);
            press(&mut app, device, Action::Use);
            release(&mut app, 80);
            assert!(!app.world().resource::<Journey>().occupied(), "{action:?}");
        }
    }
}

/// On the ground Circle pauses. That also holds while the tub, a toilet or a basin
/// carries her through the air.
#[test]
fn circle_pauses_on_the_way_into_the_tub_and_onto_a_seat() {
    for (feet, action) in [
        (vec3(2.6, 0.01, 6.1), Interaction::Tub),
        (vec3(1.4, 0.01, 5.78), Interaction::Sit(1)),
        (vec3(4.8, 0.01, 6.75), Interaction::Hands(1)),
    ] {
        let mut app = headless(Route::Opening, SEED);
        app.init_resource::<MouseInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(PreUpdate, controls::read_input);
        app.world_mut().resource_mut::<Profiles>().preferences[0].device = Device::Controller;
        let mut game = Journey::default();
        game.player.feet = feet;
        game.player.previous = feet;
        assert_eq!(game.available().primary, Some(action));
        app.insert_resource(game);
        press(&mut app, Device::Controller, Action::Use);
        let hop = |app: &mut App, button: Option<GamepadButton>| {
            let world = app.world_mut();
            for mut pad in world.query::<&mut Gamepad>().iter_mut(world) {
                pad.digital_mut().reset_all();
                if let Some(button) = button {
                    pad.digital_mut().press(button);
                }
            }
            app.update();
        };
        for _ in 0..10 {
            hop(&mut app, None);
        }
        let game = app.world().resource::<Journey>();
        assert!(game.occupied() && !game.player.grounded, "{action:?}");
        assert!(!game.available().stomp);
        hop(&mut app, Some(GamepadButton::East));
        assert_eq!(
            app.world().resource::<Menu>().page,
            Page::Pause,
            "{action:?}"
        );
    }
}
