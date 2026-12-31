use super::*;

/// Two visits to the bedroom: the owl comes off its sheet with the camera, sits
/// down, moves on, and is a picture again in the garden. The second time it
/// flies while Leonie plays on.
pub(super) fn owl_route(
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
        game.player.feet = feet;
        game.player.previous = feet;
        game.heart.companion = feet + vec3(0.88, 0.58, 0.);
    };
    if r.frame.is_multiple_of(600) {
        println!("Step {} at {:?}", r.step, game.player.feet);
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
                r.rung = Some(game.player.feet);
            }
            if r.browsed.is_multiple_of(120) {
                shoot(&format!("nochmal{}", r.browsed / 120));
            }
            next = r.browsed == 60 * 8;
        }
        _ => {
            assert!(game.bird(0.).is_some(), "It never came");
            assert!(
                game.player.feet.distance(r.rung.unwrap()) > 1.,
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
