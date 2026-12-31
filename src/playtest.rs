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

// Feed a logical cursor position directly to the game. The desktop pointer stays put.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct MouseDriver<'w, 's> {
    buttons: ResMut<'w, ButtonInput<MouseButton>>,
    mouse: ResMut<'w, MouseInput>,
    targets: Query<
        'w,
        's,
        (
            &'static Click,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    cameras: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera3d>>,
    target: Option<Res<'w, CaptureTarget>>,
    profiles: ResMut<'w, Profiles>,
    dragging: Local<'s, bool>,
}
impl MouseDriver<'_, '_> {
    fn click(&mut self, target: Click) {
        let (_, node, t) = self
            .targets
            .iter()
            .find(|(c, _, _)| **c == target)
            .unwrap_or_else(|| panic!("Missing mouse action {target:?}"));
        self.mouse.test_cursor = Some(t.translation * node.inverse_scale_factor());
        self.buttons.press(MouseButton::Left);
    }
    fn play(&mut self, key: KeyCode, feet: Vec3) {
        use KeyCode::*;
        match key {
            Space => self.buttons.press(MouseButton::Right),
            KeyQ => self.click(Click::Previous),
            KeyR => self.click(Click::Next),
            KeyE => self.click(Click::Action),
            KeyF => self.click(Click::Place),
            KeyC => self.click(Click::Slam),
            Escape => self.click(Click::Pause),
            _ => {
                let direction = match key {
                    KeyW => Vec2::NEG_Y,
                    KeyS => Vec2::Y,
                    KeyA => Vec2::NEG_X,
                    KeyD => Vec2::X,
                    _ => panic!("Unexpected mouse action {key:?}"),
                };
                self.drag(direction, feet);
            }
        }
    }
    fn drag(&mut self, direction: Vec2, feet: Vec3) {
        let (camera, t) = self.cameras.single().unwrap();
        let feet = camera.world_to_viewport(t, feet).unwrap();
        let goal = feet + direction * 85.;
        // Close to the lower edge the goal can lie on a button. So the hand starts
        // above it and moves on from there.
        let button = |p: Vec2| {
            self.targets
                .iter()
                .any(|(_, node, t)| node.contains_point(*t, p / node.inverse_scale_factor()))
        };
        let start = [goal, goal - Vec2::Y * 120., goal - Vec2::Y * 240.];
        let start = start.into_iter().find(|p| *self.dragging || !button(*p));
        self.mouse.test_cursor = Some(start.unwrap_or(goal));
        self.buttons.press(MouseButton::Left);
        // Keep a drag held even when the camera moves a button under the pointer.
        if *self.dragging {
            self.buttons.clear_just_pressed(MouseButton::Left);
        }
        *self.dragging = true;
    }
}

#[derive(Resource)]
pub(crate) struct CaptureTarget(Handle<Image>);

pub(crate) fn prepare_capture(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
) {
    use bevy::{
        camera::RenderTarget,
        render::render_resource::{TextureFormat, TextureUsages},
    };
    if windowed_timing() {
        println!(
            "R0_WINDOW {}x{} scale={}",
            window.physical_width(),
            window.physical_height(),
            window.scale_factor()
        );
    }
    if std::env::var_os("LEONIE_OFFSCREEN").is_none() {
        return;
    }
    // There is no vertical sync on an image target. Use the same input duration
    // as the 60 Hz window route even when Metal renders several hundred FPS.
    commands.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1. / 60.),
    ));
    // A window without focus would otherwise wait for the next 60th of a second.
    commands.insert_resource(bevy::winit::WinitSettings::continuous());
    let (width, height) = std::env::var("LEONIE_SIZE").map_or((1280, 800), |size| {
        let (w, h) = size.split_once('x').expect("such as 2560x1600");
        (w.parse().unwrap(), h.parse().unwrap())
    });
    let mut image = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.entity(*camera).insert((
        RenderTarget::Image(handle.clone().into()),
        IsDefaultUiCamera,
        bevy::camera::ShadowLodOrigin,
    ));
    commands.insert_resource(CaptureTarget(handle));
}

