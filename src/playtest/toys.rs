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
    match r.step {
        // Put the player next to each prop, then exercise the actual action bindings.
        100 => {
            *game = Journey::default();
            let g = &mut *game;
            for toy in Toy::ALL {
                g.friends.pickup(toy);
                if toy != Toy::Cat {
                    g.friends
                        .put_down(g.player.feet, 0., g.cat.position, &g.bricks);
                }
            }
            r.wait = 24;
        }
        101 => input.press(KeyF, West),
        102 => {
            assert!(
                game.friends
                    .placed
                    .iter()
                    .flatten()
                    .all(|p| p.y == crate::movement::BED)
            );
            assert!(game.friends.held.is_none());
            input.press(Space, South);
            r.wait = 21;
        }
        103 => {
            assert_eq!(game.player.bounce.level, 1);
            shoot("plush-jump");
        }
        104 => {
            *game = Journey::default();
            game.player.feet = Vec3::new(crate::movement::DEN, 0.01, -2.14);
            game.player.previous = game.player.feet;
            game.player.yaw = std::f32::consts::PI;
            game.friends.pickup(Toy::Bunny);
            r.wait = 35;
        }
        105 => input.press(KeyF, West),
        106 => {
            assert_eq!(game.interaction(), Some(Interaction::Pickup(Toy::Bunny)));
            shoot("plush-den");
        }
        107 => input.press(KeyE, North),
        108 => {
            assert_eq!(game.friends.held, Some(Toy::Bunny));
            *game = Journey::default();
            // Two parts of the original four lie here.
            game.player.feet = Vec3::new(4.15, 0.01, 1.9);
            game.player.previous = game.player.feet;
            r.wait = 35;
        }
        109 => {
            assert!(matches!(game.interaction(), Some(Interaction::Lift(_))));
            input.press(KeyE, North);
        }
        110 => {
            assert!(game.bricks.carried.is_some());
            assert_eq!(game.interaction(), Some(Interaction::Set));
            input.press(KeyE, North);
        }
        111 => shoot("tower"),
        112 => input.press(KeyE, North),
        113 => {
            assert!(game.bricks.carried.is_some());
            input.press(KeyF, West);
        }
        114 => {
            assert!(game.bricks.carried.is_none());
            println!("Plush and stacking checks passed ({device})");
            r.finished = true;
            return;
        }
        _ => unreachable!(),
    }
    r.advance(game);
}
