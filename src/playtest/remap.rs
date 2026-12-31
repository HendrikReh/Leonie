//! Exercise ordinary menu buttons, including an occupied button and confirmation.
use super::*;
use crate::{actions::Action, bindings::Pad};
pub(super) fn run(
    r: &mut Run,
    menu: &mut Menu,
    profiles: &Profiles,
    pad: &mut Gamepad,
    shoot: &mut dyn FnMut(&str),
) {
    use GamepadButton::*;
    let b = match r.frame {
        60 => {
            menu.open(Page::Options);
            menu.cursor = 10;
            return;
        }
        70 => {
            shoot("options");
            return;
        }
        76 | 90 | 96 | 116 | 142 => South,
        80 | 84 => DPadUp,
        100 => North,
        108 => {
            shoot("conflict");
            return;
        }
        112 => DPadDown,
        124 => {
            let map = profiles.reload().prefs().bindings;
            assert_eq!(map.button(Action::Jump), Pad::Triangle);
            assert_eq!(map.button(Action::Use), Pad::Cross);
            shoot("remapped");
            return;
        }
        128 | 132 | 136 => East,
        240 => {
            assert_eq!(menu.page, Page::Playing);
            shoot("mapped-play");
            return;
        }
        252 => {
            println!("R4 remap route passed");
            r.finished = true;
            return;
        }
        _ => return,
    };
    pad.digital_mut().press(b);
}
