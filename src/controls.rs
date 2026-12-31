mod remap;
#[cfg(test)]
mod remap_tests;
use crate::actions::Action;
use crate::bindings::Bindings;
use crate::intent::{Actor, CompanionInput, Pilot};
use crate::{Journey, Profiles, settings::Device};
use bevy::{
    input::{InputSystems, mouse::AccumulatedMouseScroll},
    prelude::*,
    ui::UiGlobalTransform,
    window::PrimaryWindow,
};

pub struct Controls;
impl Plugin for Controls {
    fn build(&self, app: &mut App) {
        app.init_resource::<MouseInput>().add_systems(
            PreUpdate,
            (read_mouse, read_input, read_companion)
                .chain()
                .after(InputSystems),
        );
    }
}

#[derive(Resource, Default)]
pub struct Actions {
    pub direction: Vec2,
    pub look: Vec2,
    pub center: bool,
    pub jump: Option<u64>,
    pub glide: bool,
    pub slam: bool,
    pub embrace: bool,
    pub charge: bool,
    pub interact: bool,
    pub cycle: i32,
    pub place: bool,
}
impl Actions {
    pub(crate) fn take_tick(&mut self) -> Self {
        Self {
            direction: self.direction,
            look: self.look,
            glide: self.glide,
            embrace: self.embrace,
            charge: self.charge,
            center: std::mem::take(&mut self.center),
            jump: self.jump.take(),
            slam: std::mem::take(&mut self.slam),
            interact: std::mem::take(&mut self.interact),
            cycle: std::mem::take(&mut self.cycle),
            place: std::mem::take(&mut self.place),
        }
    }
}

/// Rows of the settings that can be heard while they are changed
pub const OPTION_MUSIC: usize = 8;
pub const OPTION_SOUNDS: usize = 9;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Page {
    #[default]
    Title,
    Playing,
    Pause,
    Options,
}

#[derive(Resource, Default)]
pub struct Menu {
    pub page: Page,
    pub cursor: usize,
    pub active: Device,
    pub from_pause: bool,
    can_skip: bool,
    stick_held: bool,
    horizontal_held: bool,
    connected: Option<Entity>,
    pub(crate) editor: Option<remap::Editor>,
}

