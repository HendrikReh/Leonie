//! Release smoke test. Inject inputs into the app only, never the OS.
//! Exercise the real controller mapping, physics, menu, animation and renderer.
use crate::{
    Journey, Menu,
    controls::{Click, MouseInput, Page},
    movement::{Goal, Interaction},
    play::{CAT_HOME, Toy},
    settings::{Device, Loudness, Profiles},
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    ui::UiGlobalTransform,
};

mod assertions;
mod awakening;
mod building;
mod capture;
mod climb;
mod fixtures;
mod flight;
mod gallery;
mod games;
mod garden;
mod home;
mod input;
mod inspection;
mod look;
mod magic;
mod mouse;
mod opening;
mod owl;
mod playground;
mod remap;
mod rescues;
mod slide;
mod start;
mod toys;

pub(crate) use assertions::check_hug;
use capture::{CaptureTarget, capture};
pub(crate) use capture::{clip, prepare_capture};
use climb::climb_route;
pub(crate) use gallery::gallery;
use games::games_route;
use input::{MouseDriver, key_for};
pub(crate) use inspection::inspect_room;
use owl::owl_route;
use playground::{playground_route, stomp_route};
use slide::slide_route;

#[derive(Default)]
pub struct Run {
    frame: usize,
    finished: bool,
    step: usize,
    wait: usize,
    pad: bool,
    samples: Vec<f32>,
    rung: Option<Vec3>,
    peaks: Vec<f32>,
    peak: f32,
    shot: bool,
    browsed: usize,
    story_shot: usize,
    film_frame: u64,
    pause_at: Option<u64>,
    holding: Option<KeyCode>,
}

impl Run {
    fn advance(&mut self, game: &Journey) {
        println!("step {} position {:?}", self.step, game.player.feet);
        self.step += 1;
        self.wait = self.wait.max(5);
    }
}

/// One rendered frame of the chapter routes. Fixed scenarios use Actions instead.
struct Stage<'a, 'w, 's> {
    r: &'a mut Run,
    game: &'a mut Journey,
    menu: &'a mut Menu,
    input: input::Buttons<'a, 'w, 's>,
    shoot: &'a mut dyn FnMut(&str),
    device: &'static str,
}

fn windowed_timing() -> bool {
    std::env::var_os("LEONIE_R0_TIMING").is_some() && std::env::var_os("LEONIE_OFFSCREEN").is_none()
}

