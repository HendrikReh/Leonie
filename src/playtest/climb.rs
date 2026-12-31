use super::*;

/// Climbs the Heart Tree like a child: falls a few times, gets help, floats
/// back to the resting place, reaches the nest and goes home.
pub(super) fn climb_route(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    mouse: bool,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    use crate::{
        climb::{REST, TOP, perch},
        glade,
    };
    use GamepadButton::*;
    let here = game.player.feet;
    let (keys, tap) = (!r.pad && !mouse, r.frame);
    // A direction of the island as the stick on the screen
    let steer = |way: Vec3, slow: bool| {
        let v = Quat::from_rotation_y(-game.look.bearing()) * way.with_y(0.);
        let v = v.xz() * if slow { 2.5 } else { 1. };
        let v = v.clamp_length_max(0.95);
        if !keys {
            return v;
        }
        let part = (tap % 8) as f32 / 8. + 0.03;
        Vec2::from_array(
            v.to_array()
                .map(|a| if a.abs() > part { a.signum() } else { 0. }),
        )
    };
    let on = game.climb.on;
    let mut stick = Vec2::ZERO;
    let mut press = None;
    let mut next = false;
    if r.frame.is_multiple_of(600) {
        println!("Step {} at {here:?} on {on:?}", r.step);
    }
    // Falls so often from the blossom in the middle of the first half
    const FALLS: usize = 5;
    const SLIP: usize = 2;
    match r.step {
        0 => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(true);
            game.passage.route = crate::location::Route::Island;
            game.lumies.saved = 1;
            // Close enough to wake the tree
            game.player.feet = crate::portal::CENTER + vec3(0., 0.01, 0.05);
            game.player.previous = game.player.feet;
            game.heart.companion = game.player.feet + vec3(0.88, 0.58, 0.);
            r.wait = 40;
            next = true;
        }
        1 => {
            assert!(game.perches().is_empty());
            press = Some(West);
            r.wait = 170;
            next = true;
        }
        // The scene at the trunk with a break in the middle
        2 if !game.passage.luna => match game.meeting() {
            Some(t) if menu.page == Page::Pause => {
                assert_eq!(r.pause_at, Some(t), "The scene went on during the break");
                shoot("szene-pause");
                if mouse {
                    menu.open(Page::Playing);
                } else {
                    press = Some(Start);
                }
                r.wait = 5;
                r.shot = true;
                println!("Break at {t} ticks");
            }
            Some(t) if t >= 1230 && r.pause_at.is_none() => {
                press = Some(Start);
                r.pause_at = Some(t);
                r.wait = 40;
            }
            Some(t) => {
                stick = Vec2::X; // The stick rests during a scene.
                if t / 160 >= r.film_frame {
                    shoot(&format!("szene{:02}", t / 160));
                    r.film_frame = t / 160 + 1;
                }
            }
            None => {}
        },
        2 | 3 => {
            assert!(std::mem::take(&mut r.shot) || r.step == 3, "No break");
            shoot(if r.step == 2 { "blueten" } else { "weg" });
            r.film_frame = 0;
            r.wait = 120;
            next = true;
        }
        // Up, and the browsed counter says how often she has fallen.
        4 if let Some(t) = game.moving() => {
            assert_eq!((on, r.browsed), (Some(REST), FALLS));
            stick = Vec2::X;
            r.holding = None;
            if t / 100 >= r.film_frame {
                shoot(&format!("haus{}", t / 100));
                r.film_frame = t / 100 + 1;
            }
        }
        4 => {
            let goal = match game.climb.next() {
                Some(i) if r.browsed < FALLS && i > SLIP => None,
                Some(i) if i == REST + 2 && r.browsed == FALLS => None,
                next => next,
            };
            match goal {
                _ if game.climb.lifted() => {
                    if r.story_shot == 0 {
                        shoot("wind");
                    }
                    r.story_shot += 1;
                    r.holding = None;
                }
                None if on == Some(TOP) => {
                    r.holding = None;
                    r.wait = 90;
                    next = true;
                }
                None => {
                    // Steps off to the outside.
                    let i = if r.browsed < FALLS { SLIP } else { REST + 1 };
                    let out = (perch(i).at - crate::portal::TREE).with_y(0.);
                    stick = steer(out.normalize(), false);
                    r.shot = true;
                }
                Some(i) => {
                    if std::mem::take(&mut r.shot) {
                        r.browsed += 1;
                        println!("Fall {} ends at {here:?}, next {i}", r.browsed);
                        assert_eq!(game.climb.shown().is_some(), (3..=5).contains(&r.browsed));
                        if r.browsed == 4 || r.browsed == 5 {
                            r.wait = 130;
                            r.rung = Some(here);
                        }
                    } else if r.rung.take().is_some() {
                        shoot(if r.browsed == 4 { "ina" } else { "hilfe" });
                    }
                    // Two gaps need the second jump and the hat.
                    let trick = matches!(i, 4 | 8);
                    let way = perch(i).at - here;
                    stick = steer(way, true);
                    if game.player.grounded {
                        r.holding = None;
                        r.peaks.push(0.);
                        let far = way.xz().length();
                        if r.peaks.len() > 6 && (on.is_some() || far < 2.) {
                            if let Some(i) = on {
                                println!("Jump from {i} at frame {}", r.frame);
                                shoot(&format!("stufe{i}"));
                            }
                            press = Some(South);
                            r.peaks.clear();
                            r.peak = 1.;
                        }
                    } else if trick && r.peak == 1. && game.player.vertical_speed() < 0.3 {
                        press = Some(South);
                        r.holding = Some(KeyCode::Space);
                        r.peak = 0.;
                    }
                }
            }
        }
        5 => {
            println!("Nest reached at frame {}", r.frame);
            assert_eq!(game.climb.best, TOP + 1);
            assert!(r.story_shot > 0, "The wind never came");
            shoot("nest");
            assert_eq!(game.interaction(), Some(Interaction::Hug));
            assert!(game.passage.home && r.film_frame > 5, "No house");
            // The magic wakes the bud for a moment and nothing more.
            press = Some(West);
            r.film_frame = 0;
            r.wait = 70;
            next = true;
        }
        6 if game.sleepy().is_none() => {
            if game.glimmer(0.) > 0.8 && r.film_frame == 0 {
                shoot("glimmen");
                r.film_frame = 1;
            }
        }
        6 => {
            assert!(r.film_frame > 0 && !game.passage.gate);
            assert_eq!(game.interaction(), Some(Interaction::Hug));
            r.wait = 40;
            if r.film_frame == 1 {
                shoot("knospe");
                r.film_frame = 2;
            } else if game.glimmer(0.) == 0. {
                press = Some(North);
                r.film_frame = 0;
                r.wait = 60;
                next = true;
            }
        }
        7 if let Some(t) = game.opening() => {
            stick = Vec2::X;
            if t / 160 >= r.film_frame {
                shoot(&format!("tor{}", t / 160));
                r.film_frame = t / 160 + 1;
            }
        }
        7 if !game.passage.gate => assert_eq!(game.goal, Goal::Hug),
        7 if game.goal == Goal::Hug || game.interaction() != Some(Interaction::Hug) => {}
        // Through the blossom, twice. The clearing has its own steps.
        7 if r.film_frame < 500 => {
            r.wait = 30;
            r.film_frame = 0;
            r.step = 20;
        }
        // Over the edge in front and softly down to the grass
        7 if on == Some(TOP) => stick = steer(Vec3::Z, false),
        7 => {
            r.film_frame = 0;
            next = true;
        }
        8 if !game.player.grounded => {
            assert!(!game.climb.lifted());
            if (2.0..2.03).contains(&here.y) {
                shoot("hinab");
            }
            stick = steer(crate::portal::LAND - here, true);
        }
        8 => {
            assert!(here.y < 0.03 || on.is_some(), "{here:?}");
            next = true;
        }
        // With the warm wind up once more, and down again
        9 if game.rising() => {
            r.holding = None;
            stick = Vec2::X;
            if here.y > 4. && r.film_frame < 99 {
                shoot("aufwind");
                r.film_frame = 99;
            }
        }
        9 if r.film_frame == 99 && on == Some(TOP) => {
            shoot("oben");
            r.film_frame = 100;
            r.wait = 90;
        }
        9 if r.film_frame == 100 && on == Some(TOP) => stick = steer(Vec3::Z, false),
        9 if r.film_frame == 100 && !game.player.grounded => {
            stick = steer(crate::portal::LAND - here, true);
        }
        9 if r.film_frame == 100 => next = true,
        9 if here.xz().distance(crate::gate::WIND.xz()) > 0.35 => {
            stick = steer(crate::gate::WIND - here, true);
        }
        9 => {
            assert_eq!(game.interaction(), Some(Interaction::Wind));
            shoot("windkreis");
            press = Some(North);
            r.wait = 20;
        }
        10 if !game.player.grounded || here.xz().distance(crate::portal::BACK.xz()) > 0.35 => {
            stick = steer(crate::portal::BACK - here, true);
        }
        // Coming down from the nest can outrun the garden preload.
        // Stay at the apple until R5 releases the real interaction.
        10 if game.access.garden_blocked => {
            assert!(
                !game.access.failed,
                "Garden unavailable at the return apple"
            );
        }
        10 => {
            assert_eq!(game.interaction(), Some(Interaction::BackGarden));
            press = Some(North);
            r.wait = 60;
            next = true;
        }
        20 | 28 if game.passing().is_none() => {
            if game.gate_title().is_some() && r.film_frame == 0 {
                shoot("hinein");
                r.film_frame = 1;
            }
            stick = steer(crate::gate::GATE - here, true);
        }
        25 if game.passing().is_none() => {
            // First in front of the blossom, then into it
            let near = here.distance(glade::DOOR) < 2.3;
            if near && r.film_frame == 0 {
                shoot("heimweg");
                r.film_frame = 1;
                r.wait = 20;
            }
            let ahead = Quat::from_rotation_y(glade::DOOR_YAW) * Vec3::Z;
            let front = if near { 0. } else { 1.9 };
            stick = steer(glade::DOOR + ahead * front - here, true);
        }
        20 | 25 | 28 => {
            // The stick is still held on the other side, and she stays there.
            r.film_frame = 0;
            r.story_shot = 0;
            next = true;
        }
        21 | 26 | 29 => {
            stick = Vec2::NEG_Y;
            if let Some(t) = game.passing() {
                if t / 30 >= r.film_frame && r.step != 29 {
                    let name = ["hin", "her"][usize::from(r.step == 26)];
                    shoot(&format!("{name}{}", t / 30));
                    r.film_frame = t / 30 + 1;
                }
            } else {
                assert_eq!(game.passage.glade(), r.step != 26);
                r.story_shot += 1;
                if r.story_shot > 90 {
                    r.story_shot = 0;
                    r.film_frame = 0;
                    r.wait = 20;
                    stick = Vec2::ZERO;
                    next = true;
                }
            }
        }
        22 if game.passage.bear && game.listening().is_none() => {
            shoot("ruhe");
            r.film_frame = 0;
            r.wait = 60;
            next = true;
        }
        22 => match game.listening() {
            Some(t) => {
                stick = Vec2::X;
                if t / 120 >= r.film_frame {
                    shoot(&format!("baer{}", t / 120));
                    r.film_frame = t / 120 + 1;
                }
            }
            None => {
                if r.film_frame == 0 {
                    shoot("lichtung");
                    r.film_frame = 1;
                }
                stick = steer(glade::HILL - here, true);
            }
        },
        // From flower to flower around the hill, and all of them wake up.
        23 if r.story_shot < glade::FLOWERS => {
            let at = glade::flower(r.story_shot).at - glade::CENTER;
            let goal = glade::CENTER + at * 0.72;
            if here.xz().distance(goal.xz()) > 0.4 {
                stick = steer(goal - here, true);
            } else {
                press = Some(West);
                r.story_shot += 1;
                r.wait = if r.story_shot == 4 { 90 } else { 40 };
                r.shot = r.story_shot == 4;
            }
        }
        23 => {
            if game.chorus(0.).is_some_and(|t| t > 260.) {
                assert_eq!(game.bloomed(), glade::FLOWERS);
                shoot("blumen");
                r.story_shot = 0;
                next = true;
            }
        }
        // Onto the soft back: he sighs, and she slides down again.
        24 if r.story_shot < 3 => {
            stick = steer(glade::HILL - here, true);
            if game.player.grounded {
                r.holding = None;
                r.peaks.push(0.);
                if r.peaks.len() > 30 {
                    r.peaks.clear();
                    press = Some(South);
                    r.story_shot += 1;
                }
            } else if (1.2..1.3).contains(&here.y) && r.film_frame == 0 {
                shoot("moos");
                r.film_frame = 1;
            }
        }
        24 if !game.player.grounded => {}
        24 if r.story_shot == 3 => {
            assert!(here.y < 0.02, "{here:?}");
            assert_eq!(game.interaction(), Some(Interaction::Hug));
            press = Some(North);
            r.story_shot = 4;
            r.wait = 60;
        }
        24 if r.story_shot == 4 => {
            assert_eq!(game.goal, Goal::Hug);
            shoot("lichtung-kuscheln");
            r.story_shot = 5;
        }
        24 if game.goal == Goal::Hug => {}
        24 => {
            r.film_frame = 0;
            next = true;
        }
        27 => {
            assert_eq!(on, Some(TOP));
            assert!(game.passage.bear && game.player.grounded);
            shoot("zurueck");
            r.film_frame = 1;
            r.wait = 40;
            next = true;
        }
        // The second visit: no scene, and the flowers sleep again.
        30 => {
            assert!(game.leaf(0, 0.).is_none() && game.bloomed() == 0);
            shoot("wieder");
            r.step = 31;
        }
        31 if game.passing().is_none() && game.passage.glade() => {
            assert!(game.listening().is_none());
            stick = steer(glade::DOOR - here, true);
        }
        31 if game.passing().is_some() => {}
        31 => {
            println!("Clearing passed at frame {}", r.frame);
            r.film_frame = 500;
            r.wait = 40;
            r.step = 7;
        }
        11 => {
            assert!(game.passage.home && game.passage.gate);
            assert!(!game.at_tree() && game.climb.best == 0);
            shoot("garten");
            println!("Climb passed");
            r.finished = true;
        }
        _ => panic!("Step {} at {here:?}", r.step),
    }
    if next {
        r.step += 1;
    }
    (stick, press)
}