// A Metal surface can occasionally yield a uniform readback. Flag it explicitly
// and try the next rendered frame before accepting an image for visual review.
fn capture(commands: &mut Commands, path: String, retries: u8, image: Option<Handle<Image>>) {
    let mut save = save_to_disk(path.clone());
    commands
        .spawn(
            image
                .clone()
                .map_or_else(Screenshot::primary_window, Screenshot::image),
        )
        .observe(
            move |event: On<ScreenshotCaptured>, mut commands: Commands| {
                let blank = event.image.data.as_ref().is_none_or(|data| {
                    data.as_chunks::<4>()
                        .0
                        .iter()
                        .step_by(101)
                        .all(|p| p == &data[..4])
                });
                if blank {
                    if retries > 0 {
                        capture(&mut commands, path.clone(), retries - 1, image.clone());
                        return;
                    }
                    eprintln!("Empty screenshot after retries: {path}");
                }
                save(event);
            },
        );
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
    assert!(
        r.frame < 28000,
        "Blocked on step {} at {:?}, grounded {}, menu {:?}",
        r.step,
        game.feet,
        game.grounded,
        menu.page
    );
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
        pointer.profiles.progress = default();
        let magic = std::env::var_os("LEONIE_MAGIC_TEST").is_some();
        let rescue = std::env::var_os("LEONIE_LUMIES_TEST").is_some();
        let portal = std::env::var_os("LEONIE_PORTAL_TEST").is_some();
        let glide = std::env::var_os("LEONIE_GLIDE_TEST").is_some();
        if std::env::var_os("LEONIE_HOME_TEST").is_some() {
            menu.open(Page::Playing);
            *game = Journey::default();
            game.feet = vec3(-1.9, 0.01, 2.4);
            game.previous = game.feet;
            r.step = 300;
            r.wait = 60;
        } else if std::env::var_os("LEONIE_BAU_TEST").is_some() {
            let slot = pointer.profiles.active;
            pointer.profiles.preferences[slot].device = if r.pad {
                Device::Controller
            } else if std::env::var_os("LEONIE_MOUSE_TEST").is_some() {
                Device::Mouse
            } else {
                Device::Keyboard
            };
            menu.open(Page::Playing);
            *game = Journey::default();
            game.bricks.town(&[]);
            r.step = 500;
            r.wait = 30;
        } else if glide
            || portal
            || rescue
            || magic
            || std::env::var_os("LEONIE_TOYS_TEST").is_some()
        {
            menu.open(Page::Playing);
            let slot = pointer.profiles.active;
            pointer.profiles.preferences[slot].device =
                if std::env::var_os("LEONIE_MOUSE_TEST").is_some() {
                    Device::Mouse
                } else if r.pad {
                    Device::Controller
                } else {
                    Device::Keyboard
                };
            r.step = if glide || magic || rescue || portal {
                *game = Journey::checkpoint(true);
                r.wait = 42;
                if glide {
                    210
                } else if portal {
                    180
                } else if rescue {
                    150
                } else {
                    120
                }
            } else {
                *game = Journey::default();
                100
            };
        } else if std::env::var_os("LEONIE_SCENE_TEST").is_some() {
            *game = Journey::checkpoint(false);
            menu.open(Page::Playing);
            r.step = 65;
            r.wait = 20;
        }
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
        let now = game.tick.saturating_sub(1000) as f32 * 0.01;
        let times: Vec<&str> = times.split(',').collect();
        match r.step.checked_sub(times.len()) {
            None => {
                if now < times[r.step].parse().unwrap() {
                    return;
                }
                shoot(&format!("title-{}", times[r.step]));
            }
            Some(0) => {
                // All five rows, the last one selected
                let slot = pointer.profiles.active;
                pointer.profiles.progress[slot] = crate::settings::Progress::Awake;
                menu.cursor = 4;
                r.wait = 30;
            }
            Some(1) => {
                shoot("title-rows");
                r.wait = 10;
            }
            Some(2) => {
                menu.open(Page::Options);
                r.wait = 40;
            }
            Some(3) => {
                shoot("title-settings");
                r.wait = 10;
            }
            Some(4) => {
                menu.open(Page::Playing);
                *game = Journey::default();
                r.wait = 12;
            }
            Some(5) => {
                shoot("title-start");
                r.wait = 60;
            }
            _ => {
                assert!(!game.awake() && !game.at_tree());
                shoot("title-room");
                r.finished = true;
                println!("Title passed");
            }
        }
        r.step += 1;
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
                pointer.play(key_for(button), game.feet);
            }
            // The right button jumps while the left one steers.
            let free = press.is_none() || climb && press == Some(GamepadButton::South);
            if free && stick != Vec2::ZERO {
                pointer.drag(stick, game.feet);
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
    if std::env::var_os("LEONIE_LOOK_TEST").is_some() {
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
                game.feet = vec3(0., 0.01, 2.9);
                game.previous = game.feet;
            }
            110..=148 => stick = Vec2::X,
            181 => {
                assert!(forward.x > 0.79 && forward.z.abs() < 0.09, "{forward:?}");
                assert!(game.feet.x.abs() < 0.05);
                shoot("look");
            }
            190..=201 => {
                pad.analog_mut().set(GamepadAxis::LeftStickY, 1.);
            }
            208 => {
                assert!(game.feet.x > 0.8, "{:?}", game.feet);
                pad.digital_mut().press(GamepadButton::RightThumb);
            }
            266 => {
                assert!(forward.z < -0.78 && forward.x.abs() < 0.05);
                shoot("center");
            }
            280 => {
                *game = Journey::checkpoint(true);
                game.feet = crate::garden::at(0., 0.01, 3.);
                game.previous = game.feet;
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
                game.passage.island = true;
                game.feet = crate::portal::LAND;
                game.previous = game.feet;
            }
            581..=619 => stick = Vec2::Y,
            655 => {
                assert!(forward.z > 0.9);
                shoot("island-reverse");
            }
            670 => {
                *game = Journey::default();
                game.feet = vec3(0., 0.01, 0.8);
                game.previous = game.feet;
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
                game.feet = vec3(0., 0.01, 1.);
                game.previous = game.feet;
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
        return;
    }
    if mouse && r.step < 12 {
        match r.step {
            0 => pointer.click(Click::Row(1)),
            1 => {
                assert_eq!(menu.page, Page::Options);
                let prefs = pointer.profiles.prefs();
                let change = if prefs.device != Device::Mouse {
                    Some(2)
                } else if prefs.tips {
                    Some(3)
                } else if !prefs.speech {
                    Some(4)
                } else if prefs.text {
                    Some(5)
                } else if prefs.speed_percent() != 125 {
                    Some(6)
                } else if !prefs.invert_y {
                    Some(7)
                } else if prefs.music != Loudness::Loud {
                    Some(8)
                } else if prefs.sounds != Loudness::Quiet {
                    Some(9)
                } else {
                    None
                };
                if let Some(row) = change {
                    pointer.click(Click::Row(row));
                    r.wait = 6;
                    return;
                }
            }
            2 => shoot("settings"),
            3 => pointer.click(Click::Row(10)),
            4 => {
                pointer.click(Click::Row(0));
                r.wait = 42;
            }
            5 => {
                assert_eq!(menu.page, Page::Playing);
                let prefs = pointer.profiles.prefs();
                assert!(!prefs.tips && prefs.speech && !prefs.text);
                assert!(prefs.invert_y && prefs.speed_percent() == 125);
                assert!(prefs.music == Loudness::Loud && prefs.sounds == Loudness::Quiet);
                shoot("no-tips");
            }
            6 => pointer.click(Click::Pause),
            7 => {
                assert_eq!(menu.page, Page::Pause);
                pointer.click(Click::Row(1));
            }
            8 => {
                let prefs = pointer.profiles.prefs();
                if !prefs.tips || prefs.speech {
                    pointer.click(Click::Row(if !prefs.tips { 3 } else { 4 }));
                    r.wait = 6;
                    return;
                }
                pointer.click(Click::Row(5));
            }
            9 => pointer.click(Click::Row(10)),
            10 => pointer.click(Click::Row(0)),
            _ => {
                let prefs = pointer.profiles.prefs();
                assert!(prefs.tips && !prefs.speech && prefs.text);
                assert_eq!(menu.page, Page::Playing);
            }
        }
        r.step += 1;
        r.wait = r.wait.max(7);
        return;
    }
    // Browse the full pile with tips hidden on keyboard. Restore the scratch
    // profile before continuing the usual pickup and cuddle route.
    if r.step == 27 && !mouse && !r.pad {
        let slot = pointer.profiles.active;
        pointer.profiles.preferences[slot].tips = r.browsed == Toy::ALL.len();
    }
    let feet = game.feet;
    let mut press = |key, button| {
        if mouse {
            pointer.play(key, feet);
        } else if r.pad {
            pad.digital_mut().press(button);
        } else {
            keys.press(key);
        }
    };
    use GamepadButton::*;
    use KeyCode::*;
    let x = game.feet.x;
    let z = if game.outside() && !game.at_tree() && !game.in_tunnel() {
        game.feet.z - crate::garden::Z
    } else {
        game.feet.z
    };
    let mut next = true;
    use crate::{
        enchantment::{BUNNIES, DOOR, Wonder::*},
        garden::{CAPS, CARROT, PICNIC, POND},
    };
    let travel = |game: &mut Journey, destination: Vec3| {
        game.feet = destination + Vec3::Y * 0.01;
        game.previous = game.feet;
        game.heart.companion = game.feet + vec3(0.82, 0.58, 0.);
        game.yaw = 0.;
    };
    if r.step >= 500 {
        assert!(
            std::env::var_os("LEONIE_BAU_TEST").is_some(),
            "another route ran into the steps of the building corner"
        );
        use crate::bricks::{Choice, Kind, SET, U, cards::CARDS};
        // The gate of the fifth card on the rug: part, corner and height
        const GATE: [(Kind, i32, f32); 4] = [
            (Kind::Pillar, 1, 0.),
            (Kind::Pillar, 4, 0.),
            (Kind::Arch, 1, 2. * U),
            (Kind::Roof, 2, 4. * U),
        ];
        const ROW: i32 = 3;
        let place = |game: &mut Journey, at: Vec3, yaw: f32| {
            game.feet = at + Vec3::Y * 0.01;
            game.previous = game.feet;
            game.yaw = yaw;
        };
        let chest = vec3(5.72, 0., 3.12);
        let step = r.step - 500;
        // Five steps for each part: to the chest, browse, take, carry, set
        if step < 20 {
            let (kind, corner, high) = GATE[step / 5];
            match step % 5 {
                0 => {
                    place(&mut game, chest, 1.2);
                    r.wait = 45;
                }
                1 => {
                    assert_eq!(game.interaction(), Some(Interaction::Chest));
                    if game.bricks.choice != Choice::Part(kind) {
                        press(KeyR, RightTrigger);
                        r.wait = 12;
                        next = false;
                    } else {
                        shoot(&format!("bau-truhe-{}", step / 5));
                        r.wait = 14;
                    }
                }
                2 => {
                    press(KeyE, North);
                    r.wait = 25;
                }
                3 => {
                    let i = game.bricks.carried.expect("a part in her hands");
                    assert_eq!(SET[i], kind);
                    // In front of the row, facing it
                    let middle = (corner as f32 + kind.wide() as f32 * 0.5) * U;
                    place(
                        &mut game,
                        vec3(middle, 0., ROW as f32 * U + U + 0.45),
                        std::f32::consts::PI,
                    );
                    r.wait = 40;
                }
                _ => {
                    let goal = game.bricks.preview.expect("a place for the part");
                    assert_eq!((goal.x, goal.z), (corner, ROW), "{kind:?} {goal:?}");
                    assert!((goal.y - high).abs() < 0.01, "{kind:?} {goal:?}");
                    assert_eq!(game.interaction(), Some(Interaction::Set));
                    if !r.shot {
                        shoot(&format!("bau-vorschau-{}", step / 5));
                        r.wait = 12;
                    }
                    if kind == Kind::Pillar && r.browsed < 4 {
                        // Once around: a square part ends as it began.
                        press(KeyQ, LeftTrigger);
                        r.browsed += 1;
                        r.wait = 9;
                        next = false;
                    } else if r.wait == 0 || r.shot {
                        press(KeyE, North);
                        r.shot = false;
                        r.wait = 32;
                    } else {
                        r.shot = true;
                        next = false;
                    }
                }
            }
        } else {
            let gate = vec3(3. * U, 0., (ROW as f32 + 0.5) * U);
            match step {
                20 => {
                    let party = game.bricks.party.as_ref().expect("the gate is a picture");
                    assert_eq!(CARDS[party.card].name, "Tor");
                    assert_eq!(game.bricks.stars, 1 << party.card);
                    place(&mut game, gate + vec3(0.9, 0., 1.5), 3.6);
                    r.wait = 60;
                }
                21 => {
                    shoot("bau-feier");
                    r.wait = 330;
                }
                22 => {
                    assert!(game.bricks.party.is_none() && game.bricks.card.is_none());
                    place(&mut game, gate + vec3(0., 0., 1.), std::f32::consts::PI);
                    r.wait = 10;
                }
                // Straight through the gate, then against a pillar
                23 if z > gate.z - 0.75 => {
                    press(KeyW, DPadUp);
                    next = false;
                }
                24 => {
                    shoot("bau-durch-das-tor");
                    assert!((x - gate.x).abs() < 0.2, "{feet}");
                    place(
                        &mut game,
                        vec3(1.5 * U, 0., gate.z + 0.8),
                        std::f32::consts::PI,
                    );
                    r.wait = 10;
                }
                25..=54 => press(KeyW, DPadUp),
                55 => {
                    assert!(z > gate.z + U * 0.5 + 0.2, "walked into the pillar: {feet}");
                    let next_visit = pointer.profiles.reload().start_over();
                    assert!(next_visit.bricks.any(), "nothing saved");
                    assert_eq!(next_visit.bricks.stars, game.bricks.stars);
                    // A friend sits on the arch and has to come down unharmed.
                    game.friends.placed[Toy::Panda as usize] =
                        Some(vec3(1.5 * U, 4. * U + 0.04, gate.z));
                    place(&mut game, gate + vec3(0., 0., 0.75), std::f32::consts::PI);
                    r.wait = 10;
                }
                56 => {
                    press(Space, South);
                    r.wait = 14;
                }
                57 => {
                    press(KeyC, East);
                    r.wait = 34;
                }
                58 => {
                    shoot("bau-umwerfen");
                    r.wait = 170;
                }
                59 => {
                    assert!(
                        (0..SET.len())
                            .filter_map(|i| game.bricks.place(i))
                            .all(|p| p.y == 0.)
                    );
                    let panda = game.friends.placed[Toy::Panda as usize].expect("still here");
                    assert!(panda.y < 0.1, "{panda}");
                    shoot("bau-umgeworfen");
                    r.wait = 12;
                }
                60 => {
                    // Stairs of three steps to climb
                    game.bricks.town(&[
                        (Kind::Cube, 2, 3, 0),
                        (Kind::Cube, 3, 3, 0),
                        (Kind::Cube, 3, 3, 0),
                        (Kind::Cube, 4, 3, 0),
                        (Kind::Cube, 4, 3, 0),
                        (Kind::Cube, 4, 3, 0),
                    ]);
                    place(
                        &mut game,
                        vec3(0.3, 0., gate.z),
                        std::f32::consts::FRAC_PI_2,
                    );
                    r.wait = 20;
                }
                61 if game.feet.y < 3. * U - 0.03 || !game.grounded => {
                    // One step after the other: jump, then stop above its middle.
                    if game.grounded {
                        r.browsed = (game.feet.y / U + 0.1) as usize;
                    }
                    let middle = (2.5 + r.browsed as f32) * U;
                    if game.grounded && x > middle - 0.52 {
                        press(Space, South);
                    } else if x < middle - 0.05 {
                        press(KeyD, DPadRight);
                    }
                    next = false;
                }
                62 => {
                    shoot("bau-treppe");
                    r.wait = 12;
                }
                63 => {
                    place(&mut game, chest, 1.2);
                    r.wait = 40;
                }
                // Hold the button until everything flies home.
                64 => {
                    assert!(game.bricks.any());
                    press(KeyF, West);
                    r.holding = Some(KeyF);
                    r.wait = 60;
                }
                65 => {
                    shoot("bau-halten");
                    r.wait = 40;
                }
                66 => {
                    assert!(!game.bricks.any());
                    shoot("bau-aufraeumen");
                    r.holding = None;
                    r.wait = 70;
                }
                67 if game.bricks.choice != Choice::Card(5) => {
                    press(KeyQ, LeftTrigger);
                    r.wait = 12;
                    next = false;
                }
                68 => {
                    r.wait = 40;
                }
                69 => {
                    shoot("bau-karte");
                    r.wait = 10;
                }
                70 => press(KeyE, North),
                71 => {
                    assert_eq!(game.bricks.card, Some(5));
                    r.wait = 20;
                }
                72 => {
                    shoot("bau-karte-gewaehlt");
                    r.wait = 10;
                }
                // A cube with a friend on top slides ahead until another one stops it.
                73 => {
                    game.bricks
                        .town(&[(Kind::Cube, 0, 3, 0), (Kind::Cube, 7, 3, 0)]);
                    game.friends.placed[Toy::Panda as usize] =
                        Some(vec3(0.5 * U, U + 0.04, gate.z));
                    place(
                        &mut game,
                        vec3(-0.9, 0., gate.z),
                        std::f32::consts::FRAC_PI_2,
                    );
                    r.wait = 30;
                    r.browsed = 0;
                }
                74 if r.browsed < 150 => {
                    press(KeyD, DPadRight);
                    r.browsed += 1;
                    if r.browsed == 55 {
                        assert!(game.bricks.slides(0) && game.bricks.lean > 0.8);
                        shoot("bau-schieben");
                    }
                    next = false;
                }
                75 => r.wait = 60,
                76 => {
                    let cube = game.bricks.place(0).expect("the cube");
                    assert_eq!((cube.x, cube.z, cube.y), (6, 3, 0.), "{cube:?}");
                    let panda = game.friends.placed[Toy::Panda as usize].expect("still on top");
                    assert!(
                        panda.distance(vec3(6.5 * U, U + 0.04, gate.z)) < 0.02,
                        "{panda}"
                    );
                    let next_visit = pointer.profiles.reload().start_over();
                    assert_eq!(next_visit.bricks.place(0), Some(cube));
                    shoot("bau-geschoben");
                    r.wait = 12;
                }
                // She pushes a flat beam instead of stumbling over it.
                77 => {
                    game.bricks.town(&[(Kind::Beam, 1, 2, 1)]);
                    game.friends.placed[Toy::Panda as usize] = None;
                    place(
                        &mut game,
                        vec3(-0.6, 0., gate.z),
                        std::f32::consts::FRAC_PI_2,
                    );
                    r.wait = 30;
                    r.browsed = 0;
                }
                78 if r.browsed < 70 => {
                    press(KeyD, DPadRight);
                    r.browsed += 1;
                    assert!(feet.y < 0.05, "climbed the beam: {feet}");
                    if r.browsed == 50 {
                        shoot("bau-balken");
                    }
                    next = false;
                }
                79 => r.wait = 60,
                80 => {
                    let beam = (0..SET.len()).find_map(|i| game.bricks.place(i));
                    let beam = beam.expect("the beam");
                    assert!(beam.x >= 4 && beam.y == 0., "{beam:?}");
                    println!(
                        "Bau passed: chest, gate, party, walk through, topple, stairs, tidy, card, push ({device})"
                    );
                    r.finished = true;
                }
                _ => {}
            }
        }
        if next {
            r.step += 1;
            r.wait = r.wait.max(1);
        } else if r.frame.is_multiple_of(60) {
            println!("Bau {step} {feet} {}", game.bricks.any());
        }
        assert!(r.frame < 6000, "Bau {step} {feet}");
        return;
    }
    if r.step >= 300 {
        use crate::home::Door::*;
        let mut walk = |key, button| {
            press(key, button);
            next = false;
        };
        let z = feet.z;
        match r.step {
            300 => shoot("zimmer-ausgang"),
            301 if z < 5.96 => walk(KeyS, DPadDown),
            302 => {
                assert!(game.in_home() && game.guide.is_none());
                shoot("flur");
                // First to the parents' room across the hall
                r.step = 339;
            }
            340 if z < 6.35 => walk(KeyS, DPadDown),
            341 => {
                assert_eq!(game.interaction(), Some(Interaction::Door(Parents)));
                press(KeyE, North);
                r.wait = 45;
            }
            342 => shoot("schlafzimmer-tuer"),
            343 if z < 9.5 => walk(KeyS, DPadDown),
            344 => {
                assert!(crate::home::parents(feet.xz()));
                shoot("schlafzimmer");
            }
            345 if x > -3.3 => walk(KeyA, DPadLeft),
            346 => press(Space, South),
            347 if x > -4.7 || !game.grounded => {
                if x > -4.7 {
                    walk(KeyA, DPadLeft);
                } else {
                    next = false;
                }
            }
            348 if game.bounce.level < crate::movement::MAX_BOUNCE => {
                if game.grounded {
                    press(Space, South);
                }
                next = false;
            }
            // The highest jump ends 2.25 m above the bed.
            349 if feet.y < 2.75 => next = false,
            350 => {
                shoot("schlafzimmer-sprung");
            }
            351 if !game.grounded => next = false,
            352 => {
                assert!((feet.y - crate::home::SEAT).abs() < 0.05, "{feet}");
                shoot("schlafzimmer-bett");
            }
            353 if x < -1.95 => walk(KeyD, DPadRight),
            354 if z > 5.96 => walk(KeyW, DPadUp),
            355 => {
                assert!(game.home.open(Parents) && feet.y < 0.1);
                // Then into the foam at the end of the hall
                r.step = 359;
            }
            360 if x < -0.15 => walk(KeyD, DPadRight),
            361 => {
                assert_eq!(game.interaction(), Some(Interaction::Door(Bath)));
                press(KeyE, North);
                r.wait = 45;
            }
            362 => shoot("bad-tuer"),
            363 if x < 2.7 => walk(KeyD, DPadRight),
            364 => {
                assert!(crate::home::bathroom(feet.xz()));
                assert_eq!(game.interaction(), Some(Interaction::Tub), "{feet}");
                shoot("bad");
            }
            365 => {
                press(KeyE, North);
                r.wait = 24;
            }
            366 => {
                assert!(game.bathing());
                shoot("bad-hinein");
                r.wait = 110;
            }
            367 => {
                assert!(game.in_foam() && game.soak(0.) == 1., "{feet}");
                shoot("bad-schaum");
                r.wait = 12;
            }
            368 => {
                press(Space, South);
                r.wait = 60;
            }
            369 => {
                assert!(!game.bathing() && feet.y < 0.05, "{feet}");
                // Then clean hands, a shower and the toilet
                r.step = 389;
            }
            390 if x < 4.72 => walk(KeyD, DPadRight),
            391 if z < 6.68 => walk(KeyS, DPadDown),
            392 => {
                assert_eq!(game.interaction(), Some(Interaction::Hands(1)), "{feet}");
                press(KeyE, North);
                r.wait = 105;
            }
            393 => {
                assert!(game.jet(1, 0.) == 1. && game.lather(1, 0.) == 1.);
                shoot("bad-haende");
                r.wait = 220;
            }
            394 => assert!(!game.occupied() && feet.y < 0.05, "{feet}"),
            395 if z > 5.36 => walk(KeyW, DPadUp),
            396 if x < 5.45 => walk(KeyD, DPadRight),
            397 => {
                assert_eq!(game.interaction(), Some(Interaction::Shower), "{feet}");
                press(KeyE, North);
                r.wait = 80;
            }
            398 => {
                assert!(game.raining(0.) == 1. && game.enjoys(0.) == 1.);
                shoot("bad-dusche");
                r.wait = 12;
            }
            399 => {
                press(KeyE, North);
                r.wait = 50;
            }
            400 => assert!(game.raining(0.) == 0.),
            401 if x > 4.75 => walk(KeyA, DPadLeft),
            402 if z < 6.1 => walk(KeyS, DPadDown),
            403 if x > 1.5 => walk(KeyA, DPadLeft),
            404 if z > 5.82 => walk(KeyW, DPadUp),
            405 => {
                assert_eq!(game.interaction(), Some(Interaction::Sit(1)), "{feet}");
                press(KeyE, North);
                r.wait = 60;
            }
            406 => {
                assert!(game.seated() && game.settled(0.) == 1.);
                shoot("bad-toilette");
                r.wait = 12;
            }
            407 => {
                press(KeyE, North);
                r.wait = 60;
            }
            408 => {
                assert!(!game.occupied() && game.rush(1, 0.).is_some());
                shoot("bad-spuelung");
            }
            409 if z < 5.98 => walk(KeyS, DPadDown),
            410 => r.step = 369,
            370 if x > -1.95 => walk(KeyA, DPadLeft),
            371 => {
                assert!(game.home.open(Bath));
                r.step = 302;
            }
            303 if x > -9.38 => walk(KeyA, DPadLeft),
            304 => shoot("essen"),
            305 if z < 11.55 => walk(KeyS, DPadDown),
            306 | 311 | 323 | 329 => {
                assert_eq!(
                    game.interaction(),
                    Some(Interaction::Door(match r.step {
                        306 => Pantry,
                        311 => Entry,
                        _ => Glass,
                    }))
                );
                press(KeyE, North);
                r.wait = 32;
            }
            307 if z < 14.1 => walk(KeyS, DPadDown),
            308 => shoot("kammer"),
            309 if z > 7.23 => walk(KeyW, DPadUp),
            310 if x > -14.2 => walk(KeyA, DPadLeft),
            310 if z < 11.55 => walk(KeyS, DPadDown),
            312 if z < 15.15 => walk(KeyS, DPadDown),
            313 => {
                shoot("eingang");
                // The guest toilet lies beside the front door.
                r.step = 379;
            }
            380 if z < 16.85 => walk(KeyS, DPadDown),
            381 if x < -13.25 => walk(KeyD, DPadRight),
            382 => {
                assert_eq!(game.interaction(), Some(Interaction::Door(Guest)));
                press(KeyE, North);
                r.wait = 45;
            }
            383 => shoot("wc-tuer"),
            384 if x < -10.4 => walk(KeyD, DPadRight),
            385 => {
                assert!(crate::home::closet(feet.xz()));
                assert_eq!(game.interaction(), Some(Interaction::Sit(0)), "{feet}");
                shoot("wc");
                r.step = 419;
            }
            420 => {
                press(KeyE, North);
                r.wait = 60;
            }
            421 => {
                assert!(game.seated());
                shoot("wc-sitzt");
                r.wait = 12;
            }
            422 => {
                press(KeyE, North);
                r.wait = 60;
            }
            423 => {
                assert!(!game.occupied() && game.rush(0, 0.).is_some());
                shoot("wc-spuelung");
            }
            424 if z < 17.12 => walk(KeyS, DPadDown),
            425 if x < -10.08 => walk(KeyD, DPadRight),
            426 => {
                assert_eq!(game.interaction(), Some(Interaction::Hands(0)), "{feet}");
                press(KeyE, North);
                r.wait = 105;
            }
            427 => {
                assert!(game.jet(0, 0.) == 1.);
                shoot("wc-haende");
                r.wait = 220;
            }
            428 => {
                assert!(!game.occupied() && feet.y < 0.05, "{feet}");
                r.step = 387;
            }
            388 if x > -14.2 => walk(KeyA, DPadLeft),
            389 => {
                assert!(game.home.open(Guest));
                r.step = 313;
            }
            314 if z > 9.2 => walk(KeyW, DPadUp),
            315 => shoot("kueche"),
            316 if z > 2.65 => walk(KeyW, DPadUp),
            317 if x < -9.55 => walk(KeyD, DPadRight),
            318 => {
                shoot("sofa");
                game.friends.pickup(Toy::Ina);
                game.goal = Goal::Carry;
            }
            319 => {
                press(KeyE, North);
                r.wait = 114;
            }
            320 if x > -14.55 => walk(KeyA, DPadLeft),
            321 if z > -3.48 => walk(KeyW, DPadUp),
            322 => {
                assert!(!game.home.open(Glass));
                shoot("glas");
            }
            324 if z > -5.8 => walk(KeyW, DPadUp),
            325 => {
                assert!(game.outside());
                shoot("terrasse");
            }
            326 if z < -3.53 => walk(KeyS, DPadDown),
            327 => assert!(game.in_home()),
            328 => shoot("wohnung"),
            330 => {
                assert!(!game.home.open(Glass));
                press(KeyE, North);
                r.wait = 35;
            }
            331 if z > -5.8 => walk(KeyW, DPadUp),
            332 if x < 0.24 => walk(KeyD, DPadRight),
            333 => {
                assert_eq!(game.interaction(), Some(Interaction::Return));
                press(KeyE, North);
                r.wait = 30;
            }
            334 => {
                assert!(!game.in_home() && !game.outside());
                assert_eq!(game.friends.held, Some(Toy::Ina));
                shoot("zurueck");
            }
            335 => {
                println!(
                    "Wohnung: Rundweg, Elternbett, Schaumbad, Waschbecken, Dusche, Toiletten, beide Flure, Kammer und Glasschiebetür bestanden ({device})"
                );
                r.finished = true;
            }
            301 | 303 | 305 | 307 | 309 | 310 | 312 | 314 | 316 | 317 | 320 | 321 | 324 | 326
            | 331 | 332 | 340 | 343 | 345 | 347 | 348 | 349 | 351 | 353 | 354 | 360 | 363 | 370
            | 380 | 381 | 384 | 388 | 390 | 391 | 395 | 396 | 401 | 402 | 403 | 404 | 409 | 424
            | 425 => {}
            _ => unreachable!(),
        }
        if next {
            println!("Wohnung {} {:?}", r.step, feet);
            r.step += 1;
            r.wait = r.wait.max(15);
        } else if r.frame.is_multiple_of(240) {
            println!("unterwegs {} {:?}", r.step, feet);
        }
        assert!(r.frame < 8500, "Wohnung {} {:?}", r.step, feet);
        return;
    }
    match r.step {
        180 => {
            travel(&mut game, crate::garden::at(-4.37, 0., -1.96));
            r.wait = 32;
        }
        181 => {
            press(KeyF, West);
            r.wait = 417;
        }
        182 => {
            assert!(game.lumies.portal_ready());
            assert_eq!(game.magic.hearts, 0);
            shoot("guide");
        }
        183 => {
            travel(&mut game, crate::garden::at(0., 0., -1.23));
            r.wait = 41;
        }
        184 => {
            shoot("arch");
        }
        185 => {
            if game.travel_time().is_none() {
                press(KeyW, DPadUp);
                return;
            }
            r.wait = 106;
        }
        186 => {
            assert_eq!(game.travel_line(), Some(crate::voice::Line::Invite));
            shoot("invitation");
        }
        187 => {
            if !game.in_tunnel() {
                return;
            }
            r.wait = 38;
        }
        188 => {
            shoot("tunnel");
        }
        189 => {
            if (mouse || r.pad) && game.feet.x > crate::portal::SKY.x - 1.58 {
                press(KeyA, DPadLeft);
                return;
            }
            r.wait = 43;
        }
        190 => {
            assert_eq!(game.passage.dust != 0, mouse || r.pad);
            shoot("stardust");
        }
        191 => {
            if game.travel_time().unwrap() < crate::portal::DESCEND + 45 {
                return;
            }
            shoot("island");
        }
        192 => {
            if !game.passage.island {
                return;
            }
            assert_eq!(game.travel_line(), Some(crate::voice::Line::Chapter));
            assert_eq!(game.lumies.saved, 1);
            assert!(game.grounded);
            assert!(pointer.profiles.resume().passage.island);
            r.wait = 62;
        }
        193 => {
            shoot("chapter");
            r.wait = 153;
        }
        194 => {
            if game.feet.z > 0.08 {
                press(KeyW, DPadUp);
                return;
            }
            r.wait = 38;
        }
        195 => {
            assert_eq!(game.garden_hint(), Some(crate::voice::Line::WakeTree));
            shoot("root");
        }
        196 => {
            press(KeyF, West);
            r.wait = 87;
        }
        197 => {
            assert!(game.passage.bloomed);
            shoot("bloom");
        }
        198 => {
            let dust = game.passage.dust;
            *game = pointer.profiles.resume();
            assert!(game.passage.island && game.passage.bloomed);
            assert_eq!(game.passage.dust, dust);
            r.wait = 46;
        }
        199 => {
            if game.feet.x > crate::portal::BACK.x + 0.12 {
                press(KeyA, DPadLeft);
                return;
            }
            r.wait = 34;
        }
        200 => {
            assert_eq!(game.interaction(), Some(Interaction::BackGarden));
            shoot("apple");
        }
        201 => {
            press(KeyE, North);
            r.wait = 42;
        }
        202 => {
            assert!(game.enchanted() && game.lumies.portal_ready());
            assert!(!pointer.profiles.resume().passage.island);
            assert!(game.passage.bloomed);
            assert_eq!(game.passage.start, None);
            shoot("back");
            r.wait = 20;
        }
        203 => {
            println!(
                "Portal passed ({device}), Fips alone, dust {}, island, bloom, resume and return",
                game.passage.dust.count_ones()
            );
            r.finished = true;
            return;
        }
        // Hover on the spot first, then float in a curve through the garden.
        210 | 214 => {
            let start = if r.step == 210 {
                vec3(1.5, 0., 3.6)
            } else {
                vec3(-3.4, 0., 4.2)
            };
            travel(&mut game, crate::garden::at(start.x, start.y, start.z));
            r.wait = 40;
        }
        211 | 215 => {
            press(Space, South);
            r.wait = 20;
        }
        212 | 216 => {
            assert!(!game.grounded);
            press(Space, South);
            r.holding = Some(Space);
            r.film_frame = 0;
            r.wait = 8;
        }
        213 | 217 => {
            if !game.grounded {
                let run = r.step == 217;
                if run {
                    if r.film_frame < 60 {
                        press(KeyD, DPadRight);
                    } else {
                        press(KeyW, DPadUp);
                    }
                }
                if r.film_frame.is_multiple_of(4) {
                    let name = if run { "curve" } else { "hover" };
                    shoot(&format!("{name}-{:03}", r.film_frame));
                }
                r.film_frame += 1;
                return;
            }
            assert!(r.film_frame > 40, "floating ended early");
            r.holding = None;
            shoot(if r.step == 213 {
                "touchdown"
            } else {
                "arrival"
            });
            r.wait = 60;
        }
        218 => {
            println!("Glide passed ({device}), hover, curve and landing");
            r.finished = true;
            return;
        }
        150 => {
            travel(&mut game, crate::garden::at(-3.13, 0., -0.64));
            r.wait = 48;
        }
        151 => {
            shoot("birdhouse");
            travel(&mut game, crate::garden::at(-4.37, 0., -1.96));
            r.wait = 35;
        }
        152 => {
            assert_eq!(game.garden_hint(), Some(crate::voice::Line::BubbleWave));
            shoot("bubble");
        }
        153 => {
            press(KeyF, West);
            r.wait = 44;
        }
        154 => {
            assert!(game.lumies.portal_ready());
            assert_eq!(game.magic.hearts, 0);
            shoot("flight");
            r.wait = 57;
        }
        155 => {
            shoot("fips");
            r.wait = 119;
        }
        156 => {
            travel(&mut game, POND + Vec3::Z * 0.68);
            r.wait = 188;
        }
        157 => {
            assert_eq!(game.garden_hint(), Some(crate::voice::Line::PondGlide));
            press(Space, South);
            r.holding = Some(Space);
            r.wait = 66;
        }
        158 => {
            assert!(game.lumies.has(crate::lumies::Lumie::Blubbi));
            r.holding = None;
            shoot("blubbi");
            r.wait = 165;
        }
        159 => {
            travel(&mut game, DOOR + vec3(-0.49, 0., 1.24));
            r.wait = 42;
        }
        160 => {
            assert_eq!(game.interaction(), Some(Interaction::Investigate));
            press(KeyE, North);
            r.wait = 136;
        }
        161 => {
            assert!(game.lumies.has(crate::lumies::Lumie::Knoepfchen));
            shoot("knoepfchen");
            r.wait = 146;
        }
        162 => {
            assert_eq!(game.garden_reaction(), Some(crate::voice::Line::Trio));
            shoot("trio");
            r.wait = 141;
        }
        163 => {
            *game = pointer.profiles.resume();
            assert!(game.lumies.portal_ready());
            assert_eq!(game.lumies.saved, 7);
            assert_eq!(game.magic.hearts.count_ones(), 2);
            assert!(game.garden_reaction().is_none());
            r.wait = 60;
        }
        164 => {
            shoot("reunion");
            r.wait = 20;
        }
        165 => {
            travel(&mut game, crate::garden::GATE);
            r.wait = 24;
        }
        166 => {
            assert_eq!(game.interaction(), Some(Interaction::Return));
            press(KeyE, North);
            r.wait = 26;
        }
        167 => {
            assert!(!game.outside());
            travel(&mut game, crate::movement::EXIT + Vec3::Z * 0.9);
            r.wait = 24;
        }
        168 => {
            assert_eq!(game.interaction(), Some(Interaction::Leave));
            press(KeyE, North);
            r.wait = 48;
        }
        169 => {
            assert!(game.enchanted());
            assert_eq!(game.lumies.saved, 7);
            shoot("return");
            r.wait = 20;
        }
        // They fly along in their own ways while she runs across the lawn.
        170 => {
            travel(&mut game, crate::garden::at(-3.6, 0., 4.9));
            r.wait = 60;
            r.browsed = 0;
        }
        171 if r.browsed < 96 => {
            use crate::lumies::Lumie::{Blubbi, Knoepfchen};
            press(KeyD, DPadRight);
            r.browsed += 1;
            for who in [Blubbi, Knoepfchen] {
                let off = game.lumie_position(who, 1.).distance(feet);
                assert!(off < 4.6, "{who:?} lost her: {off}");
            }
            if r.browsed.is_multiple_of(24) {
                shoot(&format!("lauf-{}", r.browsed / 24));
            }
            next = false;
        }
        171 => r.wait = 20,
        172 => {
            println!(
                "Lumies 3/3, portal after Fips, both optional rescues and resume passed ({device})"
            );
            r.finished = true;
            return;
        }
        120 => {
            shoot("ready");
            r.wait = 15;
        }
        121 => {
            press(KeyF, West);
            r.wait = 75;
        }
        122 => {
            assert!(game.magic.knows(Flowers));
            assert!(game.performance().is_some());
            shoot("launch");
        }
        123 => {
            if game.magic.acting(game.tick) {
                return;
            }
            travel(&mut game, CAPS[0]);
            r.wait = 24;
        }
        124 => {
            press(Space, South);
            r.wait = 18;
        }
        125 => {
            assert!(!game.grounded);
            press(Space, South);
            r.wait = 15;
        }
        126 => {
            assert!(game.magic.knows(Spring));
            shoot("spring");
        }
        127 => {
            if !game.grounded {
                return;
            }
            travel(&mut game, POND);
            r.wait = 30;
        }
        128 => {
            press(Space, South);
            r.holding = Some(Space);
            r.wait = 40;
        }
        129 => {
            assert!(game.magic.knows(Bubbles));
            r.holding = None;
            shoot("glide");
        }
        130 => {
            if !game.grounded {
                return;
            }
            travel(&mut game, CARROT);
            r.wait = 35;
        }
        131 => {
            press(Space, South);
            r.wait = 16;
        }
        132 => {
            press(KeyC, East);
            r.wait = 30;
        }
        133 => {
            assert_eq!(menu.page, Page::Playing);
            assert!(game.magic.knows(Roots));
            shoot("carrot-slam");
        }
        134 => {
            travel(&mut game, DOOR + Vec3::Z * 0.96);
            r.wait = 30;
        }
        135 => {
            assert_eq!(game.interaction(), Some(Interaction::Investigate));
            press(KeyE, North);
            r.wait = 106;
        }
        136 => {
            assert!(game.magic.knows(Door));
            shoot("wall");
        }
        137 => {
            if game.magic.acting(game.tick) {
                return;
            }
            travel(&mut game, BUNNIES + Vec3::Z * 3.6);
            r.wait = 26;
        }
        138 => {
            assert_eq!(game.aim(false), None);
            assert_eq!(game.aim(true), Some(Hats));
            press(KeyF, West);
            r.holding = Some(KeyF);
            r.wait = 72;
        }
        139 => {
            assert!(game.magic.big && game.magic.knows(Hats));
            r.holding = None;
            travel(&mut game, BUNNIES + Vec3::Z * 0.96);
            r.wait = 45;
        }
        140 => shoot("hats"),
        141 => {
            travel(&mut game, PICNIC + Vec3::Z * 0.69);
            r.wait = 35;
        }
        142 => {
            press(KeyE, North);
            r.wait = 60;
        }
        143 => {
            assert!(!game.magic.knows(Picnic));
            if game.goal == Goal::Hug {
                return;
            }
            r.wait = 20;
        }
        144 => {
            press(KeyE, North);
            r.holding = Some(KeyE);
            r.wait = 60;
        }
        145 => {
            r.holding = None;
            assert!(game.magic.knows(Picnic));
            shoot("embrace");
        }
        146 => {
            if game.goal == Goal::Hug {
                return;
            }
            assert_eq!(game.magic.hearts, 127);
            assert_eq!(pointer.profiles.resume().magic.hearts, 127);
            travel(&mut game, crate::garden::at(0., 0., 0.));
            r.wait = 50;
        }
        147 => {
            r.wait = 265;
        }
        148 => {
            shoot("seven");
            r.wait = 36;
        }
        149 => {
            println!(
                "Garden 7/7, all discoveries, short and long cuddle and resume passed ({device})"
            );
            r.finished = true;
            return;
        }
        // Put the player next to each prop, then exercise the actual action bindings.
        100 => {
            *game = Journey::default();
            let g = &mut *game;
            for toy in Toy::ALL {
                g.friends.pickup(toy);
                if toy != Toy::Cat {
                    g.friends.put_down(g.feet, 0., g.cat.position, &g.bricks);
                }
            }
            r.wait = 24;
        }
        101 => press(KeyF, West),
        102 => {
            assert!(
                game.friends
                    .placed
                    .iter()
                    .flatten()
                    .all(|p| p.y == crate::movement::BED)
            );
            assert!(game.friends.held.is_none());
            press(Space, South);
            r.wait = 21;
        }
        103 => {
            assert_eq!(game.bounce.level, 1);
            shoot("plush-jump");
        }
        104 => {
            *game = Journey::default();
            game.feet = Vec3::new(crate::movement::DEN, 0.01, -2.14);
            game.previous = game.feet;
            game.yaw = std::f32::consts::PI;
            game.friends.pickup(Toy::Bunny);
            r.wait = 35;
        }
        105 => press(KeyF, West),
        106 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Bunny)));
            shoot("plush-den");
        }
        107 => press(KeyE, North),
        108 => {
            assert_eq!(game.friends.held, Some(Toy::Bunny));
            *game = Journey::default();
            // Two parts of the original four lie here.
            game.feet = Vec3::new(4.15, 0.01, 1.9);
            game.previous = game.feet;
            r.wait = 35;
        }
        109 => {
            assert!(matches!(game.interaction(), Some(Interaction::Lift(_))));
            press(KeyE, North);
        }
        110 => {
            assert!(game.bricks.carried.is_some());
            assert_eq!(game.interaction(), Some(Interaction::Set));
            press(KeyE, North);
        }
        111 => shoot("tower"),
        112 => press(KeyE, North),
        113 => {
            assert!(game.bricks.carried.is_some());
            press(KeyF, West);
        }
        114 => {
            assert!(game.bricks.carried.is_none());
            println!("Plush and stacking checks passed ({device})");
            r.finished = true;
            return;
        }
        0 => {
            assert_eq!(menu.page, Page::Title);
            shoot("title");
        }
        1 => press(ArrowDown, DPadDown),
        2 => press(Enter, South),
        3 => {
            assert_eq!(menu.page, Page::Options);
            shoot("settings");
            press(Enter, South);
        }
        4 => press(ArrowDown, DPadDown),
        5 => press(Enter, South),
        6 => shoot("early-jump"),
        7 => press(ArrowUp, DPadUp),
        8 => press(Enter, South),
        9 => press(ArrowDown, DPadDown),
        10 => press(Enter, South),
        11 => press(Escape, East),
        12 => {
            if menu.page == Page::Title {
                press(Enter, South);
                r.wait = 50;
                return;
            }
            assert_eq!(menu.page, Page::Playing);
            let h = game.feet.y - crate::movement::BED;
            if !game.grounded {
                if r.peaks.len() == 4 && h < r.peak && !r.shot {
                    shoot("bounce");
                    r.shot = true;
                }
                r.peak = r.peak.max(h);
                return;
            }
            if r.peak > 0. {
                r.peaks.push(r.peak);
                r.peak = 0.;
            }
            if r.peaks.len() < 6 {
                if r.peaks.is_empty() {
                    shoot("bedroom");
                }
                press(Space, South);
                r.wait = 4;
                return;
            }
            println!("Mattress peak heights: {:?}", r.peaks);
            assert!(r.peaks[..5].windows(2).all(|a| a[1] > a[0] + 0.18));
            assert!((r.peaks[5] - r.peaks[4]).abs() < 0.05);
            r.peaks.clear();
            r.shot = false;
        }
        13 => {
            if !game.grounded {
                return;
            }
            let target = if r.pad {
                Interaction::Down
            } else {
                Interaction::Slide
            };
            if game.interaction() == Some(target) {
                press(KeyE, North);
            } else {
                next = false;
                if r.pad {
                    press(KeyA, DPadLeft);
                } else {
                    press(KeyD, DPadRight);
                }
            }
        }
        14 => {
            if game.riding().is_some() || game.feet.y > 0.1 {
                return;
            }
            shoot("rug");
        }
        15 => {
            if !r.pad {
                r.step = 20;
                return;
            }
            if game.feet.y < 0.96 {
                press(KeyW, DPadUp);
                next = false;
            } else {
                assert_eq!(game.riding(), Some(Interaction::Up));
                r.rung = Some(game.feet);
                r.wait = 18;
            }
        }
        16 => {
            assert_eq!(Some(game.feet), r.rung);
            shoot("ladder");
        }
        17 => {
            if game.feet.y > 0.56 {
                press(KeyS, DPadDown);
                next = false;
            } else {
                assert_eq!(game.riding(), Some(Interaction::Down));
            }
        }
        18 => {
            if game.riding().is_some() {
                press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(game.on_bed());
                assert_eq!(
                    game.interaction(),
                    Some(Interaction::Down),
                    "top {:?} grounded {}",
                    game.feet,
                    game.grounded
                );
            }
        }
        19 => {
            if game.on_bed() || game.riding().is_some() {
                press(KeyS, DPadDown);
                next = false;
            } else {
                assert_eq!(
                    game.interaction(),
                    Some(Interaction::Up),
                    "bottom {:?} grounded {}",
                    game.feet,
                    game.grounded
                );
            }
        }
        20 => {
            if z < 2.1 {
                press(KeyS, DPadDown);
            } else if x > -3.72 {
                press(KeyA, DPadLeft);
            } else if x < -3.98 {
                press(KeyD, DPadRight);
            } else {
                r.step = 60;
                return;
            }
            next = false;
        }
        60 => {
            if z > -3.16 {
                press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(game.crawling());
                r.wait = 25;
            }
        }
        61 => {
            shoot("den");
            press(Space, South);
        }
        62 => {
            assert!(game.grounded && game.crawling());
            if x < -3.10 {
                press(KeyD, DPadRight);
                next = false;
            }
        }
        63 => {
            assert!(game.crawling());
            shoot("den-side");
        }
        64 => {
            if z < 2.1 {
                press(KeyS, DPadDown);
                next = false;
            } else {
                assert!(!game.crawling());
                r.step = 21;
                return;
            }
        }
        21 => {
            if x < CAT_HOME.x - 0.04 {
                press(KeyD, DPadRight);
                next = false;
            }
        }
        22 => {
            if z > -1.54 {
                press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(
                    game.cat.position.distance(CAT_HOME) > 0.22,
                    "cat at {:?}, player {:?}",
                    game.cat.position,
                    game.feet
                );
                shoot("wooden-cat");
            }
        }
        23 => {
            if z < 2.1 {
                press(KeyS, DPadDown);
                next = false;
            }
        }
        24 => {
            if x < 3.98 {
                press(KeyD, DPadRight);
                next = false;
            }
        }
        25 => {
            if z > -1.0 {
                press(KeyW, DPadUp);
                next = false;
            } else {
                r.wait = 30;
            }
        }
        26 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            shoot("tent");
            r.wait = 8;
        }
        27 if r.browsed < Toy::ALL.len() => {
            let expected = Toy::ALL[Toy::ALL.len() - 1 - r.browsed];
            assert_eq!(game.interaction(), Some(Interaction::Pickup(expected)));
            press(KeyQ, LeftTrigger);
            r.browsed += 1;
            shoot(&format!("cycle-{:02}", r.browsed));
            r.wait = 7;
            return;
        }
        27 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            r.browsed = 0;
            press(KeyR, RightTrigger);
        }
        28 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Ina)));
            shoot("choose");
        }
        29 => press(KeyQ, LeftTrigger),
        30 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            press(KeyE, North);
        }
        31 => {
            assert_eq!(game.friends.held, Some(Toy::Cat));
            press(KeyE, North);
            r.wait = 32;
        }
        32 => {
            assert_eq!(game.goal, Goal::Hug);
            shoot("pink-cat");
        }
        33 => {
            if game.goal == Goal::Hug {
                return;
            }
            assert!(game.guide.is_none());
            press(KeyF, West);
        }
        34 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            press(KeyR, RightTrigger);
        }
        35 => assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Ina))),
        36 => {
            press(KeyE, North);
        }
        37 => {
            assert_eq!(game.goal, Goal::Carry);
            press(KeyE, North);
            r.wait = 38;
        }
        38 => {
            assert_eq!(game.goal, Goal::Hug);
            shoot("hug");
        }
        39 => {
            if game.goal != Goal::Follow {
                return;
            }
            if z < 0.7 {
                press(KeyS, DPadDown);
                next = false;
            }
        }
        40 => {
            assert_eq!(menu.page, Page::Playing);
            assert_eq!(game.goal, Goal::Follow);
            assert_eq!(game.friends.held, Some(Toy::Ina));
            press(KeyF, West);
        }
        41 => {
            assert!(game.friends.held.is_none());
            assert!(game.friends.placed[Toy::Ina as usize].is_some());
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Ina)));
            shoot("rug-ina");
        }
        42 => {
            if x > 0.46 {
                press(KeyA, DPadLeft);
                next = false;
            }
        }
        43 => {
            if game.interaction() == Some(Interaction::Leave) {
                press(KeyE, North);
            } else {
                press(KeyW, DPadUp);
                next = false;
            }
        }
        44 => {
            assert!(game.outside());
            assert_eq!(menu.page, Page::Playing);
            assert_eq!(game.friends.held, Some(Toy::Ina));
            r.wait = 45;
        }
        45 if r.pad => {
            shoot("garden");
            r.step = 80;
            return;
        }
        // Explore both sides without following the guide, then rejoin the path.
        80 => {
            if x > crate::garden::X - 8.32 {
                press(KeyA, DPadLeft);
                next = false;
            }
        }
        81 => {
            assert!(game.garden.cat_start.is_some());
            if z > 0.22 {
                press(KeyW, DPadUp);
                next = false;
            } else {
                shoot("hidden-path");
            }
        }
        82 => {
            if x < crate::garden::X - 5.8 {
                press(KeyD, DPadRight);
                next = false;
            } else {
                assert!(game.garden.carrot_start.is_some());
                r.wait = 23;
            }
        }
        83 => {
            shoot("carrot");
        }
        84 => {
            // Clear the east end of the hedge before turning towards the picnic.
            if x < crate::garden::X - 3.92 {
                press(KeyD, DPadRight);
                next = false;
            } else if z < 4.96 {
                press(KeyS, DPadDown);
                next = false;
            }
        }
        85 => {
            if x < crate::garden::X + 5.9 {
                press(KeyD, DPadRight);
                next = false;
            } else {
                assert!(game.garden.picnic_start.is_some());
                r.wait = 16;
            }
        }
        86 => shoot("picnic"),
        87 => {
            if z > 0.84 {
                press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(game.garden.frog_start.is_some());
                r.wait = 20;
            }
        }
        88 => shoot("frog"),
        89 => {
            if x > crate::garden::X + 0.10 {
                press(KeyA, DPadLeft);
                next = false;
            } else {
                assert!(
                    game.grounded && game.garden.lit == [None; 3],
                    "feet {:?} grounded {} buds {:?}",
                    game.feet,
                    game.grounded,
                    game.garden.lit
                );
                r.step = 46;
                r.wait = 7;
                return;
            }
        }
        45 => {
            if z > 5.32 && x > crate::garden::GATE.x - 0.04 {
                shoot("garden");
            }
            if x > crate::garden::X + 0.08 {
                press(KeyA, DPadLeft);
                next = false;
            } else if z > 1.3 {
                press(KeyW, DPadUp);
                next = false;
            }
        }
        46 => {
            assert!(game.grounded);
            press(Space, South);
        }
        47 => {
            if !game.grounded {
                return;
            }
            assert!(game.garden.lit[0].is_some());
            if x >= crate::garden::X {
                shoot("first-bud");
            }
            if x > crate::garden::X - 3.05 {
                press(KeyA, DPadLeft);
                next = false;
            }
        }
        48 => {
            if z > -1.65 {
                press(KeyW, DPadUp);
                next = false;
            }
        }
        49 => press(Space, South),
        50 => {
            if !game.grounded {
                return;
            }
            assert!(game.garden.lit[1].is_some());
            if x < crate::garden::X + 3.05 {
                press(KeyD, DPadRight);
                next = false;
            }
        }
        51 => press(Space, South),
        52 => {
            if !game.grounded {
                return;
            }
            assert!(game.garden.lit[2].is_some());
            r.wait = 22;
        }
        53 => {
            shoot("trail");
            r.wait = 70;
        }
        54 => {
            if !game.garden.complete(game.tick) {
                return;
            }
            shoot("stone");
        }
        55 => {
            if x > crate::garden::X + 0.12 {
                press(KeyA, DPadLeft);
                next = false;
            }
        }
        56 => {
            if z < 6.12 {
                press(KeyS, DPadDown);
                next = false;
            } else if x < crate::garden::GATE.x - 0.1 {
                press(KeyD, DPadRight);
                next = false;
            }
        }
        57 => {
            assert_eq!(game.interaction(), Some(Interaction::Return));
            press(KeyE, North);
        }
        58 => {
            assert!(!game.outside());
            if game.interaction() != Some(Interaction::Leave) {
                press(KeyW, DPadUp);
                next = false;
            } else {
                press(KeyE, North);
            }
        }
        59 => {
            assert!(game.outside() && game.garden.complete(game.tick));
            if x > crate::garden::X + 0.08 {
                press(KeyA, DPadLeft);
                next = false;
            } else if game.interaction() != Some(Interaction::Inspect) {
                press(KeyW, DPadUp);
                next = false;
            } else {
                r.step = 65;
                r.wait = 25;
                return;
            }
        }
        65 => {
            shoot("heart");
            r.wait = 7;
        }
        66 => {
            press(KeyE, North);
            r.film_frame = 0;
            r.pause_at = None;
            r.wait = if std::env::var_os("LEONIE_FILM").is_some() {
                0
            } else {
                32
            };
        }
        67 => {
            if let Some(age) = game.scene() {
                if std::env::var_os("LEONIE_FILM").is_some() && age / 5 >= r.film_frame {
                    shoot(&format!("frame-{:04}", r.film_frame));
                    r.film_frame += 1;
                    return;
                }
                if !mouse && std::env::var_os("LEONIE_FILM").is_none() && age >= 3920 {
                    match r.pause_at {
                        None => {
                            press(Escape, Start);
                            r.pause_at = Some(age);
                            r.wait = 22;
                            return;
                        }
                        Some(t) if menu.page == Page::Pause => {
                            assert_eq!(t, age, "story clock advanced during pause");
                            println!("Pause held the hug at {age} ticks");
                            press(Escape, Start);
                            r.wait = 5;
                            return;
                        }
                        Some(t) => assert!(age > t, "failed to resume"),
                    }
                }
                let shots = [
                    (365, "glow"),
                    (840, "band"),
                    (1010, "bloom"),
                    (1400, "stir"),
                    (2010, "sneeze"),
                    (2450, "ina"),
                    (3200, "wish"),
                    (3970, "hugback"),
                ];
                if let Some(&(tick, name)) = shots.get(r.story_shot)
                    && age >= tick
                {
                    shoot(name);
                    r.story_shot += 1;
                }
                return;
            }
            assert!(game.awake() && game.friends.held.is_none());
            assert!(pointer.profiles.resume().awake());
            let mut restored = pointer.profiles.reload().resume();
            assert!(restored.awake());
            restored.start_scene();
            assert!(restored.scene().is_none() && restored.heart.release.is_none());
            // The benchmark ends with the persisted awakening. The regular
            // route continues through a separate magic pulse and another hug.
            if windowed_timing() && std::env::var_os("LEONIE_SCENE_TEST").is_some() {
                println!("R0_AWAKENING_COMPLETE");
                r.finished = true;
                return;
            }
            r.wait = 100;
        }
        68 => {
            press(KeyF, West);
            r.wait = 22;
        }
        69 => {
            assert!(
                game.heart
                    .pulse
                    .is_some_and(|(start, _)| game.tick - start < 140)
            );
            shoot("pulse");
            r.wait = 28;
        }
        70 => {
            if game.magic.acting(game.tick) {
                return;
            }
            press(KeyE, North);
            r.wait = 35;
        }
        71 => {
            assert_eq!(game.goal, Goal::Hug);
            shoot("another-hug");
            r.wait = 12;
        }
        72 => {
            println!(
                "Finished route using {}",
                if mouse {
                    "simulated mouse clicks"
                } else if r.pad {
                    "injected gamepad buttons"
                } else {
                    "injected keyboard buttons"
                }
            );
            if r.pad || mouse {
                r.samples.sort_by(f32::total_cmp);
                let n = r.samples.len();
                println!(
                    "{} frame samples, median {:.2} ms, p95 {:.2} ms",
                    n,
                    r.samples[n / 2],
                    r.samples[n * 95 / 100]
                );
                r.finished = true;
                return;
            }
            r.pad = true;
            menu.open(Page::Title);
            pointer.profiles.progress = default();
            r.story_shot = 0;
            r.browsed = 0;
            r.step = 0;
            r.wait = 35;
            return;
        }
        _ => unreachable!(),
    }
    if next {
        println!("step {} position {:?}", r.step, game.feet);
        r.step += 1;
        r.wait = r.wait.max(5);
    }
}

