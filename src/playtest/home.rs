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
    let x = game.player.feet.x;
    let feet = game.player.feet;
    let mut next = true;
    use crate::home::Door::*;
    let mut walk = |key, button| {
        input.press(key, button);
        next = false;
    };
    let z = feet.z;
    match r.step {
        300 => shoot("zimmer-ausgang"),
        301 if z < 5.96 => walk(KeyS, DPadDown),
        302 => {
            assert!(game.in_home() && game.guide.is_none());
            shoot("flur");
            // First to the parents' room across the hall
            r.step = 339;
        }
        340 if z < 6.35 => walk(KeyS, DPadDown),
        341 => {
            assert_eq!(game.interaction(), Some(Interaction::Door(Parents)));
            input.press(KeyE, North);
            r.wait = 45;
        }
        342 => shoot("schlafzimmer-tuer"),
        343 if z < 9.5 => walk(KeyS, DPadDown),
        344 => {
            assert!(crate::home::parents(feet.xz()));
            shoot("schlafzimmer");
        }
        345 if x > -3.3 => walk(KeyA, DPadLeft),
        346 => input.press(Space, South),
        347 if x > -4.7 || !game.player.grounded => {
            if x > -4.7 {
                walk(KeyA, DPadLeft);
            } else {
                next = false;
            }
        }
        348 if game.player.bounce.level < crate::movement::MAX_BOUNCE => {
            if game.player.grounded {
                input.press(Space, South);
            }
            next = false;
        }
        // The highest jump ends 2.25 m above the bed.
        349 if feet.y < 2.75 => next = false,
        350 => {
            shoot("schlafzimmer-sprung");
        }
        351 if !game.player.grounded => next = false,
        352 => {
            assert!((feet.y - crate::home::SEAT).abs() < 0.05, "{feet}");
            shoot("schlafzimmer-bett");
        }
        353 if x < -1.95 => walk(KeyD, DPadRight),
        354 if z > 5.96 => walk(KeyW, DPadUp),
        355 => {
            assert!(game.home.open(Parents) && feet.y < 0.1);
            // Then into the foam at the end of the hall
            r.step = 359;
        }
        360 if x < -0.15 => walk(KeyD, DPadRight),
        361 => {
            assert_eq!(game.interaction(), Some(Interaction::Door(Bath)));
            input.press(KeyE, North);
            r.wait = 45;
        }
        362 => shoot("bad-tuer"),
        363 if x < 2.7 => walk(KeyD, DPadRight),
        364 => {
            assert!(crate::home::bathroom(feet.xz()));
            assert_eq!(game.interaction(), Some(Interaction::Tub), "{feet}");
            shoot("bad");
        }
        365 => {
            input.press(KeyE, North);
            r.wait = 24;
        }
        366 => {
            assert!(game.bathing());
            shoot("bad-hinein");
            r.wait = 110;
        }
        367 => {
            assert!(game.in_foam() && game.soak(0.) == 1., "{feet}");
            shoot("bad-schaum");
            r.wait = 12;
        }
        368 => {
            input.press(Space, South);
            r.wait = 60;
        }
        369 => {
            assert!(!game.bathing() && feet.y < 0.05, "{feet}");
            // Then clean hands, a shower and the toilet
            r.step = 389;
        }
        390 if x < 4.72 => walk(KeyD, DPadRight),
        391 if z < 6.68 => walk(KeyS, DPadDown),
        392 => {
            assert_eq!(game.interaction(), Some(Interaction::Hands(1)), "{feet}");
            input.press(KeyE, North);
            r.wait = 105;
        }
        393 => {
            assert!(game.jet(1, 0.) == 1. && game.lather(1, 0.) == 1.);
            shoot("bad-haende");
            r.wait = 220;
        }
        394 => assert!(!game.occupied() && feet.y < 0.05, "{feet}"),
        395 if z > 5.36 => walk(KeyW, DPadUp),
        396 if x < 5.45 => walk(KeyD, DPadRight),
        397 => {
            assert_eq!(game.interaction(), Some(Interaction::Shower), "{feet}");
            input.press(KeyE, North);
            r.wait = 80;
        }
        398 => {
            assert!(game.raining(0.) == 1. && game.enjoys(0.) == 1.);
            shoot("bad-dusche");
            r.wait = 12;
        }
        399 => {
            input.press(KeyE, North);
            r.wait = 50;
        }
        400 => assert!(game.raining(0.) == 0.),
        401 if x > 4.75 => walk(KeyA, DPadLeft),
        402 if z < 6.1 => walk(KeyS, DPadDown),
        403 if x > 1.5 => walk(KeyA, DPadLeft),
        404 if z > 5.82 => walk(KeyW, DPadUp),
        405 => {
            assert_eq!(game.interaction(), Some(Interaction::Sit(1)), "{feet}");
            input.press(KeyE, North);
            r.wait = 60;
        }
        406 => {
            assert!(game.seated() && game.settled(0.) == 1.);
            shoot("bad-toilette");
            r.wait = 12;
        }
        407 => {
            input.press(KeyE, North);
            r.wait = 60;
        }
        408 => {
            assert!(!game.occupied() && game.rush(1, 0.).is_some());
            shoot("bad-spuelung");
        }
        409 if z < 5.98 => walk(KeyS, DPadDown),
        410 => r.step = 369,
        370 if x > -1.95 => walk(KeyA, DPadLeft),
        371 => {
            assert!(game.home.open(Bath));
            r.step = 302;
        }
        303 if x > -9.38 => walk(KeyA, DPadLeft),
        304 => shoot("essen"),
        305 if z < 11.55 => walk(KeyS, DPadDown),
        306 | 311 | 323 | 329 => {
            assert_eq!(
                game.interaction(),
                Some(Interaction::Door(match r.step {
                    306 => Pantry,
                    311 => Entry,
                    _ => Glass,
                }))
            );
            input.press(KeyE, North);
            r.wait = 32;
        }
        307 if z < 14.1 => walk(KeyS, DPadDown),
        308 => shoot("kammer"),
        309 if z > 7.23 => walk(KeyW, DPadUp),
        310 if x > -14.2 => walk(KeyA, DPadLeft),
        310 if z < 11.55 => walk(KeyS, DPadDown),
        312 if z < 15.15 => walk(KeyS, DPadDown),
        313 => {
            shoot("eingang");
            // The guest toilet lies beside the front door.
            r.step = 379;
        }
        380 if z < 16.85 => walk(KeyS, DPadDown),
        381 if x < -13.25 => walk(KeyD, DPadRight),
        382 => {
            assert_eq!(game.interaction(), Some(Interaction::Door(Guest)));
            input.press(KeyE, North);
            r.wait = 45;
        }
        383 => shoot("wc-tuer"),
        384 if x < -10.4 => walk(KeyD, DPadRight),
        385 => {
            assert!(crate::home::closet(feet.xz()));
            assert_eq!(game.interaction(), Some(Interaction::Sit(0)), "{feet}");
            shoot("wc");
            r.step = 419;
        }
        420 => {
            input.press(KeyE, North);
            r.wait = 60;
        }
        421 => {
            assert!(game.seated());
            shoot("wc-sitzt");
            r.wait = 12;
        }
        422 => {
            input.press(KeyE, North);
            r.wait = 60;
        }
        423 => {
            assert!(!game.occupied() && game.rush(0, 0.).is_some());
            shoot("wc-spuelung");
        }
        424 if z < 17.12 => walk(KeyS, DPadDown),
        425 if x < -10.08 => walk(KeyD, DPadRight),
        426 => {
            assert_eq!(game.interaction(), Some(Interaction::Hands(0)), "{feet}");
            input.press(KeyE, North);
            r.wait = 105;
        }
        427 => {
            assert!(game.jet(0, 0.) == 1.);
            shoot("wc-haende");
            r.wait = 220;
        }
        428 => {
            assert!(!game.occupied() && feet.y < 0.05, "{feet}");
            r.step = 387;
        }
        388 if x > -14.2 => walk(KeyA, DPadLeft),
        389 => {
            assert!(game.home.open(Guest));
            r.step = 313;
        }
        314 if z > 9.2 => walk(KeyW, DPadUp),
        315 => {
            shoot("kueche");
            // Around the worktop to the sink
            r.step = 429;
        }
        430 if z > 7. => walk(KeyW, DPadUp),
        431 if x < -9.4 => walk(KeyD, DPadRight),
        432 if z < 9.92 => walk(KeyS, DPadDown),
        433 => {
            assert_eq!(game.interaction(), Some(Interaction::Hands(2)), "{feet}");
            shoot("kueche-spuele");
            r.wait = 12;
        }
        434 => {
            input.press(KeyE, North);
            r.wait = 105;
        }
        435 => {
            assert!(game.jet(2, 0.) == 1. && game.lather(2, 0.) == 1.);
            shoot("kueche-haende");
            r.wait = 220;
        }
        436 => {
            assert!(!game.occupied() && feet.y < 0.05, "{feet}");
            r.step = 315;
        }
        316 if z > 2.65 => walk(KeyW, DPadUp),
        317 if x < -9.55 => walk(KeyD, DPadRight),
        318 => {
            shoot("sofa");
            game.friends.pickup(Toy::Ina);
            game.goal = Goal::Carry;
        }
        319 => {
            input.press(KeyE, North);
            r.wait = 114;
        }
        320 if x > -14.55 => walk(KeyA, DPadLeft),
        321 if z > -3.48 => walk(KeyW, DPadUp),
        322 => {
            assert!(!game.home.open(Glass));
            shoot("glas");
        }
        324 if z > -5.8 => walk(KeyW, DPadUp),
        325 => {
            assert!(game.outside());
            shoot("terrasse");
        }
        326 if z < -3.53 => walk(KeyS, DPadDown),
        327 => assert!(game.in_home()),
        328 => shoot("wohnung"),
        330 => {
            assert!(!game.home.open(Glass));
            input.press(KeyE, North);
            r.wait = 35;
        }
        331 if z > -5.8 => walk(KeyW, DPadUp),
        332 if x < 0.24 => walk(KeyD, DPadRight),
        333 => {
            assert_eq!(game.interaction(), Some(Interaction::Return));
            input.press(KeyE, North);
            r.wait = 30;
        }
        334 => {
            assert!(!game.in_home() && !game.outside());
            assert_eq!(game.friends.held, Some(Toy::Ina));
            shoot("zurueck");
        }
        335 => {
            println!(
                "Wohnung: Rundweg, Elternbett, Schaumbad, Waschbecken, Dusche, Toiletten, beide Flure, Kammer und Glasschiebetür bestanden ({device})"
            );
            r.finished = true;
        }
        301 | 303 | 305 | 307 | 309 | 310 | 312 | 314 | 316 | 317 | 320 | 321 | 324 | 326 | 331
        | 332 | 340 | 343 | 345 | 347 | 348 | 349 | 351 | 353 | 354 | 360 | 363 | 370 | 380
        | 381 | 384 | 388 | 390 | 391 | 395 | 396 | 401 | 402 | 403 | 404 | 409 | 424 | 425
        | 430 | 431 | 432 => {}
        _ => unreachable!(),
    }
    if next {
        println!("Wohnung {} {:?}", r.step, feet);
        r.step += 1;
        r.wait = r.wait.max(15);
    } else if r.frame.is_multiple_of(240) {
        println!("unterwegs {} {:?}", r.step, feet);
    }
    assert!(r.frame < 8500, "Wohnung {} {:?}", r.step, feet);
}
