use super::*;

/// Stand still on the slide, ride it, run up again and ride once more.
pub(super) fn slide_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    pad: &mut Gamepad,
    shoot: &mut impl FnMut(&str),
) {
    use crate::movement::{EDGE, SLIDE};
    let down = game.player.feet.z - EDGE;
    let stick = match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::default();
            game.player.feet = vec3(SLIDE + 0.45, crate::movement::BED + 0.01, EDGE - 0.5);
            game.player.previous = game.player.feet;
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
            assert!(
                game.player.feet.y < 0.03 && down > 3.5,
                "{:?}",
                game.player.feet
            );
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
        assert!(
            !game.airborne(),
            "Lost the ground at {:?}",
            game.player.feet
        );
    }
    pad.analog_mut().set(GamepadAxis::LeftStickY, stick);
}