/// Stand still on the slide, ride it, run up again and ride once more.
fn slide_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    pad: &mut Gamepad,
    shoot: &mut impl FnMut(&str),
) {
    use crate::movement::{EDGE, SLIDE};
    let down = game.feet.z - EDGE;
    let stick = match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::default();
            game.feet = vec3(SLIDE + 0.45, crate::movement::BED + 0.01, EDGE - 0.5);
            game.previous = game.feet;
            r.wait = 40;
            r.step = 1;
            0.
        }
        // Off the bed, stop near the outer edge of the slope
        1 if down < 0.7 => -0.6,
        // Up from the rug
        5 if down > 0.9 => 1.,
        1 | 5 => {
            shoot(if r.step == 1 { "stand" } else { "up" });
            r.step += 1;
            0.
        }
        2 | 6 if game.slide_progress().is_some() => {
            r.step += 1;
            r.wait = 14;
            0.
        }
        3 | 7 => {
            shoot(if r.step == 3 { "ride" } else { "again" });
            r.step += 1;
            0.
        }
        4 | 8 if game.riding().is_none() => {
            assert!(game.feet.y < 0.03 && down > 3.5, "{:?}", game.feet);
            shoot("landed");
            r.wait = 30;
            r.step += 1;
            0.
        }
        9 => {
            println!("Slide passed: stand, sit, ride, run up, ride again");
            r.finished = true;
            0.
        }
        _ => 0.,
    };
    if r.step > 1 {
        assert!(!game.airborne(), "Lost the ground at {:?}", game.feet);
    }
    pad.analog_mut().set(GamepadAxis::LeftStickY, stick);
}