impl Menu {
    pub fn paused(&self) -> bool {
        self.page == Page::Pause || self.page == Page::Options && self.from_pause
    }
    pub fn device(&self, profiles: &Profiles) -> Device {
        match profiles.prefs().device {
            Device::Auto => self.active,
            Device::Controller if self.connected.is_none() => Device::Keyboard,
            explicit => explicit,
        }
    }
    pub fn missing_pad(&self, profiles: &Profiles) -> bool {
        profiles.prefs().device == Device::Controller && self.connected.is_none()
    }
    /// The start screen, or the settings opened from there
    pub fn at_title(&self) -> bool {
        self.page == Page::Title || self.page == Page::Options && !self.from_pause
    }
    pub fn open(&mut self, page: Page) {
        self.editor = None;
        self.page = page;
        self.cursor = 0;
    }
    pub fn entries(&self, profiles: &Profiles) -> Vec<String> {
        if let Some(editor) = self.editor {
            return editor.rows(profiles.prefs().bindings);
        }
        let switch = |v: bool| if v { "Ein" } else { "Aus" };
        let a = profiles.aids();
        match self.page {
            Page::Title => {
                let progress = profiles.progress[profiles.active];
                let resume = progress != crate::settings::Progress::Bedroom;
                let mut entries = vec![
                    if profiles.islands[profiles.active].here
                        && progress == crate::settings::Progress::Awake
                    {
                        "Weiter am Herzbaum".into()
                    } else if resume {
                        "Weiter im Garten".into()
                    } else {
                        "Los geht’s!".into()
                    },
                    "Einstellungen".into(),
                    format!("Profil   /   {}", ["Leonie", "Test"][profiles.active]),
                    "Beenden".into(),
                ];
                if resume {
                    entries.push("Von Anfang an".into());
                }
                entries
            }
            Page::Pause => {
                let mut rows = vec![
                    "Weiterspielen".into(),
                    "Einstellungen".into(),
                    "Neu starten".into(),
                    "Startmenü".into(),
                ];
                if self.can_skip {
                    rows.push("Szene überspringen".into());
                }
                rows
            }
            Page::Options => vec![
                format!("Später abspringen     {}", switch(a.late)),
                format!("Sprung vormerken     {}", switch(a.early)),
                format!("Steuerung     {}", profiles.prefs().device.label()),
                format!("Spieltipps     {}", switch(profiles.prefs().tips)),
                format!("Sprache     {}", switch(profiles.prefs().speech)),
                format!("Text     {}", switch(profiles.prefs().text)),
                format!("Rechter Stick     {} %", profiles.prefs().speed_percent()),
                format!("Y-Achse umkehren     {}", switch(profiles.prefs().invert_y)),
                format!("Musik     {}", profiles.prefs().music.label()),
                format!("Geräusche     {}", profiles.prefs().sounds.label()),
                "Tastenbelegung".into(),
                "Zurück".into(),
            ],

            Page::Playing => vec![],
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Buttons {
    look: Vec2,
    center: bool,
    axis: Vec2,
    jump: bool,
    glide: bool,
    use_it: bool,
    slam: bool,
    embrace: bool,
    charge: bool,
    cycle: i32,
    place: bool,
    back: bool,
    pause: bool,
    confirm: bool,
    restart: bool,
}

fn gamepad(p: &Gamepad, map: Bindings) -> Buttons {
    use GamepadButton::*;
    let button = |a| map.button(a).code();
    let d = Vec2::new(
        (p.pressed(DPadRight) as i8 - p.pressed(DPadLeft) as i8) as f32,
        (p.pressed(DPadDown) as i8 - p.pressed(DPadUp) as i8) as f32,
    );
    let stick = p.left_stick() * Vec2::new(1., -1.);
    let axis = if d != Vec2::ZERO {
        d
    } else if stick.length() > 0.18 {
        stick
    } else {
        Vec2::ZERO
    };
    let right = p.right_stick();
    // Remap the remaining throw so a gentle nudge starts at zero speed.
    let look = right.normalize_or_zero() * ((right.length() - 0.18) / 0.82).clamp(0., 1.);
    Buttons {
        axis,
        look,
        center: p.just_pressed(button(Action::Center)),
        jump: p.just_pressed(button(Action::Jump)),
        glide: p.pressed(button(Action::Jump)),
        slam: p.just_pressed(button(Action::Stomp)),
        embrace: p.pressed(button(Action::Use)),
        charge: p.pressed(button(Action::Place)),
        confirm: p.just_pressed(button(Action::Jump)),
        use_it: p.just_pressed(button(Action::Use)),
        cycle: p.just_pressed(button(Action::Next)) as i32
            - p.just_pressed(button(Action::Previous)) as i32,
        place: p.just_pressed(button(Action::Place)),
        back: p.just_pressed(button(Action::Stomp)),
        pause: p.just_pressed(button(Action::Pause)),
        restart: false,
    }
}

fn keyboard(k: &ButtonInput<KeyCode>, map: Bindings) -> Buttons {
    use KeyCode::*;
    let key = |a| map.key(a).code();
    let axis = Vec2::new(
        (k.any_pressed([key(Action::Right), ArrowRight]) as i8
            - k.any_pressed([key(Action::Left), ArrowLeft]) as i8) as f32,
        (k.any_pressed([key(Action::Backward), ArrowDown]) as i8
            - k.any_pressed([key(Action::Forward), ArrowUp]) as i8) as f32,
    );
    Buttons {
        axis,
        jump: k.just_pressed(key(Action::Jump)),
        glide: k.pressed(key(Action::Jump)),
        slam: k.just_pressed(key(Action::Stomp)),
        embrace: k.pressed(key(Action::Use)),
        charge: k.pressed(key(Action::Place)),
        confirm: k.any_just_pressed([Enter, Space]),
        use_it: k.just_pressed(key(Action::Use)),
        cycle: k.just_pressed(key(Action::Next)) as i32
            - k.just_pressed(key(Action::Previous)) as i32,
        place: k.just_pressed(key(Action::Place)),
        back: k.just_pressed(Escape),
        pause: k.just_pressed(key(Action::Pause)),
        restart: k.just_pressed(key(Action::Restart)),
        ..default()
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Row(usize),
    Do(Action),
}

#[derive(Resource, Default)]
pub(crate) struct MouseInput {
    #[cfg(feature = "playtest")]
    pub test_cursor: Option<Vec2>,
    buttons: Buttons,
    row: Option<usize>,
    steering: bool,
    held: Option<Click>,
    active: bool,
}

impl MouseInput {
    fn decode(&self, click: Option<Click>, right: bool, held_right: bool, wheel_y: f32) -> Buttons {
        Buttons {
            jump: right || click == Some(Click::Do(Action::Jump)),
            glide: held_right || self.held == Some(Click::Do(Action::Jump)),
            slam: click == Some(Click::Do(Action::Stomp)),
            charge: self.held == Some(Click::Do(Action::Place)),
            embrace: self.held == Some(Click::Do(Action::Use)),
            use_it: click == Some(Click::Do(Action::Use)),
            place: click == Some(Click::Do(Action::Place)),
            cycle: match click {
                Some(Click::Do(Action::Previous)) => -1,
                Some(Click::Do(Action::Next)) => 1,
                _ if wheel_y != 0. => -wheel_y.signum() as i32,
                _ => 0,
            },
            pause: click == Some(Click::Do(Action::Pause)),
            confirm: self.row.is_some(),
            ..default()
        }
    }
    #[cfg(test)]
    pub(crate) fn tap(&mut self, action: Action) {
        self.held = Some(Click::Do(action));
        self.active = true;
        self.buttons = self.decode(self.held, false, false, 0.);
    }
}
pub(crate) fn read_mouse(
    mut mouse: ResMut<MouseInput>,
    buttons: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    targets: Query<(&Click, &ComputedNode, &UiGlobalTransform)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    state: (Res<Journey>, Res<Menu>),
) {
    let (game, menu) = state;
    let left = buttons.just_pressed(MouseButton::Left);
    let right = buttons.just_pressed(MouseButton::Right);
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    #[cfg(feature = "playtest")]
    let cursor = mouse.test_cursor.or(cursor);
    let click = cursor.filter(|_| left).and_then(|point| {
        targets
            .iter()
            .find(|(_, node, transform)| {
                node.contains_point(**transform, point / node.inverse_scale_factor())
            })
            .map(|(target, _, _)| *target)
    });
    if !buttons.pressed(MouseButton::Left) || menu.page != Page::Playing {
        mouse.held = None;
    }
    if left {
        mouse.held = click;
        mouse.steering = click.is_none() && menu.page == Page::Playing;
    }
    mouse.steering &= buttons.pressed(MouseButton::Left) && menu.page == Page::Playing;
    mouse.row = match click {
        Some(Click::Row(i)) => Some(i),
        _ => None,
    };
    let wheel_y = wheel.delta.y;
    mouse.active = left || right || wheel_y != 0.;
    let mut b = mouse.decode(click, right, buttons.pressed(MouseButton::Right), wheel_y);
    if mouse.steering
        && let Some(cursor) = cursor
        && let Ok((camera, transform)) = cameras.single()
        && let Ok(feet) = camera.world_to_viewport(transform, game.player.feet)
    {
        let delta = cursor - feet;
        if delta.length() > 10. {
            b.axis = (delta / 65.).clamp_length_max(1.);
        }
    }
    mouse.buttons = b;
}

/// A short-lived assignment affects only Ina. No device is assigned by
/// the solo UI. Re-sampling each frame also clears a vanished controller.
pub(crate) fn read_companion(
    pads: Query<(&Gamepad, &Pilot)>,
    menu: Res<Menu>,
    game: Res<Journey>,
    mut companion: ResMut<CompanionInput>,
) {
    companion.0 = None;
    if menu.page != Page::Playing || !game.awake() {
        return;
    }
    if let Some((pad, _)) = pads.iter().find(|(_, owner)| owner.0 == Actor::Ina) {
        // Only steering is enabled for handoff. No menu, interaction,
        // campaign, or camera buttons can leak from the companion.
        companion.0 = Some(Actions {
            direction: gamepad(pad, default()).axis.clamp_length_max(1.),
            ..default()
        });
    }
}

pub(crate) fn read_input(
    inputs: (Res<ButtonInput<KeyCode>>, Res<MouseInput>),
    pads: Query<(Entity, &Gamepad, Option<&Pilot>)>,
    mut menu: ResMut<Menu>,
    mut actions: ResMut<Actions>,
    mut game: ResMut<Journey>,
    mut profiles: ResMut<Profiles>,
    mut exit: MessageWriter<AppExit>,
) {
    let (keys, mouse) = inputs;
    menu.can_skip = game.skippable(&profiles);
    let playing = menu.page == Page::Playing;
    let map = if playing {
        profiles.prefs().bindings
    } else {
        default()
    };
    let kb = keyboard(&keys, map);
    let mut controller = Buttons::default();
    let mut source = None;
    let mut candidates = pads
        .iter()
        .filter(|(_, _, pilot)| pilot.is_none_or(|p| p.0 == Actor::Leonie));
    let selected = if let Some(id) = menu.connected {
        candidates.find(|(entity, _, _)| *entity == id)
    } else {
        candidates.next()
    };
    if let Some((id, pad, _)) = selected {
        controller = gamepad(pad, map);
        if menu.connected.is_none() && menu.active == Device::Auto {
            menu.active = Device::Controller;
        }
        menu.connected = Some(id);
        if controller.axis != Vec2::ZERO
            || controller.look != Vec2::ZERO
            || controller.center
            || controller.confirm
            || controller.back
            || controller.use_it
            || controller.pause
            || controller.place
            || controller.cycle != 0
        {
            source = Some(Device::Controller);
        }
    } else {
        if menu.connected.is_some()
            && menu.page == Page::Playing
            && menu.device(&profiles) == Device::Controller
        {
            menu.open(Page::Pause);
            menu.connected = None;
            menu.active = Device::Keyboard;
            *actions = default();
            game.player.jumps.clear();
            return;
        }
        menu.connected = None;
        if menu.active == Device::Controller {
            menu.active = Device::Keyboard;
        }
    }
    if menu.active == Device::Auto {
        menu.active = Device::Keyboard;
    }
    if keys.get_just_pressed().next().is_some() || kb.axis != Vec2::ZERO {
        source = Some(Device::Keyboard);
    }
    if mouse.active {
        source = Some(Device::Mouse);
    }
    if let Some(device) = source
        && (!playing || profiles.prefs().device == Device::Auto)
    {
        menu.active = device;
    }
    // A fixed choice owns gameplay. Every device can still navigate out of a menu.
    let device = if playing {
        menu.device(&profiles)
    } else {
        menu.active
    };
    let mut b = match device {
        Device::Controller => controller,
        Device::Mouse => mouse.buttons,
        _ => kb,
    };
    if !playing && let Some(row) = mouse.row {
        menu.cursor = row;
    }
    // The stomp button also pauses on the ground. Menus always use Circle.
    if playing && game.can_stomp() && b.slam {
        b.back = false;
    }
    if playing && keys.just_pressed(KeyCode::Escape) {
        b.back = true;
    }
    if playing && b.restart {
        *game = profiles.start_over();
        *actions = Actions::default();
        menu.open(Page::Playing);
        return;
    }
    let previous = menu.page;
    if previous == Page::Playing && !b.back && !b.pause {
        actions.direction = b.axis.clamp_length_max(1.);
        actions.look = profiles.prefs().camera_input(b.look);
        actions.center |= b.center || device != Device::Controller;
        if b.jump {
            actions.jump = Some(game.tick);
        }
        actions.glide = b.glide;
        actions.slam |= b.slam;
        actions.charge = b.charge;
        actions.embrace = b.embrace;
        actions.interact |= b.use_it;
        actions.place |= b.place;
        if b.cycle != 0 {
            actions.cycle = b.cycle;
        }
        return;
    }
    *actions = Actions::default();
    game.player.jumps.clear();
    let stick = b.axis.y.abs() > 0.5;
    let nav = stick && !menu.stick_held;
    menu.stick_held = stick;
    let horizontal = b.axis.x.abs() > 0.5;
    let adjust = horizontal
        && !menu.horizontal_held
        && !stick
        && previous == Page::Options
        && (6..=OPTION_SOUNDS).contains(&menu.cursor);
    menu.horizontal_held = horizontal;
    if menu.editor.is_some() {
        menu.edit(
            &mut profiles,
            b,
            nav,
            &keys,
            selected.map(|(_, pad, _)| pad),
            mouse.row.is_some(),
        );
        return;
    }
    let back_page = if menu.from_pause {
        Page::Pause
    } else {
        Page::Title
    };
    if b.back || b.pause {
        menu.open(match previous {
            Page::Playing => Page::Pause,
            Page::Pause => Page::Playing,
            Page::Options => back_page,
            _ => Page::Title,
        });
    } else if nav {
        let n = menu.entries(&profiles).len();
        let delta = if b.axis.y > 0. { 1 } else { n - 1 };
        menu.cursor = (menu.cursor + delta) % n;
    } else if b.confirm || adjust {
        match (previous, menu.cursor) {
            (Page::Title, 0) => {
                *game = profiles.resume();
                menu.open(Page::Playing);
            }
            (Page::Title, 4) | (Page::Pause, 2) => {
                *game = profiles.start_over();
                menu.open(Page::Playing);
            }
            (Page::Pause, 4) if menu.can_skip && game.skip_story(&profiles) => {
                menu.can_skip = false;
                menu.open(Page::Playing);
            }
            (Page::Pause, 0) => menu.open(Page::Playing),
            (Page::Title | Page::Pause, 1) => {
                menu.from_pause = previous == Page::Pause;
                menu.open(Page::Options);
            }
            (Page::Title, 2) => {
                profiles.active = 1 - profiles.active;
                profiles.save();
            }
            (Page::Title, 3) => {
                exit.write(AppExit::Success);
            }
            (Page::Options, i @ 0..=1) => {
                let slot = profiles.active;
                let a = &mut profiles.slots[slot];
                if i == 0 {
                    a.late = !a.late;
                } else {
                    a.early = !a.early;
                }
                profiles.save();
            }
            (Page::Options, i @ 2..=OPTION_SOUNDS) => {
                let slot = profiles.active;
                let prefs = &mut profiles.preferences[slot];
                match i {
                    2 => prefs.device = prefs.device.next(),
                    3 => prefs.tips = !prefs.tips,
                    4 => prefs.speech = !prefs.speech,
                    5 => prefs.text = !prefs.text,
                    6 => prefs.change_speed(adjust && b.axis.x < 0.),
                    7 => prefs.invert_y = !prefs.invert_y,
                    OPTION_MUSIC => prefs.music.change(adjust && b.axis.x < 0.),
                    _ => prefs.sounds.change(adjust && b.axis.x < 0.),
                }
                profiles.save();
            }
            (Page::Options, 10) => {
                menu.editor = Some(default());
                menu.cursor = 0;
            }
            (Page::Options, _) => menu.open(back_page),
            _ => menu.open(Page::Title),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_device_owns_movement_and_prompts_until_disconnect() {
        let mut app = App::new();
        app.init_resource::<Profiles>()
            .init_resource::<Menu>()
            .init_resource::<Actions>()
            .init_resource::<Journey>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<MouseInput>()
            .add_systems(PreUpdate, read_input);
        let world = app.world_mut();
        world.resource_mut::<Menu>().open(Page::Playing);
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::DPadUp);
        pad.analog_mut().set(GamepadAxis::RightStickX, 1.);
        let id = world.spawn(pad).id();
        let mut mouse = world.resource_mut::<MouseInput>();
        mouse.buttons.axis = Vec2::NEG_X;
        mouse.active = true;
        for (choice, expected, direction) in [
            (Device::Auto, Device::Mouse, Vec2::NEG_X),
            (Device::Keyboard, Device::Keyboard, Vec2::X),
            (Device::Mouse, Device::Mouse, Vec2::NEG_X),
            (Device::Controller, Device::Controller, Vec2::NEG_Y),
        ] {
            app.world_mut().resource_mut::<Profiles>().preferences[0].device = choice;
            app.update();
            let world = app.world();
            assert_eq!(world.resource::<Actions>().direction, direction);
            assert_eq!(
                world.resource::<Actions>().look != Vec2::ZERO,
                expected == Device::Controller
            );
            assert_eq!(
                world
                    .resource::<Menu>()
                    .device(world.resource::<Profiles>()),
                expected
            );
        }
        app.world_mut().despawn(id);
        app.update();
        let world = app.world();
        let profile = world.resource::<Profiles>();
        let menu = world.resource::<Menu>();
        assert_eq!(menu.page, Page::Pause);
        assert_eq!(menu.device(profile), Device::Keyboard);
        assert_eq!(profile.prefs().device, Device::Controller);
        assert_eq!(world.resource::<Actions>().direction, Vec2::ZERO);
    }

    #[test]
    fn right_stick_filters_drift_and_caps_diagonal_speed() {
        let mut p = Gamepad::default();
        p.analog_mut().set(GamepadAxis::RightStickX, 0.12);
        p.analog_mut().set(GamepadAxis::RightStickY, -0.08);
        assert_eq!(gamepad(&p, default()).look, Vec2::ZERO);
        p.analog_mut().set(GamepadAxis::RightStickX, 1.);
        p.analog_mut().set(GamepadAxis::RightStickY, 1.);
        p.digital_mut().press(GamepadButton::RightThumb);
        let b = gamepad(&p, default());
        assert!(b.center && b.look.is_normalized() && b.look.y > 0.);
        assert_eq!(b.axis, Vec2::ZERO);
    }

    #[test]
    fn left_stick_points_toward_garden() {
        let mut p = Gamepad::default();
        p.analog_mut().set(GamepadAxis::LeftStickY, 0.8);
        assert!(gamepad(&p, default()).axis.y < -0.7);
        p.analog_mut().set(GamepadAxis::LeftStickY, 0.08);
        assert_eq!(gamepad(&p, default()).axis, Vec2::ZERO);
    }

    #[test]
    fn mapped_controller_buttons_and_dpad() {
        let mut p = Gamepad::default();
        for b in [
            GamepadButton::South,
            GamepadButton::North,
            GamepadButton::Start,
            GamepadButton::DPadUp,
            GamepadButton::West,
            GamepadButton::RightTrigger,
        ] {
            p.digital_mut().press(b);
        }
        let b = gamepad(&p, default());
        assert!(b.jump && b.use_it && b.confirm && b.pause && b.place);
        assert_eq!(b.cycle, 1);
        assert_eq!(b.axis, Vec2::NEG_Y);
    }
}
