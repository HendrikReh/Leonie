use super::*;

pub(super) fn run(stage: Stage) {
    let Stage {
        r,
        game,
        shoot,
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
        45 if r.pad => {
            shoot("garden");
            r.step = 80;
            return;
        }
        // Explore both sides without following the guide, then rejoin the path.
        80 => {
            if x > crate::garden::X - 8.32 {
                input.press(KeyA, DPadLeft);
                next = false;
            }
        }
        81 => {
            assert!(game.garden.cat_start.is_some());
            if z > 0.22 {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                shoot("hidden-path");
            }
        }
        82 => {
            if x < crate::garden::X - 5.8 {
                input.press(KeyD, DPadRight);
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
                input.press(KeyD, DPadRight);
                next = false;
            } else if z < 4.96 {
                input.press(KeyS, DPadDown);
                next = false;
            }
        }
        85 => {
            if x < crate::garden::X + 5.9 {
                input.press(KeyD, DPadRight);
                next = false;
            } else {
                assert!(game.garden.picnic_start.is_some());
                r.wait = 16;
            }
        }
        86 => shoot("picnic"),
        87 => {
            if z > 0.84 {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                assert!(game.garden.frog_start.is_some());
                r.wait = 20;
            }
        }
        88 => shoot("frog"),
        89 => {
            if x > crate::garden::X + 0.10 {
                input.press(KeyA, DPadLeft);
                next = false;
            } else {
                assert!(
                    game.player.grounded && game.garden.lit == [None; 3],
                    "feet {:?} grounded {} buds {:?}",
                    game.player.feet,
                    game.player.grounded,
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
                input.press(KeyA, DPadLeft);
                next = false;
            } else if z > 1.3 {
                input.press(KeyW, DPadUp);
                next = false;
            }
        }
        46 => {
            assert!(game.player.grounded);
            input.press(Space, South);
        }
        47 => {
            if !game.player.grounded {
                return;
            }
            assert!(game.garden.lit[0].is_some());
            if x >= crate::garden::X {
                shoot("first-bud");
            }
            if x > crate::garden::X - 3.05 {
                input.press(KeyA, DPadLeft);
                next = false;
            }
        }
        48 => {
            if z > -1.65 {
                input.press(KeyW, DPadUp);
                next = false;
            }
        }
        49 => input.press(Space, South),
        50 => {
            if !game.player.grounded {
                return;
            }
            assert!(game.garden.lit[1].is_some());
            if x < crate::garden::X + 3.05 {
                input.press(KeyD, DPadRight);
                next = false;
            }
        }
        51 => input.press(Space, South),
        52 => {
            if !game.player.grounded {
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
                input.press(KeyA, DPadLeft);
                next = false;
            }
        }
        56 => {
            if z < 6.12 {
                input.press(KeyS, DPadDown);
                next = false;
            } else if x < crate::garden::GATE.x - 0.1 {
                input.press(KeyD, DPadRight);
                next = false;
            }
        }
        57 => {
            assert_eq!(game.interaction(), Some(Interaction::Return));
            input.press(KeyE, North);
        }
        58 => {
            assert!(!game.outside());
            if game.interaction() != Some(Interaction::Leave) {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                input.press(KeyE, North);
            }
        }
        59 => {
            assert!(game.outside() && game.garden.complete(game.tick));
            if x > crate::garden::X + 0.08 {
                input.press(KeyA, DPadLeft);
                next = false;
            } else if game.interaction() != Some(Interaction::Inspect) {
                input.press(KeyW, DPadUp);
                next = false;
            } else {
                r.step = 65;
                r.wait = 25;
                return;
            }
        }
        _ => unreachable!(),
    }
    if next {
        r.advance(game);
    }
}