/// Every toy behind the rose arch, from the first step through it to a cake.
// Four visits per input device, alternating tips on and off. Reuse the
// normal route to select a mould, bake, decorate and jump on the cake.
fn stomp_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    let awake = r.browsed % 4 >= 2;
    match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(awake);
            game.feet = crate::garden::at(18.9, 0.01, 2.95);
            game.previous = game.feet;
            if !awake {
                game.friends.put_down(
                    game.feet,
                    std::f32::consts::PI,
                    game.cat.position,
                    &game.bricks,
                );
                assert!(game.friends.held.is_none());
            }
            r.wait = 35;
            r.step = 56;
            return (Vec2::ZERO, None);
        }
        67 => r.step = 78,
        79 => {
            assert_eq!(game.awake(), awake);
            assert!(game.can_stomp());
            if r.browsed == 0 {
                shoot("stampfen");
            }
        }
        80 => {
            assert!(game.grounded && game.magic.impact.is_some());
            assert!(game.playground.sand.cakes.iter().all(|c| c.mould != 2));
            println!(
                "Stomp passed: {} awake={awake} tips={}",
                ["mouse", "keys", "pad"][r.browsed / 4],
                r.browsed.is_multiple_of(2)
            );
            r.browsed += 1;
            r.finished = r.browsed == 12;
            r.step = 0;
            return (Vec2::ZERO, None);
        }
        _ => {}
    }
    let first = r.browsed == 0;
    playground_route(r, game, menu, &mut |name| {
        if first {
            shoot(name);
        }
    })
}

