use super::*;
use crate::bindings::{Key, Pad};

fn setup() -> App {
    let mut app = App::new();
    app.init_resource::<Profiles>()
        .init_resource::<Menu>()
        .init_resource::<Actions>()
        .init_resource::<Journey>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<MouseInput>()
        .add_systems(PreUpdate, read_input);
    let mut menu = app.world_mut().resource_mut::<Menu>();
    menu.open(Page::Options);
    menu.cursor = 10;
    app
}
fn key(app: &mut App, code: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(code);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
}
fn map(app: &App) -> Bindings {
    app.world().resource::<Profiles>().prefs().bindings
}

#[test]
fn keyboard_capture_swap_cancel_reset_and_profile_isolation() {
    use KeyCode::*;
    let mut app = setup();
    for code in [Enter, Enter, Enter, KeyJ] {
        key(&mut app, code);
    }
    assert_eq!(map(&app).key(Action::Jump), Key::J);
    assert!(keyboard_from(&app, KeyJ).jump);
    assert!(!keyboard_from(&app, Space).jump);
    for code in [Enter, KeyW, Escape] {
        key(&mut app, code);
    }
    assert_eq!(map(&app).key(Action::Jump), Key::J);
    for code in [Enter, KeyW, ArrowDown, Enter] {
        key(&mut app, code);
    }
    assert_eq!(map(&app).key(Action::Jump), Key::W);
    assert_eq!(keyboard_from(&app, KeyJ).axis, Vec2::NEG_Y);
    assert!(
        app.world().resource::<Profiles>().preferences[1]
            .bindings
            .is_default()
    );
    for code in [ArrowUp, ArrowUp, Enter, ArrowDown, Enter] {
        key(&mut app, code);
    }
    assert!(map(&app).is_default());
}
fn keyboard_from(app: &App, k: KeyCode) -> Buttons {
    let mut input = ButtonInput::default();
    input.press(k);
    keyboard(&input, map(app))
}

#[test]
fn controller_only_swap_pause_disconnect_reconnect_and_reset() {
    use GamepadButton::*;
    let mut app = setup();
    let mut id = app.world_mut().spawn(Gamepad::default()).id();
    let press = |app: &mut App, id: Entity, b| {
        app.world_mut()
            .get_mut::<Gamepad>(id)
            .unwrap()
            .digital_mut()
            .press(b);
        app.update();
        app.world_mut()
            .get_mut::<Gamepad>(id)
            .unwrap()
            .digital_mut()
            .reset_all();
        app.update();
    };
    for b in [South, DPadUp, DPadUp, South, South, East, DPadDown, South] {
        press(&mut app, id, b);
    }
    assert_eq!(map(&app).button(Action::Jump), Pad::Circle);
    assert_eq!(map(&app).button(Action::Stomp), Pad::Cross);
    for b in [East, East, East, South, East] {
        press(&mut app, id, b);
    }
    assert!(app.world().resource::<Actions>().jump.is_some());
    app.world_mut().despawn(id);
    app.update();
    assert_eq!(app.world().resource::<Menu>().page, Page::Pause);
    assert!(app.world().resource::<Actions>().jump.is_none());
    id = app.world_mut().spawn(Gamepad::default()).id();
    for b in [South, East] {
        press(&mut app, id, b);
    }
    assert!(app.world().resource::<Actions>().jump.is_some());
    press(&mut app, id, Start);
    assert_eq!(app.world().resource::<Menu>().page, Page::Pause);
    for b in [
        DPadDown, South, DPadUp, DPadUp, South, DPadUp, DPadUp, South, DPadUp, DPadUp, South,
        DPadDown, South,
    ] {
        press(&mut app, id, b);
    }
    assert!(map(&app).is_default());
}

// The first pad remains the menu owner until removed. A second connected
// pad must not silently take over a held action on the disconnect frame.
#[test]
fn replacing_a_controller_still_requires_resume_and_preserves_keyboard_fallback() {
    let mut app = setup();
    let world = app.world_mut();
    world.resource_mut::<Menu>().open(Page::Playing);
    let mut prefs = world.resource_mut::<Profiles>();
    prefs.preferences[0].device = Device::Controller;
    prefs.preferences[0].bindings.keys[0] = Key::J;
    prefs.preferences[0].bindings.pad.swap(0, 7);
    let mut pad = Gamepad::default();
    pad.digital_mut().press(GamepadButton::RightThumb);
    pad.digital_mut().press(GamepadButton::West);
    let first = world.spawn(pad).id();
    app.update();
    let actions = app.world().resource::<Actions>();
    assert!(actions.jump.is_some() && actions.charge && actions.glide);
    let world = app.world_mut();
    let mut spare = Gamepad::default();
    spare.digital_mut().press(GamepadButton::South);
    let second = world.spawn(spare).id();
    world.despawn(first);
    app.update();
    let actions = app.world().resource::<Actions>();
    assert!(actions.jump.is_none() && !actions.glide && !actions.place && !actions.charge);
    assert_eq!(app.world().resource::<Menu>().page, Page::Pause);
    app.world_mut()
        .get_mut::<Gamepad>(second)
        .unwrap()
        .digital_mut()
        .reset_all();
    app.update();
    assert_eq!(app.world().resource::<Menu>().page, Page::Pause);
    app.world_mut().despawn(second);
    app.update();
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::KeyJ);
    assert!(app.world().resource::<Actions>().jump.is_some());
    let profiles = app.world().resource::<Profiles>();
    assert_eq!(profiles.prefs().device, Device::Controller);
    assert_eq!(
        app.world().resource::<Menu>().device(profiles),
        Device::Keyboard
    );
}

#[test]
fn every_button_maps_to_the_same_action_after_rotation() {
    use crate::bindings::{BUTTONS, KEYS};
    fn check(action: Action, b: Buttons) {
        assert!(
            match action {
                Action::Jump => b.jump && b.glide,
                Action::Use => b.use_it && b.embrace,
                Action::Place => b.place && b.charge,
                Action::Stomp => b.slam,
                Action::Previous => b.cycle == -1,
                Action::Next => b.cycle == 1,
                Action::Pause => b.pause,
                Action::Center => b.center,
                Action::Restart => b.restart,
                Action::Left => b.axis == Vec2::NEG_X,
                Action::Right => b.axis == Vec2::X,
                Action::Forward => b.axis == Vec2::NEG_Y,
                Action::Backward => b.axis == Vec2::Y,
            },
            "{action:?}"
        );
    }
    let mut map = Bindings::default();
    map.keys.rotate_left(1);
    map.pad.rotate_right(1);
    for (a, k) in KEYS.into_iter().zip(map.keys) {
        let mut keys = ButtonInput::default();
        keys.press(k.code());
        check(a, keyboard(&keys, map));
    }
    for (a, b) in BUTTONS.into_iter().zip(map.pad) {
        let mut pad = Gamepad::default();
        pad.digital_mut().press(b.code());
        check(a, gamepad(&pad, map));
    }
}
