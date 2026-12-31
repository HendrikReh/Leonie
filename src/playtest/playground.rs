use super::*;

// Four visits per input device, alternating tips on and off. Reuse the
// normal route to select a mould, bake, decorate and jump on the cake.
pub(super) fn stomp_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    let awake = r.browsed % 4 >= 2;
    match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(awake);
            game.player.feet = crate::garden::at(18.9, 0.01, 2.95);
            game.player.previous = game.player.feet;
            if !awake {
                game.friends.put_down(
                    game.player.feet,
                    std::f32::consts::PI,
                    game.cat.position,
                    &game.bricks,
                );
                assert!(game.friends.held.is_none());
            }
            r.wait = 35;
            r.step = 56;
            return (Vec2::ZERO, None);
        }
        67 => r.step = 78,
        79 => {
            assert_eq!(game.awake(), awake);
            assert!(game.can_stomp());
            if r.browsed == 0 {
                shoot("stampfen");
            }
        }
        80 => {
            assert!(game.player.grounded && game.magic.impact.is_some());
            assert!(game.playground.sand.cakes.iter().all(|c| c.mould != 2));
            println!(
                "Stomp passed: {} awake={awake} tips={}",
                ["mouse", "keys", "pad"][r.browsed / 4],
                r.browsed.is_multiple_of(2)
            );
            r.browsed += 1;
            r.finished = r.browsed == 12;
            r.step = 0;
            return (Vec2::ZERO, None);
        }
        _ => {}
    }
    let first = r.browsed == 0;
    playground_route(r, game, menu, &mut |name| {
        if first {
            shoot(name);
        }
    })
}