fn playground_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    use crate::playground::{CHUTE, DECK, Fun, Play::*, TOWER, on_deck, sand};
    use GamepadButton::*;
    let here = crate::playground::local(game.feet);
    let to = |x: f32, z: f32| {
        let way = vec2(x, z) - here;
        (way.length() > 0.12).then(|| way.normalize() * 0.95)
    };
    let kind = game.play_ride().map(|ride| ride.kind);
    let mut stick = Vec2::ZERO;
    let mut press = None;
    let mut next = false;
    // Walks to a spot, then goes on.
    let mut walk = |x: f32, z: f32, next: &mut bool| match to(x, z) {
        Some(way) => stick = way,
        None => *next = true,
    };
    let deck = TOWER.xz() - vec2(crate::garden::X, crate::garden::Z);
    if r.frame.is_multiple_of(1000) {
        println!("Step {} at {here:?}, {kind:?}", r.step);
    }
    let swing = game.playground.swings[0];
    match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(true);
            game.feet = crate::garden::at(8.0, 0.01, -0.3);
            game.previous = game.feet;
            r.wait = 50;
            next = true;
        }
        1 => walk(9.5, -0.3, &mut next),
        2 => walk(11.6, -1.5, &mut next),
        3 => {
            assert!(game.at_playground());
            shoot("eingang");
            next = true;
        }
        4 => walk(12.4, 0.8, &mut next),
        5 => walk(12.7, 3.05, &mut next),
        6 if game.interaction() != Some(Interaction::Play(Swing(0))) => stick.x = 0.9,
        6 | 30 => {
            press = Some(North);
            r.wait = 40;
            next = true;
        }
        7 if swing.reach() < 0.95 => stick.x = 0.95 * swing.rate.signum(),
        7 => {
            assert_eq!(kind, Some(Swing(0)));
            assert!(game.playground.ina_on(Fun::Swing(1)));
            shoot("schaukel");
            next = true;
        }
        8 if swing.angle < 0.45 || swing.rate < 1.2 => stick.x = 0.95 * swing.rate.signum(),
        8 => {
            press = Some(South);
            r.wait = 14;
            next = true;
        }
        9 => {
            assert!(game.playground.leapt.is_some() && !game.grounded);
            shoot("flug");
            next = true;
        }
        10 if !game.grounded => {}
        10 => {
            println!("Leapt to {here:?}");
            assert!(here.x > 14.6);
            next = true;
        }
        11 => walk(17.4, 0.4, &mut next),
        12 => walk(16.6, -0.9, &mut next),
        // Walking on is enough to climb.
        13 | 25 if !on_deck(game.feet) || kind.is_some() => {
            stick.y = -0.95;
            if (1.0..1.05).contains(&game.feet.y) {
                shoot(if r.step == 13 { "leiter" } else { "netz" });
            }
        }
        13 | 25 => next = true,
        14 => walk(deck.x + 0.6, deck.y - 0.45, &mut next),
        15 if kind.is_none() => {
            assert_eq!(
                game.interaction(),
                Some(Interaction::Play(Rails { home: false }))
            );
            press = Some(North);
            r.wait = 70;
            next = true;
        }
        16 | 20 if kind.is_some() => {
            stick.x = if r.step == 16 { 0.95 } else { -0.95 };
            if (19.5..19.6).contains(&here.x) {
                shoot(if r.step == 16 { "hangeln" } else { "zurueck" });
            }
        }
        16 | 20 if !game.grounded => {}
        16 => {
            assert!(here.x > 20.5 && game.feet.y < 0.1, "{:?}", game.feet);
            r.wait = 20;
            next = true;
        }
        17 | 18 => next = true,
        19 if game.interaction() != Some(Interaction::Play(Rails { home: true })) => {
            stick = to(21.0, -3.2).unwrap_or(Vec2::X * 0.9);
        }
        19 => {
            press = Some(North);
            r.wait = 80;
            next = true;
        }
        20 => {
            assert!(on_deck(game.feet), "{:?}", game.feet);
            next = true;
        }
        21 => walk(deck.x + 0.55, deck.y + 0.5, &mut next),
        22 if kind != Some(Pole) => stick.x = 0.95,
        22 => {
            r.wait = 32;
            next = true;
        }
        23 => {
            shoot("stange");
            next = true;
        }
        24 if kind.is_some() => {}
        24 => {
            assert!(game.feet.y < 0.1);
            let way = to(17.8, -0.55);
            stick = way.unwrap_or_default();
            next = way.is_none();
        }
        26 => walk(deck.x - 0.6, deck.y, &mut next),
        27 if kind != Some(Chute) => stick.x = -0.95,
        27 => {
            r.wait = 45;
            next = true;
        }
        28 => {
            shoot("rutsche");
            next = true;
        }
        29 if kind.is_some() || !game.grounded => {}
        29 => {
            println!("Slid to {here:?}");
            assert!(here.x < 12.2 && game.feet.y < 0.1);
            let mark = r.browsed;
            r.browsed += 1;
            // Up the slide: half the way with a rest, then to the top.
            r.step = if mark == 0 { 40 } else { 50 };
        }
        40 => walk(11.7, deck.y, &mut next),
        41 if here.x < 13.9 => {
            stick.x = 0.95;
            assert!(!game.airborne() || game.feet.y < 0.4, "{:?}", game.feet);
        }
        41 if kind != Some(Chute) => {}
        41 => {
            println!("Sat down at {here:?}");
            r.wait = 10;
            r.step = 28;
        }
        50 => walk(11.7, deck.y, &mut next),
        51 if !on_deck(game.feet) => stick.x = 0.95,
        51 => {
            println!("Ran up to the deck, {} parts", CHUTE.len());
            shoot("oben");
            next = true;
        }
        52 => walk(deck.x - 0.6, deck.y + 0.5, &mut next),
        53 if on_deck(game.feet) || kind.is_some() => stick.y = 0.95,
        53 => {
            assert!(game.feet.y < DECK);
            next = true;
        }
        54 => walk(17.4, 1.2, &mut next),
        55 => walk(18.9, 2.95, &mut next),
        56 => walk(18.9, 3.6, &mut next),
        57..=59 => {
            press = Some(RightTrigger);
            r.wait = 14;
            next = true;
        }
        60 => {
            assert_eq!(game.interaction(), Some(Interaction::Play(Bake)));
            shoot("foermchen");
            press = Some(North);
            r.wait = 26;
            next = true;
        }
        61 => {
            shoot("backen");
            next = true;
        }
        62 | 64 | 66 if kind.is_some() => {}
        62 | 64 => {
            assert_eq!(game.interaction(), Some(Interaction::Play(Adorn)));
            press = Some(North);
            r.wait = 12;
            next = true;
        }
        63 | 65 => next = true,
        66 => {
            let cake = game.playground.sand.cakes[0];
            assert_eq!((cake.mould, cake.deco), (2, 2));
            shoot("kuchen");
            next = true;
        }
        67 => walk(18.65, 3.6, &mut next),
        // Turn towards a glittering spot.
        68 => {
            stick = vec2(-0.45, 0.0);
            r.wait = 0;
            next = here.x < 18.2;
        }
        69..=71 => {
            press = Some(LeftTrigger);
            r.wait = 14;
            next = true;
        }
        72 => walk(17.75, 4.1, &mut next),
        73 => {
            stick.y = 0.6;
            next = here.y > 4.2;
        }
        74 => {
            assert_eq!(game.interaction(), Some(Interaction::Play(Dig)));
            press = Some(North);
            r.wait = 75;
            next = true;
        }
        75 => {
            assert_eq!(game.playground.sand.found.count_ones(), 1);
            shoot("schatz");
            r.wait = 130;
            next = true;
        }
        76 => {
            shoot("schale");
            next = true;
        }
        77 => walk(18.9, 3.6, &mut next),
        78 => {
            press = Some(South);
            r.wait = 14;
            next = true;
        }
        79 => {
            press = Some(East);
            r.wait = 30;
            next = true;
        }
        80 => {
            let left = &game.playground.sand.cakes;
            assert!(left.iter().all(|c| c.mould != 2), "{left:?}");
            next = true;
        }
        81 => walk(18.9, 2.0, &mut next),
        82 => walk(16.4, 2.6, &mut next),
        // Ina does not wait for ever.
        83 if !game.playground.ina_on(Fun::Swing(1)) => {}
        83 => {
            r.wait = 200;
            next = true;
        }
        84 => {
            shoot("ina");
            println!(
                "Playground passed, {} treasure kinds",
                sand::TREASURES.len()
            );
            r.finished = true;
        }
        _ => panic!("Step {} at {here:?}, {kind:?}", r.step),
    }
    if next {
        r.step += 1;
    }
    (stick, press)
}
/// Two visits to the bedroom: the owl comes off its sheet with the camera, sits
/// down, moves on, and is a picture again in the garden. The second time it
/// flies while Leonie plays on.
fn owl_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    mouse: bool,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    use GamepadButton::*;
    let mut stick = Vec2::ZERO;
    let mut press = None;
    let mut next = true;
    let put = |game: &mut Journey, feet: Vec3| {
        game.feet = feet;
        game.previous = feet;
        game.heart.companion = feet + vec3(0.88, 0.58, 0.);
    };
    if r.frame.is_multiple_of(600) {
        println!("Step {} at {:?}", r.step, game.feet);
    }
    if r.wait > 0 {
        r.wait -= 1;
        return (stick, press);
    }
    match r.step {
        0 | 7 => {
            if r.step == 0 {
                menu.open(Page::Playing);
                *game = Journey::checkpoint(true);
            }
            put(game, crate::garden::GATE.with_y(0.01));
            r.wait = 60;
        }
        1 | 8 => {
            assert!(game.outside() && game.bird(0.).is_none());
            press = Some(North);
            r.wait = 20;
        }
        // The picture blinks, and she can walk all the while.
        2 => {
            assert!(!game.outside() && !game.on_stage() && game.bird(0.).is_none());
            if game.paper_blink(0.) > 0.9 && !std::mem::replace(&mut r.shot, true) {
                shoot("blinzelt");
            }
            next = game.owl_waits();
            if next {
                assert!(std::mem::take(&mut r.shot), "It never blinked");
                shoot("wartet");
                r.wait = 30;
            }
        }
        3 => {
            press = Some(West);
            r.wait = 30;
        }
        // The first flight, with a break in the middle
        4 => {
            next = false;
            match game.owl_scene() {
                Some(t) if menu.page == Page::Pause => {
                    assert_eq!(r.pause_at, Some(t), "The owl flew on during the break");
                    shoot("pause");
                    if mouse {
                        menu.open(Page::Playing);
                    } else {
                        press = Some(Start);
                    }
                    r.wait = 5;
                    r.shot = true;
                }
                Some(t) if t >= 330 && r.pause_at.is_none() => {
                    press = Some(Start);
                    r.pause_at = Some(t);
                    r.wait = 40;
                }
                Some(t) => {
                    // The stick rests during a scene. The mouse steers by Leonie's feet,
                    // and in the first pictures she is out of sight.
                    if !mouse {
                        stick = Vec2::X;
                    }
                    if t / 90 >= r.film_frame {
                        shoot(&format!("flug{}", t / 90));
                        r.film_frame = t / 90 + 1;
                    }
                }
                None => {
                    assert!(std::mem::take(&mut r.shot), "No break");
                    assert!(game.bird(0.).is_some() && !game.on_stage());
                    r.rung = game.bird(0.).map(|b| b.place.translation);
                    shoot("sitzt");
                    r.wait = 60;
                    next = true;
                }
            }
        }
        // Another wave, and it takes another perch.
        5 => {
            press = Some(West);
            r.wait = 500;
        }
        6 => {
            let at = game.bird(0.).expect("It vanished").place.translation;
            assert!(
                at.distance(r.rung.take().unwrap()) > 1.,
                "It stayed at {at}"
            );
            shoot("weiter");
            put(game, crate::movement::EXIT.with_y(0.01) + Vec3::Z * 0.8);
            r.wait = 40;
            r.step = 20;
            next = false;
        }
        20 => {
            press = Some(North);
            r.wait = 60;
            r.step = 6;
        }
        9 => {
            assert!(!game.outside() && !game.owl_waits() && game.glance() == 0.);
            press = Some(West);
            r.wait = 30;
        }
        // Now she runs about while it flies.
        10 => {
            assert!(!game.on_stage(), "The second visit must not hold her");
            r.browsed += 1;
            stick = Vec2::Y;
            if r.browsed == 1 {
                r.rung = Some(game.feet);
            }
            if r.browsed.is_multiple_of(120) {
                shoot(&format!("nochmal{}", r.browsed / 120));
            }
            next = r.browsed == 60 * 8;
        }
        _ => {
            assert!(game.bird(0.).is_some(), "It never came");
            assert!(
                game.feet.distance(r.rung.unwrap()) > 1.,
                "She could not walk"
            );
            r.finished = true;
            println!("Owl passed");
        }
    }
    if next {
        r.step += 1;
    }
    (stick, press)
}

