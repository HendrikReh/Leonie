use super::*;

pub(super) fn run(stage: Stage) {
    let Stage {
        r,
        game,
        shoot,
        mut input,
        device,
        ..
    } = stage;
    use GamepadButton::*;
    use KeyCode::*;
    use fixtures::travel;
    let mouse = input.mouse;
    match r.step {
        180 => {
            travel(game, crate::garden::at(-4.37, 0., -1.96));
            r.wait = 32;
        }
        181 => {
            input.press(KeyF, West);
            r.wait = 417;
        }
        182 => {
            assert!(game.lumies.portal_ready());
            assert_eq!(game.magic.hearts, 0);
            shoot("guide");
        }
        183 => {
            travel(game, crate::garden::at(0., 0., -1.23));
            r.wait = 41;
        }
        184 => {
            shoot("arch");
        }
        185 => {
            if game.travel_time().is_none() {
                input.press(KeyW, DPadUp);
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
            if (mouse || r.pad) && game.player.feet.x > crate::portal::SKY.x - 1.58 {
                input.press(KeyA, DPadLeft);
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
            if !game.passage.island() {
                return;
            }
            assert_eq!(game.travel_line(), Some(crate::voice::Line::Chapter));
            assert_eq!(game.lumies.saved, 1);
            assert!(game.player.grounded);
            assert!(input.pointer.profiles.resume().passage.island());
            r.wait = 62;
        }
        193 => {
            shoot("chapter");
            r.wait = 153;
        }
        194 => {
            if game.player.feet.z > 0.08 {
                input.press(KeyW, DPadUp);
                return;
            }
            r.wait = 38;
        }
        195 => {
            assert_eq!(game.garden_hint(), Some(crate::voice::Line::WakeTree));
            shoot("root");
        }
        196 => {
            input.press(KeyF, West);
            r.wait = 87;
        }
        197 => {
            assert!(game.passage.bloomed);
            shoot("bloom");
        }
        198 => {
            let dust = game.passage.dust;
            *game = input.pointer.profiles.resume();
            assert!(game.passage.island() && game.passage.bloomed);
            assert_eq!(game.passage.dust, dust);
            r.wait = 46;
        }
        199 => {
            if game.player.feet.x > crate::portal::BACK.x + 0.12 {
                input.press(KeyA, DPadLeft);
                return;
            }
            r.wait = 34;
        }
        200 => {
            assert_eq!(game.interaction(), Some(Interaction::BackGarden));
            shoot("apple");
        }
        201 => {
            input.press(KeyE, North);
            r.wait = 42;
        }
        202 => {
            assert!(game.enchanted() && game.lumies.portal_ready());
            assert!(!input.pointer.profiles.resume().passage.island());
            assert!(game.passage.bloomed);
            assert_eq!(game.passage.start(), None);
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
            travel(game, crate::garden::at(start.x, start.y, start.z));
            r.wait = 40;
        }
        211 | 215 => {
            input.press(Space, South);
            r.wait = 20;
        }
        212 | 216 => {
            assert!(!game.player.grounded);
            input.press(Space, South);
            r.holding = Some(Space);
            r.film_frame = 0;
            r.wait = 8;
        }
        213 | 217 => {
            if !game.player.grounded {
                let run = r.step == 217;
                if run {
                    if r.film_frame < 60 {
                        input.press(KeyD, DPadRight);
                    } else {
                        input.press(KeyW, DPadUp);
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
        _ => unreachable!(),
    }
    r.advance(game);
}