/// Every toy behind the rose arch, from the first step through it to a cake.
pub(super) fn playground_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    use crate::playground::{CHUTE, DECK, Fun, Play::*, TOWER, on_deck, sand};
    use GamepadButton::*;
    let here = crate::playground::local(game.player.feet);
    let to = |x: f32, z: f32| {
        let way = vec2(x, z) - here;
        (way.length() > 0.12).then(|| way.normalize() * 0.95)
    };
    let kind = game.play_ride().map(|ride| ride.kind);
    let mut stick = Vec2::ZERO;
    let mut press = None;
    let mut next = false;
    // Walks to a spot, then goes on.
    let mut walk = |x: f32, z: f32, next: &mut bool| match to(x, z) {
        Some(way) => stick = way,
        None => *next = true,
    };
    let deck = TOWER.xz() - vec2(crate::garden::X, crate::garden::Z);
    if r.frame.is_multiple_of(1000) {
        println!("Step {} at {here:?}, {kind:?}", r.step);
    }
    let swing = game.playground.swings[0];
    match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(true);
            game.player.feet = crate::garden::at(8.0, 0.01, -0.3);
            game.player.previous = game.player.feet;
            r.wait = 50;
            next = true;
        }
        1 => walk(9.5, -0.3, &mut next),
        2 => walk(11.6, -1.5, &mut next),
        3 => {
            assert!(game.at_playground());
            shoot("eingang");
            next = true;
        }
        4 => walk(12.4, 0.8, &mut next),
        5 => walk(12.7, 3.05, &mut next),
        6 if game.interaction() != Some(Interaction::Play(Swing(0))) => stick.x = 0.9,
        6 | 30 => {
            press = Some(North);
            r.wait = 40;
            next = true;
        }
        7 if swing.reach() < 0.95 => stick.x = 0.95 * swing.rate.signum(),
        7 => {
            assert_eq!(kind, Some(Swing(0)));
            assert!(game.playground.ina_on(Fun::Swing(1)));
            shoot("schaukel");
            next = true;
        }
        8 if swing.angle < 0.45 || swing.rate < 1.2 => stick.x = 0.95 * swing.rate.signum(),
        8 => {
            press = Some(South);
            r.wait = 14;
            next = true;
        }
        9 => {
            assert!(game.playground.leapt.is_some() && !game.player.grounded);
            shoot("flug");
            next = true;
        }
        10 if !game.player.grounded => {}
        10 => {
            println!("Leapt to {here:?}");
            assert!(here.x > 14.6);
            next = true;
        }
        11 => walk(17.4, 0.4, &mut next),
        12 => walk(16.6, -0.9, &mut next),
        // Walking on is enough to climb.
        13 | 25 if !on_deck(game.player.feet) || kind.is_some() => {
            stick.y = -0.95;
            if (1.0..1.05).contains(&game.player.feet.y) {
                shoot(if r.step == 13 { "leiter" } else { "netz" });
            }
        }
        13 | 25 => next = true,
        14 => walk(deck.x + 0.6, deck.y - 0.45, &mut next),
        15 if kind.is_none() => {
            assert_eq!(
                game.interaction(),
                Some(Interaction::Play(Rails { home: false }))
            );
            press = Some(North);
            r.wait = 70;
            next = true;
        }
        16 | 20 if kind.is_some() => {
            stick.x = if r.step == 16 { 0.95 } else { -0.95 };
            if (19.5..19.6).contains(&here.x) {
                shoot(if r.step == 16 { "hangeln" } else { "zurueck" });
            }
        }
        16 | 20 if !game.player.grounded => {}
        16 => {
            assert!(
                here.x > 20.5 && game.player.feet.y < 0.1,
                "{:?}",
                game.player.feet
            );
            r.wait = 20;
            next = true;
        }
        17 | 18 => next = true,
        19 if game.interaction() != Some(Interaction::Play(Rails { home: true })) => {
            stick = to(21.0, -3.2).unwrap_or(Vec2::X * 0.9);
        }
        19 => {
            press = Some(North);
            r.wait = 80;
            next = true;
        }
        20 => {
            assert!(on_deck(game.player.feet), "{:?}", game.player.feet);
            next = true;
        }
        21 => walk(deck.x + 0.55, deck.y + 0.5, &mut next),
        22 if kind != Some(Pole) => stick.x = 0.95,
        22 => {
            r.wait = 32;
            next = true;
        }
        23 => {
            shoot("stange");
            next = true;
        }
        24 if kind.is_some() => {}
        24 => {
            assert!(game.player.feet.y < 0.1);
            let way = to(17.8, -0.55);
            stick = way.unwrap_or_default();
            next = way.is_none();
        }
        26 => walk(deck.x - 0.6, deck.y, &mut next),
        27 if kind != Some(Chute) => stick.x = -0.95,
        27 => {
            r.wait = 45;
            next = true;
        }
        28 => {
            shoot("rutsche");
            next = true;
        }
        29 if kind.is_some() || !game.player.grounded => {}
        29 => {
            println!("Slid to {here:?}");
            assert!(here.x < 12.2 && game.player.feet.y < 0.1);
            let mark = r.browsed;
            r.browsed += 1;
            // Up the slide: half the way with a rest, then to the top.
            r.step = if mark == 0 { 40 } else { 50 };
        }
        40 => walk(11.7, deck.y, &mut next),
        41 if here.x < 13.9 => {
            stick.x = 0.95;
            assert!(
                !game.airborne() || game.player.feet.y < 0.4,
                "{:?}",
                game.player.feet
            );
        }
        41 if kind != Some(Chute) => {}
        41 => {
            println!("Sat down at {here:?}");
            r.wait = 10;
            r.step = 28;
        }
        50 => walk(11.7, deck.y, &mut next),
        51 if !on_deck(game.player.feet) => stick.x = 0.95,
        51 => {
            println!("Ran up to the deck, {} parts", CHUTE.len());
            shoot("oben");
            next = true;
        }
        52 => walk(deck.x - 0.6, deck.y + 0.5, &mut next),
        53 if on_deck(game.player.feet) || kind.is_some() => stick.y = 0.95,
        53 => {
            assert!(game.player.feet.y < DECK);
            next = true;
        }
        54 => walk(17.4, 1.2, &mut next),
        55 => walk(18.9, 2.95, &mut next),
        56 => walk(18.9, 3.6, &mut next),
        57..=59 => {
            press = Some(RightTrigger);
            r.wait = 14;
            next = true;
        }
        60 => {
            assert_eq!(game.interaction(), Some(Interaction::Play(Bake)));
            shoot("foermchen");
            press = Some(North);
            r.wait = 26;
            next = true;
        }
        61 => {
            shoot("backen");
            next = true;
        }
        62 | 64 | 66 if kind.is_some() => {}
        62 | 64 => {
            assert_eq!(game.interaction(), Some(Interaction::Play(Adorn)));
            press = Some(North);
            r.wait = 12;
            next = true;
        }
        63 | 65 => next = true,
        66 => {
            let cake = game.playground.sand.cakes[0];
            assert_eq!((cake.mould, cake.deco), (2, 2));
            shoot("kuchen");
            next = true;
        }
        67 => walk(18.65, 3.6, &mut next),
        // Turn towards a glittering spot.
        68 => {
            stick = vec2(-0.45, 0.0);
            r.wait = 0;
            next = here.x < 18.2;
        }
        69..=71 => {
            press = Some(LeftTrigger);
            r.wait = 14;
            next = true;
        }
        72 => walk(17.75, 4.1, &mut next),
        73 => {
            stick.y = 0.6;
            next = here.y > 4.2;
        }
        74 => {
            assert_eq!(game.interaction(), Some(Interaction::Play(Dig)));
            press = Some(North);
            r.wait = 75;
            next = true;
        }
        75 => {
            assert_eq!(game.playground.sand.found.count_ones(), 1);
            shoot("schatz");
            r.wait = 130;
            next = true;
        }
        76 => {
            shoot("schale");
            next = true;
        }
        77 => walk(18.9, 3.6, &mut next),
        78 => {
            press = Some(South);
            r.wait = 14;
            next = true;
        }
        79 => {
            press = Some(East);
            r.wait = 30;
            next = true;
        }
        80 => {
            let left = &game.playground.sand.cakes;
            assert!(left.iter().all(|c| c.mould != 2), "{left:?}");
            next = true;
        }
        81 => walk(18.9, 2.0, &mut next),
        82 => walk(16.4, 2.6, &mut next),
        // Ina does not wait for ever.
        83 if !game.playground.ina_on(Fun::Swing(1)) => {}
        83 => {
            r.wait = 200;
            next = true;
        }
        84 => {
            shoot("ina");
            println!(
                "Playground passed, {} treasure kinds",
                sand::TREASURES.len()
            );
            r.finished = true;
        }
        _ => panic!("Step {} at {here:?}, {kind:?}", r.step),
    }
    if next {
        r.step += 1;
    }
    (stick, press)
}