/// Climbs the Heart Tree like a child: falls a few times, gets help, floats
/// back to the resting place, reaches the nest and goes home.
fn climb_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    mouse: bool,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    use crate::{
        climb::{REST, TOP, perch},
        glade,
    };
    use GamepadButton::*;
    let here = game.feet;
    let (keys, tap) = (!r.pad && !mouse, r.frame);
    // A direction of the island as the stick on the screen
    let steer = |way: Vec3, slow: bool| {
        let v = Quat::from_rotation_y(-game.look.bearing()) * way.with_y(0.);
        let v = v.xz() * if slow { 2.5 } else { 1. };
        let v = v.clamp_length_max(0.95);
        if !keys {
            return v;
        }
        let part = (tap % 8) as f32 / 8. + 0.03;
        Vec2::from_array(
            v.to_array()
                .map(|a| if a.abs() > part { a.signum() } else { 0. }),
        )
    };
    let on = game.climb.on;
    let mut stick = Vec2::ZERO;
    let mut press = None;
    let mut next = false;
    if r.frame.is_multiple_of(600) {
        println!("Step {} at {here:?} on {on:?}", r.step);
    }
    // Falls so often from the blossom in the middle of the first half
    const FALLS: usize = 5;
    const SLIP: usize = 2;
    match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(true);
            game.passage.island = true;
            game.lumies.saved = 1;
            // Close enough to wake the tree
            game.feet = crate::portal::CENTER + vec3(0., 0.01, 0.05);
            game.previous = game.feet;
            game.heart.companion = game.feet + vec3(0.88, 0.58, 0.);
            r.wait = 40;
            next = true;
        }
        1 => {
            assert!(game.perches().is_empty());
            press = Some(West);
            r.wait = 170;
            next = true;
        }
        // The scene at the trunk with a break in the middle
        2 if !game.passage.luna => match game.meeting() {
            Some(t) if menu.page == Page::Pause => {
                assert_eq!(r.pause_at, Some(t), "The scene went on during the break");
                shoot("szene-pause");
                if mouse {
                    menu.open(Page::Playing);
                } else {
                    press = Some(Start);
                }
                r.wait = 5;
                r.shot = true;
                println!("Break at {t} ticks");
            }
            Some(t) if t >= 1230 && r.pause_at.is_none() => {
                press = Some(Start);
                r.pause_at = Some(t);
                r.wait = 40;
            }
            Some(t) => {
                stick = Vec2::X; // The stick rests during a scene.
                if t / 160 >= r.film_frame {
                    shoot(&format!("szene{:02}", t / 160));
                    r.film_frame = t / 160 + 1;
                }
            }
            None => {}
        },
        2 | 3 => {
            assert!(std::mem::take(&mut r.shot) || r.step == 3, "No break");
            shoot(if r.step == 2 { "blueten" } else { "weg" });
            r.film_frame = 0;
            r.wait = 120;
            next = true;
        }
        // Up, and the browsed counter says how often she has fallen.
        4 if let Some(t) = game.moving() => {
            assert_eq!((on, r.browsed), (Some(REST), FALLS));
            stick = Vec2::X;
            r.holding = None;
            if t / 100 >= r.film_frame {
                shoot(&format!("haus{}", t / 100));
                r.film_frame = t / 100 + 1;
            }
        }
        4 => {
            let goal = match game.climb.next() {
                Some(i) if r.browsed < FALLS && i > SLIP => None,
                Some(i) if i == REST + 2 && r.browsed == FALLS => None,
                next => next,
            };
            match goal {
                _ if game.climb.lifted() => {
                    if r.story_shot == 0 {
                        shoot("wind");
                    }
                    r.story_shot += 1;
                    r.holding = None;
                }
                None if on == Some(TOP) => {
                    r.holding = None;
                    r.wait = 90;
                    next = true;
                }
                None => {
                    // Steps off to the outside.
                    let i = if r.browsed < FALLS { SLIP } else { REST + 1 };
                    let out = (perch(i).at - crate::portal::TREE).with_y(0.);
                    stick = steer(out.normalize(), false);
                    r.shot = true;
                }
                Some(i) => {
                    if std::mem::take(&mut r.shot) {
                        r.browsed += 1;
                        println!("Fall {} ends at {here:?}, next {i}", r.browsed);
                        assert_eq!(game.climb.shown().is_some(), (3..=5).contains(&r.browsed));
                        if r.browsed == 4 || r.browsed == 5 {
                            r.wait = 130;
                            r.rung = Some(here);
                        }
                    } else if r.rung.take().is_some() {
                        shoot(if r.browsed == 4 { "ina" } else { "hilfe" });
                    }
                    // Two gaps need the second jump and the hat.
                    let trick = matches!(i, 4 | 8);
                    let way = perch(i).at - here;
                    stick = steer(way, true);
                    if game.grounded {
                        r.holding = None;
                        r.peaks.push(0.);
                        let far = way.xz().length();
                        if r.peaks.len() > 6 && (on.is_some() || far < 2.) {
                            if let Some(i) = on {
                                println!("Jump from {i} at frame {}", r.frame);
                                shoot(&format!("stufe{i}"));
                            }
                            press = Some(South);
                            r.peaks.clear();
                            r.peak = 1.;
                        }
                    } else if trick && r.peak == 1. && game.vertical_speed() < 0.3 {
                        press = Some(South);
                        r.holding = Some(KeyCode::Space);
                        r.peak = 0.;
                    }
                }
            }
        }
        5 => {
            println!("Nest reached at frame {}", r.frame);
            assert_eq!(game.climb.best, TOP + 1);
            assert!(r.story_shot > 0, "The wind never came");
            shoot("nest");
            assert_eq!(game.interaction(), Some(Interaction::Hug));
            assert!(game.passage.home && r.film_frame > 5, "No house");
            // The magic wakes the bud for a moment and nothing more.
            press = Some(West);
            r.film_frame = 0;
            r.wait = 70;
            next = true;
        }
        6 if game.sleepy().is_none() => {
            if game.glimmer(0.) > 0.8 && r.film_frame == 0 {
                shoot("glimmen");
                r.film_frame = 1;
            }
        }
        6 => {
            assert!(r.film_frame > 0 && !game.passage.gate);
            assert_eq!(game.interaction(), Some(Interaction::Hug));
            r.wait = 40;
            if r.film_frame == 1 {
                shoot("knospe");
                r.film_frame = 2;
            } else if game.glimmer(0.) == 0. {
                press = Some(North);
                r.film_frame = 0;
                r.wait = 60;
                next = true;
            }
        }
        7 if let Some(t) = game.opening() => {
            stick = Vec2::X;
            if t / 160 >= r.film_frame {
                shoot(&format!("tor{}", t / 160));
                r.film_frame = t / 160 + 1;
            }
        }
        7 if !game.passage.gate => assert_eq!(game.goal, Goal::Hug),
        7 if game.goal == Goal::Hug || game.interaction() != Some(Interaction::Hug) => {}
        // Through the blossom, twice. The clearing has its own steps.
        7 if r.film_frame < 500 => {
            r.wait = 30;
            r.film_frame = 0;
            r.step = 20;
        }
        // Over the edge in front and softly down to the grass
        7 if on == Some(TOP) => stick = steer(Vec3::Z, false),
        7 => {
            r.film_frame = 0;
            next = true;
        }
        8 if !game.grounded => {
            assert!(!game.climb.lifted());
            if (2.0..2.03).contains(&here.y) {
                shoot("hinab");
            }
            stick = steer(crate::portal::LAND - here, true);
        }
        8 => {
            assert!(here.y < 0.03 || on.is_some(), "{here:?}");
            next = true;
        }
        // With the warm wind up once more, and down again
        9 if game.rising() => {
            r.holding = None;
            stick = Vec2::X;
            if here.y > 4. && r.film_frame < 99 {
                shoot("aufwind");
                r.film_frame = 99;
            }
        }
        9 if r.film_frame == 99 && on == Some(TOP) => {
            shoot("oben");
            r.film_frame = 100;
            r.wait = 90;
        }
        9 if r.film_frame == 100 && on == Some(TOP) => stick = steer(Vec3::Z, false),
        9 if r.film_frame == 100 && !game.grounded => {
            stick = steer(crate::portal::LAND - here, true);
        }
        9 if r.film_frame == 100 => next = true,
        9 if here.xz().distance(crate::gate::WIND.xz()) > 0.35 => {
            stick = steer(crate::gate::WIND - here, true);
        }
        9 => {
            assert_eq!(game.interaction(), Some(Interaction::Wind));
            shoot("windkreis");
            press = Some(North);
            r.wait = 20;
        }
        10 if !game.grounded || here.xz().distance(crate::portal::BACK.xz()) > 0.35 => {
            stick = steer(crate::portal::BACK - here, true);
        }
        10 => {
            assert_eq!(game.interaction(), Some(Interaction::BackGarden));
            press = Some(North);
            r.wait = 60;
            next = true;
        }
        20 | 28 if game.passing().is_none() => {
            if game.gate_title().is_some() && r.film_frame == 0 {
                shoot("hinein");
                r.film_frame = 1;
            }
            stick = steer(crate::gate::GATE - here, true);
        }
        25 if game.passing().is_none() => {
            // First in front of the blossom, then into it
            let near = here.distance(glade::DOOR) < 2.3;
            if near && r.film_frame == 0 {
                shoot("heimweg");
                r.film_frame = 1;
                r.wait = 20;
            }
            let ahead = Quat::from_rotation_y(glade::DOOR_YAW) * Vec3::Z;
            let front = if near { 0. } else { 1.9 };
            stick = steer(glade::DOOR + ahead * front - here, true);
        }
        20 | 25 | 28 => {
            // The stick is still held on the other side, and she stays there.
            r.film_frame = 0;
            r.story_shot = 0;
            next = true;
        }
        21 | 26 | 29 => {
            stick = Vec2::NEG_Y;
            if let Some(t) = game.passing() {
                if t / 30 >= r.film_frame && r.step != 29 {
                    let name = ["hin", "her"][usize::from(r.step == 26)];
                    shoot(&format!("{name}{}", t / 30));
                    r.film_frame = t / 30 + 1;
                }
            } else {
                assert_eq!(game.passage.glade, r.step != 26);
                r.story_shot += 1;
                if r.story_shot > 90 {
                    r.story_shot = 0;
                    r.film_frame = 0;
                    r.wait = 20;
                    stick = Vec2::ZERO;
                    next = true;
                }
            }
        }
        22 if game.passage.bear && game.listening().is_none() => {
            shoot("ruhe");
            r.film_frame = 0;
            r.wait = 60;
            next = true;
        }
        22 => match game.listening() {
            Some(t) => {
                stick = Vec2::X;
                if t / 120 >= r.film_frame {
                    shoot(&format!("baer{}", t / 120));
                    r.film_frame = t / 120 + 1;
                }
            }
            None => {
                if r.film_frame == 0 {
                    shoot("lichtung");
                    r.film_frame = 1;
                }
                stick = steer(glade::HILL - here, true);
            }
        },
        // From flower to flower around the hill, and all of them wake up.
        23 if r.story_shot < glade::FLOWERS => {
            let at = glade::flower(r.story_shot).at - glade::CENTER;
            let goal = glade::CENTER + at * 0.72;
            if here.xz().distance(goal.xz()) > 0.4 {
                stick = steer(goal - here, true);
            } else {
                press = Some(West);
                r.story_shot += 1;
                r.wait = if r.story_shot == 4 { 90 } else { 40 };
                r.shot = r.story_shot == 4;
            }
        }
        23 => {
            if game.chorus(0.).is_some_and(|t| t > 260.) {
                assert_eq!(game.bloomed(), glade::FLOWERS);
                shoot("blumen");
                r.story_shot = 0;
                next = true;
            }
        }
        // Onto the soft back: he sighs, and she slides down again.
        24 if r.story_shot < 3 => {
            stick = steer(glade::HILL - here, true);
            if game.grounded {
                r.holding = None;
                r.peaks.push(0.);
                if r.peaks.len() > 30 {
                    r.peaks.clear();
                    press = Some(South);
                    r.story_shot += 1;
                }
            } else if (1.2..1.3).contains(&here.y) && r.film_frame == 0 {
                shoot("moos");
                r.film_frame = 1;
            }
        }
        24 if !game.grounded => {}
        24 if r.story_shot == 3 => {
            assert!(here.y < 0.02, "{here:?}");
            assert_eq!(game.interaction(), Some(Interaction::Hug));
            press = Some(North);
            r.story_shot = 4;
            r.wait = 60;
        }
        24 if r.story_shot == 4 => {
            assert_eq!(game.goal, Goal::Hug);
            shoot("lichtung-kuscheln");
            r.story_shot = 5;
        }
        24 if game.goal == Goal::Hug => {}
        24 => {
            r.film_frame = 0;
            next = true;
        }
        27 => {
            assert_eq!(on, Some(TOP));
            assert!(game.passage.bear && game.grounded);
            shoot("zurueck");
            r.film_frame = 1;
            r.wait = 40;
            next = true;
        }
        // The second visit: no scene, and the flowers sleep again.
        30 => {
            assert!(game.leaf(0, 0.).is_none() && game.bloomed() == 0);
            shoot("wieder");
            r.step = 31;
        }
        31 if game.passing().is_none() && game.passage.glade => {
            assert!(game.listening().is_none());
            stick = steer(glade::DOOR - here, true);
        }
        31 if game.passing().is_some() => {}
        31 => {
            println!("Clearing passed at frame {}", r.frame);
            r.film_frame = 500;
            r.wait = 40;
            r.step = 7;
        }
        11 => {
            assert!(game.passage.home && game.passage.gate);
            assert!(!game.at_tree() && game.climb.best == 0);
            shoot("garten");
            println!("Climb passed");
            r.finished = true;
        }
        _ => panic!("Step {} at {here:?}", r.step),
    }
    if next {
        r.step += 1;
    }
    (stick, press)
}
/// The key with the same meaning as a button of the controller
/// Plays hide and seek and tag in both roles, like a child who knows the way and
/// opens every door on it. LEONIE_SEED changes the hiding places.
fn games_route(
    r: &mut Run,
    area: &str,
    game: &mut Journey,
    menu: &mut Menu,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    use crate::games::{
        Phase, Sport,
        path::{Area, Ground},
        rooms::{Room, door_between, slips_through},
        spots,
    };
    use GamepadButton::*;
    let seed: usize = std::env::var("LEONIE_SEED").map_or(0, |s| s.parse().unwrap());
    // Tag comes first, because hide and seek can end in any room.
    let sports: &[Sport] = match area {
        "room" | "home" => &[Sport::Hide; 2],
        "house" => &[Sport::Hide; 12],
        _ => &[Sport::Tag, Sport::Tag, Sport::Hide, Sport::Hide],
    };
    let here = game.feet.xz();
    let [pad, mouse] = ["PAD", "MOUSE"].map(|n| std::env::var(format!("LEONIE_{n}_TEST")).is_ok());
    let (keys, tap) = (!pad && !mouse, r.frame);
    let round = r.step / 3;
    let sport = sports[round.min(sports.len() - 1)];
    let to = |goal: Vec2| -> (Vec2, Option<GamepadButton>) {
        let ground = match sport {
            Sport::Hide => Area::Everywhere,
            Sport::Tag => Area::Garden,
        };
        let ground = Ground::new(ground, game);
        let way = ground.way(here, goal).unwrap_or_default();
        // Doors on the next steps
        let (mut from, mut walked) = (here, 0.);
        for &p in &way {
            let knock = tap.is_multiple_of(20).then_some(North);
            let reach = |at: Vec2| walked + from.distance(at) < 1.;
            if let Some((door, at)) = door_between(from, p)
                && reach(at)
            {
                if game.home.amount(door) < 1. {
                    let shut = game.interaction() == Some(Interaction::Door(door));
                    return (Vec2::ZERO, knock.filter(|_| shut && !game.home.open(door)));
                }
                // The map is coarser than the frame, so she keeps away from it.
                let aside = -door.measure(at).x;
                if aside.abs() > door.width() * 0.5 - 0.4 {
                    let along = if door.sideways() { Vec2::Y } else { Vec2::X };
                    return (along * aside.signum() * 0.95, None);
                }
            }
            if slips_through(from, p) && here.distance(crate::movement::EXIT.xz()) < 1.2 {
                let on = matches!(
                    game.interaction(),
                    Some(Interaction::Leave | Interaction::Return)
                );
                if on {
                    return (Vec2::ZERO, knock);
                }
            }
            walked += from.distance(p);
            from = p;
        }
        let next = way.iter().find(|p| p.distance(here) > 0.2);
        let v = next.map_or(Vec2::ZERO, |p| (p - here).normalize() * 0.95);
        if keys {
            // Keys only know eight directions, so the flat angles come in short taps.
            let part = (tap % 8) as f32 / 8. + 0.01;
            // A corner of a wall stops her when she is only a few centimetres off.
            let off = next.map_or(Vec2::ZERO, |p| p - here);
            let tapped = |a: f32, off: f32| {
                let nudge = tap.is_multiple_of(8) && off.abs() > 0.04;
                if a.abs() > part || nudge {
                    off.signum()
                } else {
                    0.
                }
            };
            return (vec2(tapped(v.x, off.x), tapped(v.y, off.y)), None);
        }
        (v, None)
    };
    let mut stick = Vec2::ZERO;
    let mut press = None;
    if r.frame.is_multiple_of(900) {
        let phase = game
            .games
            .round
            .as_ref()
            .map(|r| (r.sport, r.leads, r.phase));
        println!(
            "Step {} at {} in the {:?}, {phase:?}, Ina at {}, {:?} {:?} {:?}",
            r.step,
            game.feet,
            Room::of(here),
            game.heart.companion,
            game.goal,
            game.riding(),
            game.led()
        );
    }
    let again = r.step.is_multiple_of(3) && r.step > 0;
    let nth_of_sport = sports[..round.min(sports.len())]
        .iter()
        .filter(|s| **s == sport)
        .count();
    let leads = nth_of_sport.is_multiple_of(2);
    match r.step % 3 {
        _ if r.step == 0 && r.rung.is_none() => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(true);
            game.tick += seed as u64 * 377;
            game.lumies.saved = 1;
            game.feet = match area {
                "room" | "house" => vec3(0.6, 0.01, 1.4),
                "home" => vec3(-9.6, 0.01, 1.7),
                _ => crate::garden::at(-1.6, 0.01, 3.4),
            };
            game.previous = game.feet;
            game.heart.companion = game.feet + vec3(0.8, 0.57, 0.);
            r.rung = Some(game.feet);
            r.shot = true;
            r.wait = 60;
        }
        // The pictures appear, and the last game is still chosen.
        0 if game.goal == Goal::Hug || game.picks().is_none() => {}
        0 if game.games.choice != Some(sport) => {
            let change = round > 0 && sports[round - 1] != sport;
            assert!(!again || change, "{:?}", game.games.choice);
            press = Some(RightTrigger);
            r.wait = 12;
        }
        0 if r.shot => {
            assert_eq!(game.interaction(), Some(Interaction::Invite(sport)));
            shoot(&format!("{area}-wahl{round}"));
            r.shot = false;
            r.wait = 20;
        }
        0 => {
            press = Some(North);
            r.wait = 6;
            r.step += 1;
            r.browsed = r.frame;
            r.peaks.clear();
        }
        1 if game.goal == Goal::Hug => {
            println!(
                "Round {round} took {:.1} s, Ina {:.2} m away in the {:?}",
                (r.frame - r.browsed) as f32 / 60.,
                here.distance(game.heart.companion.xz()),
                Room::of(here),
            );
            r.wait = 60;
            r.step += 1;
        }
        1 => {
            let now = game.games.round.as_ref().expect("a round goes on");
            assert_eq!((now.sport, now.leads), (sport, leads));
            assert!(r.frame < r.browsed + 7000, "{:?}", now.phase);
            let since = game.tick - now.since;
            let ina = game.heart.companion.xz();
            // One picture in every phase
            let nth = now.phase as usize + 1;
            let moment = match now.phase {
                Phase::Tell => 200,
                Phase::Count => 430,
                Phase::Hunt => 260,
                Phase::End => 70,
            };
            if since > moment && r.peaks.len() < nth {
                while r.peaks.len() < nth {
                    r.peaks.push(0.);
                }
                shoot(&format!("{area}-{round}-{nth}"));
            }
            match (now.sport, now.leads) {
                // Every other time she waits for the riddle before she looks.
                (Sport::Hide, true)
                    if area == "house" && round.is_multiple_of(4) && now.phase == Phase::Hunt =>
                {
                    if since > 1700 {
                        (stick, press) = to(ina);
                    }
                    if (1690..1692).contains(&since) {
                        println!("Riddle: {:?}", game.riddle());
                        shoot(&format!("{area}-{round}-riddle"));
                    }
                }
                (Sport::Hide, true) if now.phase == Phase::Hunt => (stick, press) = to(ina),
                (Sport::Hide, false) if now.phase != Phase::End => {
                    let goal = spots::ALL[(seed * 7 + round * 3 + 1) % spots::ALL.len()].at;
                    if crate::bath::over(goal.xz(), 0.) && (game.at_tub() || game.bathing()) {
                        // Into the foam
                        let climbs = game.interaction() == Some(Interaction::Tub);
                        press =
                            (climbs && !game.bathing() && tap.is_multiple_of(20)).then_some(North);
                    } else if goal.xz().distance(here) > 0.3 {
                        (stick, press) = to(goal.xz());
                    }
                }
                (Sport::Tag, true) if now.phase == Phase::Hunt => (stick, press) = to(ina),
                (Sport::Tag, false) if now.phase != Phase::End && seed.is_multiple_of(2) => {
                    // Always to the corner that is farthest from her
                    let goal = [(-4., 3.4), (0., -1.), (3., 4.), (10., 3.2)]
                        .map(|(x, z)| crate::garden::at(x, 0., z).xz())
                        .into_iter()
                        .max_by(|a, b| {
                            let far = |p: &Vec2| p.distance(ina) - 0.5 * p.distance(here);
                            far(a).total_cmp(&far(b))
                        });
                    (stick, press) = to(goal.unwrap());
                }
                _ => {}
            }
        }
        _ if game.goal == Goal::Hug => {
            if !r.peaks.is_empty() {
                r.peaks.clear();
                shoot(&format!("{area}-{round}-hug"));
            }
        }
        _ => {
            r.shot = true;
            r.step += 1;
            if r.step == sports.len() * 3 {
                r.finished = true;
                println!("Rounds passed in the {area}");
            }
        }
    }
    if matches!(game.riding(), Some(Interaction::Up | Interaction::Down)) {
        // Passing by at a slant she got onto the ladder, and only this leads off it.
        (stick, press) = (Vec2::Y, None);
    }
    (stick, press)
}

