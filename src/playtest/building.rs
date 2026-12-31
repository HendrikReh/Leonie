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
    assert!(
        std::env::var_os("LEONIE_BAU_TEST").is_some(),
        "another route ran into the steps of the building corner"
    );
    use GamepadButton::*;
    use KeyCode::*;
    let x = game.player.feet.x;
    let z = if game.outside() && !game.at_tree() && !game.in_tunnel() {
        game.player.feet.z - crate::garden::Z
    } else {
        game.player.feet.z
    };
    let feet = game.player.feet;
    let mut next = true;
    use crate::bricks::{Choice, Kind, SET, U, cards::CARDS};
    // The gate of the fifth card on the rug: part, corner and height
    const GATE: [(Kind, i32, f32); 4] = [
        (Kind::Pillar, 1, 0.),
        (Kind::Pillar, 4, 0.),
        (Kind::Arch, 1, 2. * U),
        (Kind::Roof, 2, 4. * U),
    ];
    const ROW: i32 = 3;
    let place = |game: &mut Journey, at: Vec3, yaw: f32| {
        game.player.feet = at + Vec3::Y * 0.01;
        game.player.previous = game.player.feet;
        game.player.yaw = yaw;
    };
    let chest = vec3(5.72, 0., 3.12);
    let step = r.step - 500;
    // Five steps for each part: to the chest, browse, take, carry, set
    if step < 20 {
        let (kind, corner, high) = GATE[step / 5];
        match step % 5 {
            0 => {
                place(game, chest, 1.2);
                r.wait = 45;
            }
            1 => {
                assert_eq!(game.interaction(), Some(Interaction::Chest));
                if game.bricks.choice != Choice::Part(kind) {
                    input.press(KeyR, RightTrigger);
                    r.wait = 12;
                    next = false;
                } else {
                    shoot(&format!("bau-truhe-{}", step / 5));
                    r.wait = 14;
                }
            }
            2 => {
                input.press(KeyE, North);
                r.wait = 25;
            }
            3 => {
                let i = game.bricks.carried.expect("a part in her hands");
                assert_eq!(SET[i], kind);
                // In front of the row, facing it
                let middle = (corner as f32 + kind.wide() as f32 * 0.5) * U;
                place(
                    game,
                    vec3(middle, 0., ROW as f32 * U + U + 0.45),
                    std::f32::consts::PI,
                );
                r.wait = 40;
            }
            _ => {
                let goal = game.bricks.preview.expect("a place for the part");
                assert_eq!((goal.x, goal.z), (corner, ROW), "{kind:?} {goal:?}");
                assert!((goal.y - high).abs() < 0.01, "{kind:?} {goal:?}");
                assert_eq!(game.interaction(), Some(Interaction::Set));
                if !r.shot {
                    shoot(&format!("bau-vorschau-{}", step / 5));
                    r.wait = 12;
                }
                if kind == Kind::Pillar && r.browsed < 4 {
                    // Once around: a square part ends as it began.
                    input.press(KeyQ, LeftTrigger);
                    r.browsed += 1;
                    r.wait = 9;
                    next = false;
                } else if r.wait == 0 || r.shot {
                    input.press(KeyE, North);
                    r.shot = false;
                    r.wait = 32;
                } else {
                    r.shot = true;
                    next = false;
                }
            }
        }
    } else {
        let gate = vec3(3. * U, 0., (ROW as f32 + 0.5) * U);
        match step {
            20 => {
                let party = game.bricks.party.as_ref().expect("the gate is a picture");
                assert_eq!(CARDS[party.card].name, "Tor");
                assert_eq!(game.bricks.stars, 1 << party.card);
                place(game, gate + vec3(0.9, 0., 1.5), 3.6);
                r.wait = 60;
            }
            21 => {
                shoot("bau-feier");
                r.wait = 330;
            }
            22 => {
                assert!(game.bricks.party.is_none() && game.bricks.card.is_none());
                place(game, gate + vec3(0., 0., 1.), std::f32::consts::PI);
                r.wait = 10;
            }
            // Straight through the gate, then against a pillar
            23 if z > gate.z - 0.75 => {
                input.press(KeyW, DPadUp);
                next = false;
            }
            24 => {
                shoot("bau-durch-das-tor");
                assert!((x - gate.x).abs() < 0.2, "{feet}");
                place(game, vec3(1.5 * U, 0., gate.z + 0.8), std::f32::consts::PI);
                r.wait = 10;
            }
            25..=54 => input.press(KeyW, DPadUp),
            55 => {
                assert!(z > gate.z + U * 0.5 + 0.2, "walked into the pillar: {feet}");
                let next_visit = input.pointer.profiles.reload().start_over();
                assert!(next_visit.bricks.any(), "nothing saved");
                assert_eq!(next_visit.bricks.stars, game.bricks.stars);
                // A friend sits on the arch and has to come down unharmed.
                game.friends.placed[Toy::Panda as usize] =
                    Some(vec3(1.5 * U, 4. * U + 0.04, gate.z));
                place(game, gate + vec3(0., 0., 0.75), std::f32::consts::PI);
                r.wait = 10;
            }
            56 => {
                input.press(Space, South);
                r.wait = 14;
            }
            57 => {
                input.press(KeyC, East);
                r.wait = 34;
            }
            58 => {
                shoot("bau-umwerfen");
                r.wait = 170;
            }
            59 => {
                assert!(
                    (0..SET.len())
                        .filter_map(|i| game.bricks.place(i))
                        .all(|p| p.y == 0.)
                );
                let panda = game.friends.placed[Toy::Panda as usize].expect("still here");
                assert!(panda.y < 0.1, "{panda}");
                shoot("bau-umgeworfen");
                r.wait = 12;
            }
            60 => {
                // Stairs of three steps to climb
                game.bricks.town(&[
                    (Kind::Cube, 2, 3, 0),
                    (Kind::Cube, 3, 3, 0),
                    (Kind::Cube, 3, 3, 0),
                    (Kind::Cube, 4, 3, 0),
                    (Kind::Cube, 4, 3, 0),
                    (Kind::Cube, 4, 3, 0),
                ]);
                place(game, vec3(0.3, 0., gate.z), std::f32::consts::FRAC_PI_2);
                r.wait = 20;
            }
            61 if game.player.feet.y < 3. * U - 0.03 || !game.player.grounded => {
                // One step after the other: jump, then stop above its middle.
                if game.player.grounded {
                    r.browsed = (game.player.feet.y / U + 0.1) as usize;
                }
                let middle = (2.5 + r.browsed as f32) * U;
                if game.player.grounded && x > middle - 0.52 {
                    input.press(Space, South);
                } else if x < middle - 0.05 {
                    input.press(KeyD, DPadRight);
                }
                next = false;
            }
            62 => {
                shoot("bau-treppe");
                r.wait = 12;
            }
            63 => {
                place(game, chest, 1.2);
                r.wait = 40;
            }
            // Hold the button until everything flies home.
            64 => {
                assert!(game.bricks.any());
                input.press(KeyF, West);
                r.holding = Some(KeyF);
                r.wait = 60;
            }
            65 => {
                shoot("bau-halten");
                r.wait = 40;
            }
            66 => {
                assert!(!game.bricks.any());
                shoot("bau-aufraeumen");
                r.holding = None;
                r.wait = 70;
            }
            67 if game.bricks.choice != Choice::Card(5) => {
                input.press(KeyQ, LeftTrigger);
                r.wait = 12;
                next = false;
            }
            68 => {
                r.wait = 40;
            }
            69 => {
                shoot("bau-karte");
                r.wait = 10;
            }
            70 => input.press(KeyE, North),
            71 => {
                assert_eq!(game.bricks.card, Some(5));
                r.wait = 20;
            }
            72 => {
                shoot("bau-karte-gewaehlt");
                r.wait = 10;
            }
            // A cube with a friend on top slides ahead until another one stops it.
            73 => {
                game.bricks
                    .town(&[(Kind::Cube, 0, 3, 0), (Kind::Cube, 7, 3, 0)]);
                game.friends.placed[Toy::Panda as usize] = Some(vec3(0.5 * U, U + 0.04, gate.z));
                place(game, vec3(-0.9, 0., gate.z), std::f32::consts::FRAC_PI_2);
                r.wait = 30;
                r.browsed = 0;
            }
            74 if r.browsed < 150 => {
                input.press(KeyD, DPadRight);
                r.browsed += 1;
                if r.browsed == 55 {
                    assert!(game.bricks.slides(0) && game.bricks.lean > 0.8);
                    shoot("bau-schieben");
                }
                next = false;
            }
            75 => r.wait = 60,
            76 => {
                let cube = game.bricks.place(0).expect("the cube");
                assert_eq!((cube.x, cube.z, cube.y), (6, 3, 0.), "{cube:?}");
                let panda = game.friends.placed[Toy::Panda as usize].expect("still on top");
                assert!(
                    panda.distance(vec3(6.5 * U, U + 0.04, gate.z)) < 0.02,
                    "{panda}"
                );
                let next_visit = input.pointer.profiles.reload().start_over();
                assert_eq!(next_visit.bricks.place(0), Some(cube));
                shoot("bau-geschoben");
                r.wait = 12;
            }
            // She pushes a flat beam instead of stumbling over it.
            77 => {
                game.bricks.town(&[(Kind::Beam, 1, 2, 1)]);
                game.friends.placed[Toy::Panda as usize] = None;
                place(game, vec3(-0.6, 0., gate.z), std::f32::consts::FRAC_PI_2);
                r.wait = 30;
                r.browsed = 0;
            }
            78 if r.browsed < 70 => {
                input.press(KeyD, DPadRight);
                r.browsed += 1;
                assert!(feet.y < 0.05, "climbed the beam: {feet}");
                if r.browsed == 50 {
                    shoot("bau-balken");
                }
                next = false;
            }
            79 => r.wait = 60,
            80 => {
                let beam = (0..SET.len()).find_map(|i| game.bricks.place(i));
                let beam = beam.expect("the beam");
                assert!(beam.x >= 4 && beam.y == 0., "{beam:?}");
                println!(
                    "Bau passed: chest, gate, party, walk through, topple, stairs, tidy, card, push ({device})"
                );
                r.finished = true;
            }
            _ => {}
        }
    }
    if next {
        r.step += 1;
        r.wait = r.wait.max(1);
    } else if r.frame.is_multiple_of(60) {
        println!("Bau {step} {feet} {}", game.bricks.any());
    }
    assert!(r.frame < 6000, "Bau {step} {feet}");
}