pub(crate) fn drive(
    mut pointer: MouseDriver,
    mut run: Local<Run>,
    (mut game, mut menu, time): (ResMut<Journey>, ResMut<Menu>, Res<Time<Real>>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut pads: Query<&mut Gamepad>,
    mut commands: Commands,
    (mut exit, pending): (MessageWriter<AppExit>, Query<(), With<Screenshot>>),
) {
    if std::env::var_os("LEONIE_RESIDENCY_TEST").is_some() {
        return;
    }
    let output = pointer.profiles.directory();
    if std::env::var_os("LEONIE_ROOM_TEST").is_some() || std::env::var_os("LEONIE_VIEWS").is_some()
    {
        return;
    }
    let r = &mut *run;
    if r.frame == 0 && std::env::var_os("LEONIE_PAD_TEST").is_some() {
        r.pad = true;
    }
    r.frame += 1;
    if r.frame > 80 {
        r.samples.push(time.delta_secs() * 1000.);
        if windowed_timing() {
            if menu.page == Page::Title && std::env::var_os("LEONIE_TITLE_TEST").is_some() {
                println!("R0_FRAME title {}", time.delta().as_nanos());
            } else if menu.page == Page::Playing && game.scene().is_some() {
                println!("R0_FRAME awakening {}", time.delta().as_nanos());
            }
        }
    }

    assertions::check_progress(r, &game, &menu);
    // Metal readbacks can outlive the last input step. Bevy despawns each
    // screenshot after its observer runs, including any blank-frame retries.
    if r.finished {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    if r.frame == 45 && pads.is_empty() {
        println!("No physical pad, using virtual gamepad");
        commands.spawn((Gamepad::default(), Name::new("Virtual test pad")));
    }
    if r.frame < 60 {
        return;
    }
    let mut pad = pads.iter_mut().next().unwrap();
    if r.frame == 60 {
        fixtures::prepare(r, &mut game, &mut menu, &mut pointer);
    }
    pad.digital_mut().reset_all();
    pad.analog_mut().set(GamepadAxis::LeftStickX, 0.);
    pad.analog_mut().set(GamepadAxis::LeftStickY, 0.);
    keys.reset_all();
    let stomp = std::env::var_os("LEONIE_STOMP_TEST").is_some();
    let mouse = if stomp {
        r.pad = r.browsed / 4 == 2;
        r.browsed / 4 == 0
    } else {
        std::env::var_os("LEONIE_MOUSE_TEST").is_some()
    };
    *pointer.dragging &= pointer.buttons.pressed(MouseButton::Left) && r.wait == 0;
    pointer.buttons.reset_all();
    if let Some(key) = r.holding {
        if mouse {
            let b = if key == KeyCode::Space {
                MouseButton::Right
            } else {
                MouseButton::Left
            };
            pointer.buttons.press(b);
            pointer.buttons.clear_just_pressed(b);
        } else if r.pad {
            let b = match key {
                KeyCode::Space => GamepadButton::South,
                KeyCode::KeyE => GamepadButton::North,
                _ => GamepadButton::West,
            };
            pad.digital_mut().press(b);
            pad.digital_mut().clear_just_pressed(b);
        } else {
            keys.press(key);
            keys.clear_just_pressed(key);
        }
    }
    if r.wait > 0 {
        r.wait -= 1;
        return;
    }
    let device = if mouse {
        "mouse"
    } else if r.pad {
        "pad"
    } else {
        "keys"
    };
    let target = pointer.target.as_ref().map(|t| t.0.clone());
    let mut shoot = |name: &str| {
        if std::env::var_os("LEONIE_SCREENSHOTS").is_none() {
            return;
        }
        capture(
            &mut commands,
            format!("{output}/{device}-{name}.png"),
            4,
            target.clone(),
        );
    };
    // Pictures of the start screen after these seconds: LEONIE_TITLE_TEST="1,3,20"
    if let Ok(times) = std::env::var("LEONIE_TITLE_TEST") {
        start::run(r, &mut game, &mut menu, &mut pointer, &times, &mut shoot);
        return;
    }
    if std::env::var_os("LEONIE_SLIDE_TEST").is_some() {
        slide_route(r, &mut game, &mut menu, &mut pad, &mut shoot);
        return;
    }
    let rounds = std::env::var("LEONIE_RUNDEN_TEST").ok();
    let climb = std::env::var_os("LEONIE_KLETTER_TEST").is_some();
    let owl = std::env::var_os("LEONIE_EULE_TEST").is_some();
    if stomp || climb || owl || rounds.is_some() || std::env::var_os("LEONIE_SPIEL_TEST").is_some()
    {
        let slot = pointer.profiles.active;
        pointer.profiles.preferences[slot].device = if mouse {
            Device::Mouse
        } else if r.pad {
            Device::Controller
        } else {
            Device::Keyboard
        };
        if stomp {
            pointer.profiles.preferences[slot].tips = r.browsed.is_multiple_of(2);
        }
        let (stick, press) = match rounds {
            _ if stomp => stomp_route(r, &mut game, &mut menu, &mut shoot),
            _ if climb => climb_route(r, &mut game, &mut menu, mouse, &mut shoot),
            _ if owl => owl_route(r, &mut game, &mut menu, mouse, &mut shoot),
            Some(area) => games_route(r, &area, &mut game, &mut menu, &mut shoot),
            None => playground_route(r, &mut game, &mut menu, &mut shoot),
        };
        if r.pad {
            if let Some(button) = press {
                pad.digital_mut().press(button);
            }
            pad.analog_mut().set(GamepadAxis::LeftStickX, stick.x);
            pad.analog_mut().set(GamepadAxis::LeftStickY, -stick.y);
        } else if mouse {
            if let Some(button) = press {
                pointer.play(key_for(button), game.player.feet);
            }
            // The right button jumps while the left one steers.
            let free = press.is_none() || climb && press == Some(GamepadButton::South);
            if free && stick != Vec2::ZERO {
                pointer.drag(stick, game.player.feet);
            }
        } else {
            for (on, key) in [
                (stick.x < -0.3, KeyCode::KeyA),
                (stick.x > 0.3, KeyCode::KeyD),
                (stick.y < -0.3, KeyCode::KeyW),
                (stick.y > 0.3, KeyCode::KeyS),
            ] {
                if on {
                    keys.press(key);
                }
            }
            if let Some(button) = press {
                keys.press(key_for(button));
            }
        }
        return;
    }
    if std::env::var_os("LEONIE_REMAP_TEST").is_some() {
        remap::run(r, &mut menu, &pointer.profiles, &mut pad, &mut shoot);
        return;
    }
    if std::env::var_os("LEONIE_LOOK_TEST").is_some() {
        look::run(
            r,
            &mut game,
            &mut menu,
            &mut pointer,
            &mut pad,
            &mut keys,
            &mut shoot,
        );
        return;
    }
    if mouse && r.step < 12 {
        mouse::run(r, &menu, &mut pointer, &mut shoot);
        return;
    }
    // Browse the full pile with tips hidden on keyboard. Restore the scratch
    // profile before continuing the usual pickup and cuddle route.
    if r.step == 27 && !mouse && !r.pad {
        let slot = pointer.profiles.active;
        pointer.profiles.preferences[slot].tips = r.browsed == Toy::ALL.len();
    }
    let feet = game.player.feet;

    let step = r.step;
    let input = input::Buttons {
        pointer: &mut pointer,
        keys: &mut keys,
        pad: &mut pad,
        mouse,
        controller: r.pad,
        feet,
    };
    let stage = Stage {
        r,
        game: &mut game,
        menu: &mut menu,
        input,
        shoot: &mut shoot,
        device,
    };
    match step {
        500.. => building::run(stage),
        300..=428 => home::run(stage),
        180..=218 => flight::run(stage),
        150..=172 => rescues::run(stage),
        120..=149 => magic::run(stage),
        100..=114 => toys::run(stage),
        0..=44 | 60..=64 => opening::run(stage),
        45..=59 | 80..=89 => garden::run(stage),
        65..=72 => awakening::run(stage),

        _ => panic!("Unknown chapter step {step}"),
    }
}