fn key_for(button: GamepadButton) -> KeyCode {
    match button {
        GamepadButton::South => KeyCode::Space,
        GamepadButton::North => KeyCode::KeyE,
        GamepadButton::East => KeyCode::KeyC,
        GamepadButton::LeftTrigger => KeyCode::KeyQ,
        GamepadButton::RightTrigger => KeyCode::KeyR,
        GamepadButton::Start => KeyCode::Escape,
        _ => KeyCode::KeyF,
    }
}

// Verify the actual skinned skeletons after TransformSystems::Propagate.
// The right palm holds the opposite side of Ina when she turns to face Leonie.
pub fn check_hug(
    game: Res<Journey>,
    joints: Query<(&Name, &GlobalTransform), With<bevy::animation::AnimatedBy>>,
) {
    if !game.scene().is_some_and(|t| (3970..3975).contains(&t)) {
        return;
    }
    let at = |key: &str| {
        joints
            .iter()
            .find(|(name, _)| name.as_str() == key)
            .unwrap_or_else(|| panic!("missing hug joint {key}"))
            .1
            .translation()
    };
    let error = at("Grip.R").distance(at("Carry.L"));
    println!("Hug grip error: {error:.5} m");
    assert!(error < 0.004, "Ina slipped out of Leonie's hand");
}

