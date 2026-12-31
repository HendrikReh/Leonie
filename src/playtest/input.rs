use super::*;
use crate::actions::Action;

// Feed a logical cursor position directly to the game. The desktop pointer stays put.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct MouseDriver<'w, 's> {
    pub(super) buttons: ResMut<'w, ButtonInput<MouseButton>>,
    pub(super) mouse: ResMut<'w, MouseInput>,
    pub(super) targets: Query<
        'w,
        's,
        (
            &'static Click,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    pub(super) cameras: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera3d>>,
    pub(super) target: Option<Res<'w, CaptureTarget>>,
    pub(super) profiles: ResMut<'w, Profiles>,
    pub(super) dragging: Local<'s, bool>,
}
impl MouseDriver<'_, '_> {
    pub(super) fn click(&mut self, target: Click) {
        let (_, node, t) = self
            .targets
            .iter()
            .find(|(c, _, _)| **c == target)
            .unwrap_or_else(|| panic!("Missing mouse action {target:?}"));
        self.mouse.test_cursor = Some(t.translation * node.inverse_scale_factor());
        self.buttons.press(MouseButton::Left);
    }
    pub(super) fn play(&mut self, key: KeyCode, feet: Vec3) {
        use KeyCode::*;
        match key {
            Space => self.buttons.press(MouseButton::Right),
            KeyQ => self.click(Click::Do(Action::Previous)),
            KeyR => self.click(Click::Do(Action::Next)),
            KeyE => self.click(Click::Do(Action::Use)),
            KeyF => self.click(Click::Do(Action::Place)),
            KeyC => self.click(Click::Do(Action::Stomp)),
            Escape => self.click(Click::Do(Action::Pause)),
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
    pub(super) fn drag(&mut self, direction: Vec2, feet: Vec3) {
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

/// The key with the same meaning as a button of the controller
pub(super) fn key_for(button: GamepadButton) -> KeyCode {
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

pub(super) struct Buttons<'a, 'w, 's> {
    pub pointer: &'a mut MouseDriver<'w, 's>,
    pub keys: &'a mut ButtonInput<KeyCode>,
    pub pad: &'a mut Gamepad,
    pub mouse: bool,
    pub controller: bool,
    pub feet: Vec3,
}

impl Buttons<'_, '_, '_> {
    pub fn press(&mut self, key: KeyCode, button: GamepadButton) {
        if self.mouse {
            self.pointer.play(key, self.feet);
        } else if self.controller {
            self.pad.digital_mut().press(button);
        } else {
            self.keys.press(key);
        }
    }
}
