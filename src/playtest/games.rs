use super::*;

/// Plays hide and seek and tag in both roles, like a child who knows the way and
/// opens every door on it. LEONIE_SEED changes the hiding places.
pub(super) fn games_route(
    r: &mut Run,
    area: &str,
    game: &mut Journey,
    menu: &mut Menu,
    shoot: &mut impl FnMut(&str),
) -> (Vec2, Option<GamepadButton>) {
    use crate::games::{
        Phase, Sport,
        path::{Area, Ground},
        rooms::{Room, door_between, slips_through},
        spots,
    };
    use GamepadButton::*;
    let seed: usize = std::env::var("LEONIE_SEED").map_or(0, |s| s.parse().unwrap());
    // Tag comes first, because hide and seek can end in any room.
    let sports: &[Sport] = match area {
        "room" | "home" => &[Sport::Hide; 2],
        "house" => &[Sport::Hide; 12],
        _ => &[Sport::Tag, Sport::Tag, Sport::Hide, Sport::Hide],
    };
    let here = game.player.feet.xz();
    let [pad, mouse] = ["PAD", "MOUSE"].map(|n| std::env::var(format!("LEONIE_{n}_TEST")).is_ok());
    let (keys, tap) = (!pad && !mouse, r.frame);
    let round = r.step / 3;
    let sport = sports[round.min(sports.len() - 1)];
    let to = |goal: Vec2| -> (Vec2, Option<GamepadButton>) {
        let ground = match sport {
            Sport::Hide => Area::Everywhere,
            Sport::Tag => Area::Garden,
        };
        let ground = Ground::new(ground, game);
        let way = ground.way(here, goal).unwrap_or_default();
        // Doors on the next steps
        let (mut from, mut walked) = (here, 0.);
        for &p in &way {
            let knock = tap.is_multiple_of(20).then_some(North);
            let reach = |at: Vec2| walked + from.distance(at) < 1.;
            if let Some((door, at)) = door_between(from, p)
                && reach(at)
            {
                if game.home.amount(door) < 1. {
                    let shut = game.interaction() == Some(Interaction::Door(door));
                    return (Vec2::ZERO, knock.filter(|_| shut && !game.home.open(door)));
                }
                // The map is coarser than the frame, so she keeps away from it.
                let aside = -door.measure(at).x;
                if aside.abs() > door.width() * 0.5 - 0.4 {
                    let along = if door.sideways() { Vec2::Y } else { Vec2::X };
                    return (along * aside.signum() * 0.95, None);
                }
            }
            if slips_through(from, p) && here.distance(crate::movement::EXIT.xz()) < 1.2 {
                let on = matches!(
                    game.interaction(),
                    Some(Interaction::Leave | Interaction::Return)
                );
                if on {
                    return (Vec2::ZERO, knock);
                }
            }
            walked += from.distance(p);
            from = p;
        }
        let next = way.iter().find(|p| p.distance(here) > 0.2);
        let v = next.map_or(Vec2::ZERO, |p| (p - here).normalize() * 0.95);
        if keys {
            // Keys only know eight directions, so the flat angles come in short taps.
            let part = (tap % 8) as f32 / 8. + 0.01;
            // A corner of a wall stops her when she is only a few centimetres off.
            let off = next.map_or(Vec2::ZERO, |p| p - here);
            let tapped = |a: f32, off: f32| {
                let nudge = tap.is_multiple_of(8) && off.abs() > 0.04;
                if a.abs() > part || nudge {
                    off.signum()
                } else {
                    0.
                }
            };
            return (vec2(tapped(v.x, off.x), tapped(v.y, off.y)), None);
        }
        (v, None)
    };
    let mut stick = Vec2::ZERO;
    let mut press = None;
    if r.frame.is_multiple_of(900) {
        let phase = game
            .games
            .round
            .as_ref()
            .map(|r| (r.sport, r.leads, r.phase));
        println!(
            "Step {} at {} in the {:?}, {phase:?}, Ina at {}, {:?} {:?} {:?}",
            r.step,
            game.player.feet,
            Room::of(here),
            game.heart.companion,
            game.goal,
            game.riding(),
            game.led()
        );
    }
    let again = r.step.is_multiple_of(3) && r.step > 0;
    let nth_of_sport = sports[..round.min(sports.len())]
        .iter()
        .filter(|s| **s == sport)
        .count();
    let leads = nth_of_sport.is_multiple_of(2);
    match r.step % 3 {
        _ if r.step == 0 && r.rung.is_none() => {
            menu.open(Page::Playing);
            *game = Journey::checkpoint(true);
            game.tick += seed as u64 * 377;
            game.lumies.saved = 1;
            game.player.feet = match area {
                "room" | "house" => vec3(0.6, 0.01, 1.4),
                "home" => vec3(-9.6, 0.01, 1.7),
                _ => crate::garden::at(-1.6, 0.01, 3.4),
            };
            game.player.previous = game.player.feet;
            game.heart.companion = game.player.feet + vec3(0.8, 0.57, 0.);
            r.rung = Some(game.player.feet);
            r.shot = true;
            r.wait = 60;
        }
        // The pictures appear, and the last game is still chosen.
        0 if game.goal == Goal::Hug || game.picks().is_none() => {}
        0 if game.games.choice != Some(sport) => {
            let change = round > 0 && sports[round - 1] != sport;
            assert!(!again || change, "{:?}", game.games.choice);
            press = Some(RightTrigger);
            r.wait = 12;
        }
        0 if r.shot => {
            assert_eq!(game.interaction(), Some(Interaction::Invite(sport)));
            shoot(&format!("{area}-wahl{round}"));
            r.shot = false;
            r.wait = 20;
        }
        0 => {
            press = Some(North);
            r.wait = 6;
            r.step += 1;
            r.browsed = r.frame;
            r.peaks.clear();
        }
        1 if game.goal == Goal::Hug => {
            println!(
                "Round {round} took {:.1} s, Ina {:.2} m away in the {:?}",
                (r.frame - r.browsed) as f32 / 60.,
                here.distance(game.heart.companion.xz()),
                Room::of(here),
            );
            r.wait = 60;
            r.step += 1;
        }
        1 => {
            let now = game.games.round.as_ref().expect("a round goes on");
            assert_eq!((now.sport, now.leads), (sport, leads));
            assert!(r.frame < r.browsed + 7000, "{:?}", now.phase);
            let since = game.tick - now.since;
            let ina = game.heart.companion.xz();
            // One picture in every phase
            let nth = now.phase as usize + 1;
            let moment = match now.phase {
                Phase::Tell => 200,
                Phase::Count => 430,
                Phase::Hunt => 260,
                Phase::End => 70,
            };
            if since > moment && r.peaks.len() < nth {
                while r.peaks.len() < nth {
                    r.peaks.push(0.);
                }
                shoot(&format!("{area}-{round}-{nth}"));
            }
            match (now.sport, now.leads) {
                // Every other time she waits for the riddle before she looks.
                (Sport::Hide, true)
                    if area == "house" && round.is_multiple_of(4) && now.phase == Phase::Hunt =>
                {
                    if since > 1700 {
                        (stick, press) = to(ina);
                    }
                    if (1690..1692).contains(&since) {
                        println!("Riddle: {:?}", game.riddle());
                        shoot(&format!("{area}-{round}-riddle"));
                    }
                }
                (Sport::Hide, true) if now.phase == Phase::Hunt => (stick, press) = to(ina),
                (Sport::Hide, false) if now.phase != Phase::End => {
                    let goal = spots::ALL[(seed * 7 + round * 3 + 1) % spots::ALL.len()].at;
                    if crate::bath::over(goal.xz(), 0.) && (game.at_tub() || game.bathing()) {
                        // Into the foam
                        let climbs = game.interaction() == Some(Interaction::Tub);
                        press =
                            (climbs && !game.bathing() && tap.is_multiple_of(20)).then_some(North);
                    } else if goal.xz().distance(here) > 0.3 {
                        (stick, press) = to(goal.xz());
                    }
                }
                (Sport::Tag, true) if now.phase == Phase::Hunt => (stick, press) = to(ina),
                (Sport::Tag, false) if now.phase != Phase::End && seed.is_multiple_of(2) => {
                    // Always to the corner that is farthest from her
                    let goal = [(-4., 3.4), (0., -1.), (3., 4.), (10., 3.2)]
                        .map(|(x, z)| crate::garden::at(x, 0., z).xz())
                        .into_iter()
                        .max_by(|a, b| {
                            let far = |p: &Vec2| p.distance(ina) - 0.5 * p.distance(here);
                            far(a).total_cmp(&far(b))
                        });
                    (stick, press) = to(goal.unwrap());
                }
                _ => {}
            }
        }
        _ if game.goal == Goal::Hug => {
            if !r.peaks.is_empty() {
                r.peaks.clear();
                shoot(&format!("{area}-{round}-hug"));
            }
        }
        _ => {
            r.shot = true;
            r.step += 1;
            if r.step == sports.len() * 3 {
                r.finished = true;
                println!("Rounds passed in the {area}");
            }
        }
    }
    if matches!(game.riding(), Some(Interaction::Up | Interaction::Down)) {
        // Passing by at a slant she got onto the ladder, and only this leads off it.
        (stick, press) = (Vec2::Y, None);
    }
    (stick, press)
}