// Art review uses a scratch profile, never a new camera or light in normal play.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn inspect_room(
    profiles: Res<Profiles>,
    mut commands: Commands,
    mut game: ResMut<Journey>,
    mut frame: Local<usize>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    target: Option<Res<CaptureTarget>>,
    mut exit: MessageWriter<AppExit>,
    pending: Query<(), With<Screenshot>>,
    mut ui: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
    mut lights: Query<&mut DirectionalLight>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut window: Single<&mut PointLight, With<crate::room::BedroomLight>>,
    parts: Query<&crate::view::Part>,
    surfaces: Query<(
        &bevy::gltf::GltfMaterialName,
        &Mesh3d,
        &MeshMaterial3d<crate::fabric::Fabric>,
    )>,
    (meshes, materials, textures): (
        Res<Assets<Mesh>>,
        Res<Assets<crate::fabric::Fabric>>,
        Res<Assets<Image>>,
    ),
    time: Res<Time<Real>>,
) {
    use crate::view::Part;
    // Offscreen frames can pass faster than the figures load.
    let dressed = ["Haut", "Flor"]
        .iter()
        .all(|key| surfaces.iter().any(|(n, _, _)| n.0 == *key));
    if *frame < 40 || dressed {
        *frame += 1;
    }
    assert!(
        dressed || time.elapsed_secs() < 60.,
        "Leonie or Ina did not load"
    );
    for mut visibility in &mut ui {
        *visibility = Visibility::Hidden;
    }
    let views = [
        ("door", vec3(-0.74, 6.6, 12.85), vec3(0., 1.58, -0.52)),
        ("gallery", vec3(-2.01, 2.67, 1.52), vec3(-6.48, 2.35, -0.23)),
        ("loft", vec3(-3.2, 3.85, 2.52), vec3(-3.84, 2.58, -3.)),
        ("hoodie", vec3(-3.65, 2.92, -1.16), vec3(-3.85, 2.72, -2.8)),
        ("face", vec3(-3.62, 3.12, -1.86), vec3(-3.85, 3.02, -2.8)),
        ("tent", vec3(1.44, 3.33, 4.35), vec3(4.32, 2.26, -1.92)),
        ("teddy", vec3(2.87, 4.53, -1.29), vec3(3.21, 4.11, -3.74)),
        ("craft", vec3(1.19, 3.48, 1.69), vec3(7.08, 2.38, -0.18)),
        (
            "pillows",
            vec3(-3.85, 4.98, -1.48),
            vec3(-3.85, 1.86, -3.42),
        ),
        (
            "witch",
            crate::garden::at(-1.01, 1.04, 5.14),
            crate::garden::at(-0.24, 0.77, 3.),
        ),
        (
            "friends",
            crate::garden::at(0.48, 0.93, 5.34),
            crate::garden::at(0.06, 0.74, 3.),
        ),
        (
            "ina",
            crate::garden::at(0.86, 0.78, 4.35),
            crate::garden::at(0.52, 0.60, 3.04),
        ),
        (
            "witch-face",
            crate::garden::at(-0.50, 1.12, 4.15),
            crate::garden::at(-0.38, 1.05, 3.),
        ),
        (
            "apple-garden",
            crate::garden::at(0.00, 2.34, 11.95),
            crate::garden::at(0.00, 1.92, -0.42),
        ),
        ("night", vec3(-0.74, 6.6, 12.85), vec3(0., 1.58, -0.52)),
        (
            "night-hoodie",
            vec3(-3.65, 2.92, -1.16),
            vec3(-3.85, 2.72, -2.8),
        ),
        ("night-loft", vec3(-3.2, 3.85, 2.52), vec3(-3.84, 2.58, -3.)),
        (
            "night-teddy",
            vec3(2.87, 4.53, -1.29),
            vec3(3.21, 4.11, -3.74),
        ),
    ];
    let age = frame.saturating_sub(80);
    let Some(&(name, eye, focus)) = views.get(age / 22) else {
        assert!(age < views.len() * 22 + 600, "Room capture timed out");
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    if matches!(
        name,
        "witch" | "witch-face" | "friends" | "ina" | "apple-garden"
    ) && !game.outside()
    {
        *game = Journey::checkpoint(true);
        game.feet = crate::garden::at(-0.4, 0.01, 3.);
        game.previous = game.feet;
        game.heart.companion = crate::garden::at(0.52, 0.59, 3.04);
    } else if name.starts_with("night") && game.outside() {
        *game = Journey::default();
    }
    **camera = Transform::from_translation(eye).looking_at(focus, Vec3::Y);
    if name.starts_with("night") {
        for mut sun in &mut lights {
            sun.illuminance = 320.;
            sun.color = Color::srgb(0.65, 0.72, 1.);
        }
        ambient.brightness = 170.;
        ambient.color = Color::srgb(0.67, 0.74, 1.);
        window.intensity = 16000.;
    }
    if *frame > 80 && age % 22 == 13 {
        assert_eq!(
            parts.iter().filter(|p| matches!(p, Part::Pillow)).count(),
            2
        );
        assert_eq!(
            parts.iter().filter(|p| matches!(p, Part::WoodCat)).count(),
            1
        );
        assert_eq!(parts.iter().filter(|p| matches!(p, Part::Roof)).count(), 3);
        for key in ["Haut", "Haar", "Fleece", "Filz", "Flor", "Fischgrat"] {
            let (_, mesh, paint) = surfaces
                .iter()
                .find(|(n, _, _)| n.0 == key)
                .unwrap_or_else(|| panic!("no surface {key} in view {name}"));
            assert!(
                meshes
                    .get(&mesh.0)
                    .unwrap()
                    .contains_attribute(Mesh::ATTRIBUTE_UV_0),
                "missing UVs on {key}"
            );
            assert!(
                materials
                    .get(&paint.0)
                    .unwrap()
                    .base
                    .base_color_texture
                    .as_ref()
                    .is_some_and(|handle| textures.contains(handle.id())),
                "missing texture on {key}"
            );
        }
        let output = profiles.directory();
        capture(
            &mut commands,
            format!("{output}/{name}.png"),
            4,
            target.as_ref().map(|t| t.0.clone()),
        );
    }
}

/// Free views for art review: LEONIE_VIEWS="name@eye@focus@place;…" with three
/// numbers each. The place is room, home, asleep, garden, tunnel, bare or island.
/// "bau" shows a town of all parts, "sofa" one in the flat and "truhe" the open
/// chest with Leonie beside it.
/// With the place "walk" the camera of the game looks at Leonie. Then the two
/// points are her feet and yaw, tilt and a glass door (1 is open).
#[allow(clippy::too_many_arguments)]
pub(crate) fn gallery(
    profiles: Res<Profiles>,
    mut commands: Commands,
    mut game: ResMut<Journey>,
    mut frame: Local<usize>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    target: Option<Res<CaptureTarget>>,
    mut exit: MessageWriter<AppExit>,
    pending: Query<(), With<Screenshot>>,
    mut ui: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
    surfaces: Query<&bevy::gltf::GltfMaterialName>,
    time: Res<Time<Real>>,
    mut menu: ResMut<Menu>,
) {
    // More frames per view turn the gallery into a measurement of the load.
    let hold: usize = std::env::var("LEONIE_HOLD").map_or(40, |v| v.parse().unwrap());
    let views = std::env::var("LEONIE_VIEWS").unwrap();
    let views: Vec<Vec<&str>> = views.split(';').map(|v| v.split('@').collect()).collect();
    let ready = ["Haut", "Flor", "Strick", "cloth"]
        .iter()
        .all(|key| surfaces.iter().any(|n| n.0.starts_with(key)));
    if *frame < 40 || ready {
        *frame += 1;
    }
    assert!(ready || time.elapsed_secs() < 60., "Models did not load");
    let words = std::env::var_os("LEONIE_WORDS").is_some();
    for mut visibility in &mut ui {
        if !words {
            *visibility = Visibility::Hidden;
        }
    }
    let age = frame.saturating_sub(120);
    let Some(view) = views.get(age / hold) else {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    commands.insert_resource(GlobalVolume::new(bevy::audio::Volume::SILENT));
    // The flight lasts a fixed number of ticks, not a fixed number of
    // rendered frames. On a busy host the camera can outlive the tunnel.
    let timing = windowed_timing();
    let flight = timing && view.get(3) == Some(&"tunnel");
    let offset = age % hold;
    let capture_at = if flight { 108 } else { hold - 12 };
    if timing {
        if age == 0 {
            menu.open(Page::Playing);
        }
        let warmup = if flight { 24 } else { 60 };
        if (warmup..capture_at.saturating_sub(4)).contains(&offset) && (!flight || game.in_tunnel())
        {
            println!("R0_FRAME {} {}", view[0], time.delta().as_nanos());
        }
    }
    let point = |s: &str| {
        let v: Vec<f32> = s.split(',').map(|n| n.trim().parse().unwrap()).collect();
        vec3(v[0], v[1], v[2])
    };
    if age.is_multiple_of(hold) {
        let place = view.get(3).copied().unwrap_or("room");
        *game = Journey::checkpoint(!matches!(place, "room" | "asleep"));
        match place {
            "room" => *game = Journey::default(),
            "home" => {
                *game = Journey::default();
                game.feet = vec3(-9.57, 0.01, 1.66);
            }
            "walk" => {
                let look = point(view[2]);
                game.feet = point(view[1]);
                game.turn_view(look.x, look.y);
                // 1 is the glass front, the others follow the order of the doors.
                if look.z > 0. {
                    game.home.toggle(crate::home::Door::ALL[look.z as usize]);
                }
                menu.open(Page::Playing);
            }
            "bau" | "truhe" | "sofa" => {
                use crate::bricks::Kind::*;
                *game = Journey::default();
                game.feet = vec3(2.6, 0.01, 3.3);
                game.yaw = 2.6;
                game.bricks.town(&[
                    (Pillar, 0, 2, 0),
                    (Arch, 1, 2, 0),
                    (Pillar, 5, 2, 0),
                    (Cube, 0, 2, 0),
                    (Roof, 2, 2, 0),
                    (Cube, 5, 2, 0),
                    (Flag, 0, 2, 0),
                    (Pillar, -4, 3, 0),
                    (Pillar, -1, 3, 0),
                    (Arch, -4, 3, 0),
                    (Roof, -3, 3, 0),
                    (Cube, -1, 5, 0),
                    (Cube, 1, 5, 0),
                    (Beam, -1, 5, 0),
                    (Cube, 4, 5, 0),
                    (Cube, 5, 5, 0),
                    (Roof, 4, 5, 0),
                    (Beam, 1, 7, 0),
                    (Beam, -5, 6, 0),
                    (Beam, -5, 6, 0),
                    (Cube, -3, 6, 0),
                    (Beam, 7, 3, 1),
                    (Roof, 7, 4, 1),
                ]);
                if place == "sofa" {
                    // In the flat: on the floor, on the sofa and a friend on top
                    game.bricks.town(&[
                        (Pillar, -32, 6, 0),
                        (Pillar, -29, 6, 0),
                        (Arch, -32, 6, 0),
                        (Roof, -31, 6, 0),
                        (Cube, -27, 6, 0),
                        (Cube, -26, 6, 0),
                        (Beam, -27, 6, 0),
                        (Cube, -24, 1, 0),
                        (Cube, -24, 1, 1),
                    ]);
                    game.feet = vec3(-9.9, 0.01, 3.5);
                    game.yaw = 3.4;
                    game.friends.placed[Toy::Bunny as usize] =
                        game.bricks.seat(vec2(-10.6, 2.6), 0.);
                }
                if place == "truhe" {
                    game.bricks
                        .town(&[(Cube, 0, 2, 0), (Cube, 0, 2, 0), (Roof, 3, 2, 0)]);
                    game.bricks.stars = 0b10110;
                    game.feet = vec3(5.72, 0.01, 3.12);
                    game.yaw = 1.2;
                    menu.open(Page::Playing);
                }
            }
            "asleep" => {}
            owl if owl.starts_with("eule/") => {
                // "eule/0.3,0.01,-2.6/300/120" is Leonie at this point, 120 ticks
                // after a heart wave in the 300th tick of her visit.
                let parts: Vec<&str> = owl.split('/').collect();
                let ticks = |i: usize| parts[i].parse().unwrap();
                game.stage_owl(point(parts[1]), ticks(2), ticks(3));
                // The clock rests, so that every picture shows its own tick.
                menu.open(if words { Page::Playing } else { Page::Pause });
            }
            den if den.starts_with("den") => {
                // "den/-3.85,-3.1,3.14" is Leonie crawling there with this turn,
                // and "den-witch/…" the same in her witch clothes. A number at
                // the end is the friend on her back, "b" and a number a brick.
                *game = Journey::checkpoint(den.starts_with("den-witch"));
                let (den, friend) = den.split_once('#').unwrap_or((den, ""));
                if let Ok(i) = friend.parse::<usize>() {
                    game.friends.held = Some(Toy::ALL[i]);
                }
                game.bricks.carried = friend.strip_prefix('b').and_then(|i| i.parse().ok());
                let at = point(den.split_once('/').map_or("-3.85,-3.1,3.14", |d| d.1));
                game.feet = vec3(at.x, 0.01, at.y);
                game.yaw = at.z;
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            "bare" | "island" => {
                game.passage.island = true;
                game.passage.bloomed = place == "island";
                game.feet = crate::portal::LAND;
            }
            // The garden after Luna has moved to the Heart Tree
            "luna-fort" => game.passage.luna = true,
            scene if scene.starts_with("luna") => {
                // "luna-700" is the scene at the trunk after so many ticks, "luna"
                // the time after it with Leonie beside her.
                game.passage.island = true;
                game.passage.bloomed = true;
                game.lumies.saved = 7;
                game.feet = crate::portal::CENTER + vec3(0.3, 0.01, 1.2);
                game.heart.companion = game.feet + vec3(0.9, 0.59, 0.);
                if let Some((_, ticks)) = scene.split_once('-') {
                    game.stage_meeting(ticks.parse().unwrap());
                } else {
                    game.passage.luna = true;
                    game.feet = crate::luna::HOME + vec3(1.1, 0.01, 1.2);
                }
                menu.open(Page::Playing);
            }
            // "haus-300" is the scene with Fips's house after so many ticks,
            // "tor-300" the one with the bud. "wach" is the time after both, with
            // the Lumies as a number behind it and then a place on the grass or a
            // blossom: "wach-7-5", "wach-1-2,-3".
            scene if scene.starts_with("haus-") || scene.starts_with("tor-") => {
                game.passage.island = true;
                game.passage.bloomed = true;
                game.passage.luna = true;
                game.lumies.saved = 7;
                let (which, ticks) = scene.split_once('-').unwrap();
                let ticks = ticks.parse().unwrap();
                if which == "haus" {
                    game.stage_house(ticks);
                } else {
                    game.passage.home = true;
                    game.stage_gate(ticks);
                }
                menu.open(Page::Playing);
            }
            place if place.starts_with("wach-") => {
                let place = &place[5..];
                let saved = &place[..1];
                game.passage.island = true;
                game.passage.bloomed = true;
                game.passage.luna = true;
                game.passage.home = true;
                game.passage.gate = true;
                game.lumies.saved = saved.parse().unwrap();
                game.feet = match place[2..].parse::<usize>() {
                    Ok(i) => crate::climb::perch(i).at + Vec3::Y * 0.02,
                    Err(_) => {
                        let (x, z) = place[2..].split_once(',').unwrap();
                        let flat = vec3(x.parse().unwrap(), 0.01, z.parse().unwrap());
                        crate::portal::CENTER + flat
                    }
                };
                game.heart.companion = game.feet + vec3(0.9, 0.59, 0.);
                if view[1] == "-" {
                    menu.open(Page::Playing);
                    if view[2] != "-" {
                        let look = point(view[2]);
                        game.turn_view(look.x, look.y);
                    }
                }
            }
            // The clearing behind the gate: "licht/0,3.5,1" is a place on the
            // grass and how much has happened (0 nothing, 1 the bear is known, 2 all
            // flowers are awake), "baer-300" the scene at the hill after so many
            // ticks, "hin-60" and "her-60" the ways through the blossoms.
            place
                if ["licht/", "baer-", "hin-", "her-"]
                    .iter()
                    .any(|p| place.starts_with(p)) =>
            {
                game.passage.bloomed = true;
                game.passage.luna = true;
                game.passage.home = true;
                game.passage.gate = true;
                game.lumies.saved = 7;
                if let Some(at) = place.strip_prefix("licht/") {
                    let at = point(at);
                    game.passage.bear = at.z > 0.;
                    let feet = crate::glade::CENTER + vec3(at.x, 0.01, at.y);
                    game.stage_glade(feet);
                    if at.z > 1. {
                        game.stage_flowers();
                    }
                } else if let Some(ticks) = place.strip_prefix("baer-") {
                    game.stage_hill(ticks.parse().unwrap());
                } else {
                    let (way, ticks) = place.split_once('-').unwrap();
                    game.stage_way(way == "hin", ticks.parse().unwrap());
                }
                if view[1] == "-" {
                    menu.open(Page::Playing);
                    if view[2] != "-" {
                        let look = point(view[2]);
                        game.turn_view(look.x, look.y);
                    }
                }
            }
            step if step.starts_with("klettern") => {
                // "klettern-5" is the resting place, counted from 0 at the bottom,
                // "klettern-gras/2,-3" a place on the grass around it. The third
                // field may turn the view: "1.5,0.2,0".
                game.passage.island = true;
                game.passage.bloomed = true;
                game.passage.luna = true;
                let (_, at) = step.split_once('-').unwrap();
                game.feet = match at.parse::<usize>() {
                    Ok(i) => crate::climb::perch(i).at + Vec3::Y * 0.02,
                    Err(_) => {
                        let (x, z) = at.trim_start_matches("gras/").split_once(',').unwrap();
                        let flat = vec3(x.parse().unwrap(), 0.01, z.parse().unwrap());
                        crate::portal::CENTER + flat
                    }
                };
                if view[1] == "-" {
                    menu.open(Page::Playing);
                    if view[2] != "-" {
                        let look = point(view[2]);
                        game.turn_view(look.x, look.y);
                    }
                }
            }
            bath if ["wanne", "kette", "sitz", "hand", "regen"]
                .iter()
                .any(|b| bath.starts_with(b)) =>
            {
                // So many ticks in the foam, after a pull at the chain, on the seat, at
                // the basin or below the shower. The guest toilet is 0, the bathroom 1.
                use crate::wash::{LOOS, Stay, TRAY};
                let (what, ticks) = bath.split_once('-').unwrap();
                let ticks = ticks.parse::<u64>().unwrap();
                let i = usize::from(what.ends_with('1'));
                match &what[..4] {
                    "wann" => {
                        game.stage_bath();
                        let seat = game.ina_in_foam().unwrap();
                        game.heart.companion = vec3(seat.x, crate::bath::SEAT + 0.58, seat.y);
                    }
                    "kett" => {
                        game.feet = vec3(LOOS[i].x, 0.01, LOOS[i].y + 0.85);
                        game.heart.companion = game.feet + vec3(0.8, 0.57, 0.3);
                        game.flush(i);
                    }
                    "sitz" => game.stage_stay(Stay::Loo(i)),
                    "hand" => game.stage_stay(Stay::Basin(i)),
                    _ => {
                        game.feet = vec3(TRAY.x - 0.08, 0.01, TRAY.y + 0.05);
                        game.heart.companion = game.feet + vec3(-0.95, 0.57, 0.1);
                        game.turn_shower();
                    }
                }
                game.tick += ticks;
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            "tunnel" => {
                game.passage.start = Some(game.tick.saturating_sub(1));
            }
            round if round.starts_with("runde") => {
                // "runde-garden-hide-ina-0-900": who is looked for, where, ticks
                use crate::games::Sport;
                let words: Vec<_> = round.split('-').collect();
                game.feet = match words[1] {
                    "room" => vec3(0.6, 0.01, 1.4),
                    "home" => vec3(-9.6, 0.01, 1.7),
                    "tree" => crate::garden::at(0.4, 0.01, -2.4),
                    "play" => crate::garden::at(14.4, 0.01, -1.6),
                    "hall" => vec3(-3.6, 0.01, 6.),
                    "kitchen" => vec3(-9.7, 0.01, 6.2),
                    "pantry" => vec3(-9.6, 0.01, 14.),
                    "entry" => vec3(-13.5, 0.01, 16.5),
                    "parents" => vec3(-1.9, 0.01, 10.2),
                    "bath" => vec3(1.3, 0.01, 6.9),
                    "guest" => vec3(-10., 0.01, 18.4),
                    _ => crate::garden::at(-1.6, 0.01, 3.4),
                };
                game.heart.companion = game.feet + vec3(0.7, 0.57, 0.);
                game.lumies.saved = 1;
                let sport = match words[2] {
                    "tag" => Some(Sport::Tag),
                    "hide" => Some(Sport::Hide),
                    _ => None,
                };
                if let Some(sport) = sport {
                    let place = words[4].parse().unwrap();
                    game.stage_round(sport, words[3] == "ina", place, words[5].parse().unwrap());
                    println!(
                        "Staged at {} with Ina at {}",
                        game.feet, game.heart.companion
                    );
                } else if words[2] == "hug" {
                    game.lumies.saved = 0;
                    game.interact(Interaction::Hug, &mut menu);
                    game.tick += words[3].parse::<u64>().unwrap();
                } else {
                    game.games.choice = [None, Some(Sport::Hide), Some(Sport::Tag)]
                        [words[3].parse::<usize>().unwrap()];
                }
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            toy if toy.starts_with("spiel") => {
                // "spiel-schaukel-300" is a toy after so many ticks.
                use crate::playground::{Play::*, SAND, TOWER, pivot};
                let mut words = toy.split('-').skip(1);
                let name = words.next().unwrap_or("");
                let ticks = words.next().map_or(0, |n| n.parse().unwrap());
                let deck = TOWER.with_y(crate::playground::DECK + 0.01);
                let (feet, toy) = match name {
                    "schaukel" => (pivot(0).with_y(0.01), Some(Swing(0))),
                    "leiter" => (TOWER + vec3(-0.6, 0.01, 1.42), Some(Ladder { up: true })),
                    "netz" => (TOWER + vec3(0.6, 0.01, 2.1), Some(Net { up: true })),
                    "hangeln" => (deck + vec3(0.9, 0., -0.45), Some(Rails { home: false })),
                    "stange" => (deck + vec3(0.9, 0., 0.5), Some(Pole)),
                    "rutsche" => (deck - Vec3::X * 0.9, Some(Chute)),
                    "backen" | "graben" | "schmuck" => (
                        SAND + vec3(0.2, 0.11, -0.35),
                        Some(match name {
                            "backen" => Bake,
                            "graben" => Dig,
                            _ => Adorn,
                        }),
                    ),
                    "sand" => (SAND + vec3(0.2, 0.11, -0.35), None),
                    "turm" => (deck, None),
                    _ => (crate::garden::at(13., 0.01, 0.), None),
                };
                game.feet = feet;
                if !name.is_empty() {
                    game.playground.sand.town();
                }
                if words.next() == Some("traum") {
                    // Before Ina wakes up she is carried along.
                    let sand = std::mem::take(&mut game.playground.sand);
                    *game = Journey::default();
                    game.feet = feet;
                    game.playground.sand = sand;
                    game.friends.held = Some(Toy::Ina);
                }
                if name == "backen" {
                    game.playground.sand.tool = 3;
                }
                if let Some(toy) = toy {
                    game.heart.companion = feet + vec3(0.9, 0.58, 0.);
                    game.stage(
                        toy,
                        ticks,
                        Vec2::ZERO.with_y(if name == "schaukel" { -1. } else { 0. }),
                    );
                }
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            _ => game.feet = crate::garden::at(-0.4, 0.01, 3.),
        }
        if place == "tunnel" {
            game.tick += crate::portal::FLY + if flight { 0 } else { 240 };
        }
        game.previous = game.feet;
        if game.play_ride().is_none()
            && !game.in_round()
            && game.meeting().is_none()
            && game.listening().is_none()
            && game.passing().is_none()
        {
            game.heart.companion = game.feet + vec3(0.92, 0.59, 0.04);
        }
    }
    if view.get(3) != Some(&"walk") && view[1] != "-" {
        **camera = Transform::from_translation(point(view[1])).looking_at(point(view[2]), Vec3::Y);
    }
    if *frame > 120 && offset == capture_at {
        if flight {
            assert!(game.in_tunnel(), "Timed portal view outlasted the flight");
            println!("R0_TUNNEL_CAPTURE {}", game.travel_time().unwrap());
        }
        let output = profiles.directory();
        capture(
            &mut commands,
            format!("{output}/{}.png", view[0]),
            4,
            target.as_ref().map(|t| t.0.clone()),
        );
    }
}
