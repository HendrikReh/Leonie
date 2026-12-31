use super::*;

pub(super) fn run(stage: Stage) {
    let Stage {
        r,
        game,
        shoot,
        menu,
        mut input,
        ..
    } = stage;
    use GamepadButton::*;
    use KeyCode::*;
    let x = game.player.feet.x;
    let z = if game.outside() && !game.at_tree() && !game.in_tunnel() {
        game.player.feet.z - crate::garden::Z
    } else {
        game.player.feet.z
    };
    let mut next = true;
    match r.step {
        0 => {
            assert_eq!(menu.page, Page::Title);
            shoot("title");
        }
        1 => input.press(ArrowDown, DPadDown),
        2 => input.press(Enter, South),
        3 => {
            assert_eq!(menu.page, Page::Options);
            shoot("settings");
            input.press(Enter, South);
        }
        4 => input.press(ArrowDown, DPadDown),
        5 => input.press(Enter, South),
        6 => shoot("early-jump"),
        7 => input.press(ArrowUp, DPadUp),
        8 => input.press(Enter, South),
        9 => input.press(ArrowDown, DPadDown),
        10 => input.press(Enter, South),
        11 => input.press(Escape, East),
        12 => {
            if menu.page == Page::Title {
                input.press(Enter, South);
                r.wait = 50;
                return;
            }
            assert_eq!(menu.page, Page::Playing);
            let h = game.player.feet.y - crate::movement::BED;
            if !game.player.grounded {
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
                input.press(Space, South);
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
            if !game.player.grounded {
                return;
            }
            let target = if r.pad {
                Interaction::Down
            } else {
                Interaction::Slide
            };
            if game.interaction() == Some(target) {
                input.press(KeyE, North);
            } else {
                next = false;
                if r.pad {
                    input.press(KeyA, DPadLeft);
                } else {
                    input.press(KeyD, DPadRight);
                }
            }
        }
        14 => {
            if game.riding().is_some() || game.player.feet.y > 0.1 {
                return;
            }
            shoot("rug");
        }
        15 => {
            if !r.pad {
                r.step = 20;
                return;
            }
            if game.player.feet.y < 0.96 {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                assert_eq!(game.riding(), Some(Interaction::Up));
                r.rung = Some(game.player.feet);
                r.wait = 18;
            }
        }
        16 => {
            assert_eq!(Some(game.player.feet), r.rung);
            shoot("ladder");
        }
        17 => {
            if game.player.feet.y > 0.56 {
                input.press(KeyS, DPadDown);
                next = false;
            } else {
                assert_eq!(game.riding(), Some(Interaction::Down));
            }
        }
        18 => {
            if game.riding().is_some() {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(game.on_bed());
                assert_eq!(
                    game.interaction(),
                    Some(Interaction::Down),
                    "top {:?} grounded {}",
                    game.player.feet,
                    game.player.grounded
                );
            }
        }
        19 => {
            if game.on_bed() || game.riding().is_some() {
                input.press(KeyS, DPadDown);
                next = false;
            } else {
                assert_eq!(
                    game.interaction(),
                    Some(Interaction::Up),
                    "bottom {:?} grounded {}",
                    game.player.feet,
                    game.player.grounded
                );
            }
        }
        20 => {
            if z < 2.1 {
                input.press(KeyS, DPadDown);
            } else if x > -3.72 {
                input.press(KeyA, DPadLeft);
            } else if x < -3.98 {
                input.press(KeyD, DPadRight);
            } else {
                r.step = 60;
                return;
            }
            next = false;
        }
        60 => {
            if z > -3.16 {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(game.crawling());
                r.wait = 25;
            }
        }
        61 => {
            shoot("den");
            input.press(Space, South);
        }
        62 => {
            assert!(game.player.grounded && game.crawling());
            if x < -3.10 {
                input.press(KeyD, DPadRight);
                next = false;
            }
        }
        63 => {
            assert!(game.crawling());
            shoot("den-side");
        }
        64 => {
            if z < 2.1 {
                input.press(KeyS, DPadDown);
                next = false;
            } else {
                assert!(!game.crawling());
                r.step = 21;
                return;
            }
        }
        21 => {
            if x < CAT_HOME.x - 0.04 {
                input.press(KeyD, DPadRight);
                next = false;
            }
        }
        22 => {
            if z > -1.54 {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(
                    game.cat.position.distance(CAT_HOME) > 0.22,
                    "cat at {:?}, player {:?}",
                    game.cat.position,
                    game.player.feet
                );
                shoot("wooden-cat");
            }
        }
        23 => {
            if z < 2.1 {
                input.press(KeyS, DPadDown);
                next = false;
            }
        }
        24 => {
            if x < 3.98 {
                input.press(KeyD, DPadRight);
                next = false;
            }
        }
        25 => {
            if z > -1.0 {
                input.press(KeyW, DPadUp);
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
            input.press(KeyQ, LeftTrigger);
            r.browsed += 1;
            shoot(&format!("cycle-{:02}", r.browsed));
            r.wait = 7;
            return;
        }
        27 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            r.browsed = 0;
            input.press(KeyR, RightTrigger);
        }
        28 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Ina)));
            shoot("choose");
        }
        29 => input.press(KeyQ, LeftTrigger),
        30 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            input.press(KeyE, North);
        }
        31 => {
            assert_eq!(game.friends.held, Some(Toy::Cat));
            input.press(KeyE, North);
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
            input.press(KeyF, West);
        }
        34 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Cat)));
            input.press(KeyR, RightTrigger);
        }
        35 => assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Ina))),
        36 => {
            input.press(KeyE, North);
        }
        37 => {
            assert_eq!(game.goal, Goal::Carry);
            input.press(KeyE, North);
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
                input.press(KeyS, DPadDown);
                next = false;
            }
        }
        40 => {
            assert_eq!(menu.page, Page::Playing);
            assert_eq!(game.goal, Goal::Follow);
            assert_eq!(game.friends.held, Some(Toy::Ina));
            input.press(KeyF, West);
        }
        41 => {
            assert!(game.friends.held.is_none());
            assert!(game.friends.placed[Toy::Ina as usize].is_some());
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Ina)));
            shoot("rug-ina");
        }
        42 => {
            if x > 0.46 {
                input.press(KeyA, DPadLeft);
                next = false;
            }
        }
        43 => {
            if game.interaction() == Some(Interaction::Leave) {
                input.press(KeyE, North);
            } else {
                input.press(KeyW, DPadUp);
                next = false;
            }
        }
        44 => {
            assert!(game.outside());
            assert_eq!(menu.page, Page::Playing);
            assert_eq!(game.friends.held, Some(Toy::Ina));
            r.wait = 45;
        }
        _ => unreachable!(),
    }
    if next {
        r.advance(game);
    }
}
