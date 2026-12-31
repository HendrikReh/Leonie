use super::*;

pub(super) fn run(stage: Stage) {
    let Stage {
        r,
        game,
        shoot,
        menu,
        mut input,
        device,
        ..
    } = stage;
    use crate::{
        enchantment::{BUNNIES, DOOR, Wonder::*},
        garden::{CAPS, CARROT, PICNIC, POND},
    };
    use GamepadButton::*;
    use KeyCode::*;
    use fixtures::travel;
    match r.step {
        120 => {
            shoot("ready");
            r.wait = 15;
        }
        121 => {
            input.press(KeyF, West);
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
            travel(game, CAPS[0]);
            r.wait = 24;
        }
        124 => {
            input.press(Space, South);
            r.wait = 18;
        }
        125 => {
            assert!(!game.player.grounded);
            input.press(Space, South);
            r.wait = 15;
        }
        126 => {
            assert!(game.magic.knows(Spring));
            shoot("spring");
        }
        127 => {
            if !game.player.grounded {
                return;
            }
            travel(game, POND);
            r.wait = 30;
        }
        128 => {
            input.press(Space, South);
            r.holding = Some(Space);
            r.wait = 40;
        }
        129 => {
            assert!(game.magic.knows(Bubbles));
            r.holding = None;
            shoot("glide");
        }
        130 => {
            if !game.player.grounded {
                return;
            }
            travel(game, CARROT);
            r.wait = 35;
        }
        131 => {
            input.press(Space, South);
            r.wait = 16;
        }
        132 => {
            input.press(KeyC, East);
            r.wait = 30;
        }
        133 => {
            assert_eq!(menu.page, Page::Playing);
            assert!(game.magic.knows(Roots));
            shoot("carrot-slam");
        }
        134 => {
            travel(game, DOOR + Vec3::Z * 0.96);
            r.wait = 30;
        }
        135 => {
            assert_eq!(game.interaction(), Some(Interaction::Investigate));
            input.press(KeyE, North);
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
            travel(game, BUNNIES + Vec3::Z * 3.6);
            r.wait = 26;
        }
        138 => {
            assert_eq!(game.aim(false), None);
            assert_eq!(game.aim(true), Some(Hats));
            input.press(KeyF, West);
            r.holding = Some(KeyF);
            r.wait = 72;
        }
        139 => {
            assert!(
                game.heart
                    .pulse
                    .is_some_and(|wave| wave.mode == game.content.stone.charged)
                    && game.magic.knows(Hats)
            );
            r.holding = None;
            travel(game, BUNNIES + Vec3::Z * 0.96);
            r.wait = 45;
        }
        140 => shoot("hats"),
        141 => {
            travel(game, PICNIC + Vec3::Z * 0.69);
            r.wait = 35;
        }
        142 => {
            input.press(KeyE, North);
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
            input.press(KeyE, North);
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
            assert_eq!(input.pointer.profiles.resume().magic.hearts, 127);
            travel(game, crate::garden::at(0., 0., 0.));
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
        _ => unreachable!(),
    }
    r.advance(game);
}
