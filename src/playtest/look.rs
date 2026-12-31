use super::*;

pub(super) fn run(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    pointer: &mut MouseDriver,
    pad: &mut Gamepad,
    keys: &mut ButtonInput<KeyCode>,
    shoot: &mut dyn FnMut(&str),
) {
    let (_, camera) = pointer.cameras.single().unwrap();
    let forward = camera.forward();
    let mut stick = Vec2::ZERO;
    match r.frame {
        60 => {
            *game = Journey::default();
            menu.open(Page::Playing);
            let slot = pointer.profiles.active;
            pointer.profiles.preferences[slot] = crate::settings::Preferences {
                device: Device::Controller,
                ..default()
            };
            game.player.feet = vec3(0., 0.01, 2.9);
            game.player.previous = game.player.feet;
        }
        110..=148 => stick = Vec2::X,
        181 => {
            assert!(forward.x > 0.79 && forward.z.abs() < 0.09, "{forward:?}");
            assert!(game.player.feet.x.abs() < 0.05);
            shoot("look");
        }
        190..=201 => {
            pad.analog_mut().set(GamepadAxis::LeftStickY, 1.);
        }
        208 => {
            assert!(game.player.feet.x > 0.8, "{:?}", game.player.feet);
            pad.digital_mut().press(GamepadButton::RightThumb);
        }
        266 => {
            assert!(forward.z < -0.78 && forward.x.abs() < 0.05);
            shoot("center");
        }
        280 => {
            *game = Journey::checkpoint(true);
            game.player.feet = crate::garden::at(0., 0.01, 3.);
            game.player.previous = game.player.feet;
        }
        310..=327 => stick = Vec2::Y,
        360 => {
            assert!(forward.y.abs() < 0.18, "{forward:?}");
            shoot("up");
        }
        370..=447 => stick = Vec2::NEG_X,
        480 => {
            assert!(forward.z > 0.95, "{forward:?}");
            shoot("behind");
        }
        490..=528 => stick = Vec2::NEG_Y,
        562 => {
            assert!(forward.y < -0.78 && forward.z > 0.);
            shoot("down");
        }
        580 => {
            game.passage.route = crate::location::Route::Island;
            game.player.feet = crate::portal::LAND;
            game.player.previous = game.player.feet;
        }
        581..=619 => stick = Vec2::Y,
        655 => {
            assert!(forward.z > 0.9);
            shoot("island-reverse");
        }
        670 => {
            *game = Journey::default();
            game.player.feet = vec3(0., 0.01, 0.8);
            game.player.previous = game.player.feet;
        }
        695..=772 => stick = Vec2::X,
        810 => {
            assert!(forward.z > 0.78);
            shoot("room-reverse");
        }
        830 => {
            menu.from_pause = true;
            menu.open(Page::Options);
            menu.cursor = 6;
            pad.digital_mut().press(GamepadButton::DPadLeft);
        }
        834 => {
            assert_eq!(pointer.profiles.prefs().speed_percent(), 75);
            pad.digital_mut().press(GamepadButton::DPadDown);
        }
        839 => pad.digital_mut().press(GamepadButton::South),
        850 => {
            let saved = pointer.profiles.reload().prefs();
            assert!(saved.invert_y && saved.speed_percent() == 75);
            shoot("camera-options");
        }
        860 => {
            menu.open(Page::Playing);
            *game = Journey::default();
            game.player.feet = vec3(0., 0.01, 1.);
            game.player.previous = game.player.feet;
        }
        900..=917 => stick = Vec2::Y,
        950 => {
            assert!((forward.y + 0.80).abs() < 0.04, "{forward:?}");
            menu.open(Page::Options);
            menu.cursor = 6;
            keys.press(KeyCode::ArrowRight);
        }
        954 => keys.press(KeyCode::ArrowDown),
        958 => keys.press(KeyCode::Enter),
        965 => {
            let saved = pointer.profiles.reload().prefs();
            assert!(!saved.invert_y && saved.speed_percent() == 100);
            println!(
                "Look passed: orbit, hold, walk, R3, tilt, reverse, speed and invert via pad and keyboard"
            );
            r.finished = true;
        }
        _ => {}
    }
    pad.analog_mut().set(GamepadAxis::RightStickX, stick.x);
    pad.analog_mut().set(GamepadAxis::RightStickY, stick.y);
}
