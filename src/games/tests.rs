use super::path::Map;
use super::*;
use crate::{garden::at, play::Toy, playground::DECK};
use Area::Everywhere;

fn start(room: Room) -> Journey {
    let mut g = Journey::checkpoint(true);
    g.tick = 1000;
    g.player.feet = match room {
        Room::Bedroom => vec3(0.6, 0.01, 1.4),
        Room::Hall => vec3(-3.6, 0.01, 6.),
        Room::Lounge => vec3(-9.6, 0.01, 1.7),
        Room::Kitchen => vec3(-9.7, 0.01, 6.2),
        Room::Pantry => vec3(-9.6, 0.01, 14.),
        Room::Entry => vec3(-14.2, 0.01, 14.4),
        Room::Parents => vec3(-1.9, 0.01, 10.2),
        Room::Bath => vec3(3., 0.01, 6.4),
        Room::Guest => vec3(-10., 0.01, 18.4),
        Room::Garden => at(-1.6, 0.01, 3.4),
        Room::Playground => at(12., 0.01, 1.),
    };
    g.player.grounded = true;
    g.games.told = true;
    beside(&mut g);
    assert_eq!(Room::of(g.player.feet.xz()), room);
    assert!(Everywhere.holds(&g) && Area::Garden.holds(&g) == room.outside());
    g
}
fn beside(g: &mut Journey) {
    g.player.previous = g.player.feet;
    let floor = g.player.feet.y - 0.01;
    g.heart.companion = vec3(g.player.feet.x + 0.7, floor + SCARF, g.player.feet.z);
}

/// One tick. Leonie walks like a child who may be led.
fn step(g: &mut Journey, want: Vec2) {
    g.tick += 1;
    let way = g.led().map_or(want, |w| w * 5.);
    g.player.previous = g.player.feet;
    if g.bathing() {
        g.bathe(want, false);
    } else if g.at_tub() && bath::over(g.player.feet.xz(), 0.) {
        g.hop_in();
    } else {
        g.player.speed = way.length();
        g.player.feet += vec3(way.x, 0., way.y) * DT;
    }
    g.home.step(g.player.feet.xz());
    let was = g.heart.companion.xz();
    g.play_round();
    // Nobody runs through a closed door.
    let ina = g.heart.companion.xz();
    if was.distance(ina) < 0.1
        && let Some((door, _)) = door_between(was, ina)
    {
        assert!(g.home.amount(door) >= 0.9, "{door:?} is shut");
    }
}

/// Walks towards a place around everything that is in the way.
fn go(g: &Journey, area: Area, goal: Vec2, way: &mut Vec<Vec2>) -> Vec2 {
    let here = g.player.feet.xz();
    if way.is_empty() || g.tick.is_multiple_of(60) {
        *way = Ground::new(area, g).way(here, goal).unwrap();
    }
    while way.len() > 1 && way[0].distance(here) < 0.15 {
        way.remove(0);
    }
    ((way[0] - here) * 20.).clamp_length_max(4.8)
}

/// Until the hug; returns every sentence on the way
fn play(g: &mut Journey, most: u64, mut steer: impl FnMut(&Journey) -> Vec2) -> Vec<Line> {
    let mut said = vec![];
    for _ in 0..most {
        let want = steer(g);
        let was = g.heart.companion;
        let phase = g.games.round.as_ref().map(|r| r.phase);
        step(g, want);
        if g.goal == Goal::Hug {
            assert!(!g.in_round() && g.games.again == Some(0));
            let gap = g.player.feet.xz().distance(g.heart.companion.xz());
            assert!(gap < 1.35, "{gap} apart");
            return said;
        }
        let round = g.games.round.as_ref().expect("the round goes on");
        let hop = was.xz().distance(g.heart.companion.xz());
        assert!(hop < 0.08 || phase != Some(round.phase), "Ina jumps {hop}");
        if let Some(line) = g.game_line()
            && said.last() != Some(&line)
        {
            said.push(line);
        }
    }
    panic!(
        "no hug after {most} ticks, {:?}",
        g.games.round.as_ref().unwrap().phase
    );
}

#[test]
fn every_hiding_place_is_free_and_reached_from_everywhere() {
    let g = start(Room::Bedroom);
    let ground = Ground::new(Everywhere, &g);
    for room in Room::ALL {
        let from = start(room).player.feet.xz();
        assert!(ground.flat(from), "{room:?}");
        let mine = spots::ALL.iter().filter(|s| s.room() == room);
        // The guest toilet is too small for a second one.
        let least = if room == Room::Guest { 1 } else { 2 };
        assert!(mine.count() >= least, "{room:?}");
    }
    for (i, a) in spots::ALL.iter().enumerate() {
        assert!(ground.free(a.at.xz()), "{i} in {:?} is blocked", a.room());
        assert!(a.flag.xz().distance(a.at.xz()) < 1.8);
        for (j, b) in spots::ALL.iter().enumerate().skip(i + 1) {
            assert!(a.at.distance(b.at) > 1.5, "{i} {j}");
            let way = ground.way(a.at.xz(), b.at.xz()).unwrap();
            let mut from = a.at.xz();
            for p in way {
                assert!(ground.clear(from, p), "{i} to {j}");
                from = p;
            }
        }
    }
}

#[test]
fn maps_agree_with_the_ground_leonie_walks_on() {
    for area in [Everywhere, Area::Garden] {
        let g = start(Room::Garden);
        let ground = Ground::new(area, &g);
        assert!(ground.flat(g.player.feet.xz()));
        assert!(!ground.free(vec2(90., 90.)));
        assert!(std::ptr::eq(Map::of(area), Map::of(area)));
        assert!(!ground.free(garden::TREE.xz()) && !ground.free(garden::SHED.xz()));
        // Around the pond, not through it
        let way = ground
            .way(at(1.6, 0., 1.4).xz(), at(6.2, 0., 1.4).xz())
            .unwrap();
        assert!(!way.is_empty());
    }
    // Tag stays outside, hide and seek leads through every door.
    let g = start(Room::Bedroom);
    let [all, garden] = [Everywhere, Area::Garden].map(|area| Ground::new(area, &g));
    for door in Door::ALL {
        assert!(all.free(door.center()) && !garden.free(door.center()));
    }
    let doors = |from: Room, to: Room| {
        let [a, b] = [from, to].map(|r| start(r).player.feet.xz());
        super::doors(a, &all.way(a, b).unwrap())
    };
    use Door::*;
    assert_eq!(doors(Room::Bedroom, Room::Pantry), [Bedroom, Pantry]);
    assert_eq!(doors(Room::Entry, Room::Pantry), [Entry, Pantry]);
    assert_eq!(doors(Room::Bedroom, Room::Bath), [Bedroom, Bath]);
    assert_eq!(doors(Room::Kitchen, Room::Guest), [Entry, Guest]);
    assert_eq!(doors(Room::Kitchen, Room::Garden), [Glass]);
    // The heart door is the short way out of the bedroom.
    assert_eq!(doors(Room::Bedroom, Room::Garden), []);
}

#[test]
fn building_bricks_close_the_way() {
    use crate::bricks::Kind::Cube;
    let mut g = start(Room::Bedroom);
    let before = Ground::new(Everywhere, &g).free(vec2(0., 0.));
    g.bricks.town(&[(Cube, 0, 0, 0), (Cube, 0, 0, 0)]);
    let ground = Ground::new(Everywhere, &g);
    let shut = (-8..8).any(|x| (-8..8).any(|y| !ground.free(vec2(x as f32, y as f32) * 0.25)));
    assert!(before && shut);
}

#[test]
fn pictures_offer_only_what_is_possible() {
    let mut g = start(Room::Garden);
    for _ in 0..50 {
        step(&mut g, Vec2::ZERO);
    }
    let (all, chosen) = g.picks().unwrap();
    assert_eq!((all.len(), chosen), (3, 0));
    assert_eq!(g.interaction(), Some(Interaction::Hug));
    assert!(g.browse_games(1));
    assert_eq!(g.interaction(), Some(Interaction::Invite(Sport::Hide)));
    assert!(g.browse_games(1));
    assert_eq!(g.interaction(), Some(Interaction::Invite(Sport::Tag)));
    assert!(g.browse_games(1) && g.games.choice.is_none());
    assert!(g.browse_games(-1));
    assert_eq!(g.games.choice, Some(Sport::Tag));
    // Whoever walks away starts again with the hug.
    for _ in 0..160 {
        step(&mut g, Vec2::X * 0.2);
    }
    assert_eq!(g.games.choice, None);

    for room in Room::ALL {
        let tag = start(room).pastimes().contains(&Some(Sport::Tag));
        assert!(start(room).pastimes().contains(&Some(Sport::Hide)));
        assert_eq!(tag, room.outside());
    }
    // Before she is awake and with a friend in her arms there is only the hug.
    let mut asleep = Journey::default();
    assert!(!asleep.browse_games(1) && asleep.picks().is_none());
    let mut full = start(Room::Bedroom);
    full.friends.pickup(Toy::Bunny);
    assert!(!full.browse_games(1) && full.picks().is_none());
}

#[test]
fn every_room_has_its_turn_and_never_twice_in_a_row() {
    let mut g = start(Room::Lounge);
    let mut rooms = vec![];
    for n in 0..5 * Room::ALL.len() as u64 {
        g.tick += 211 * n;
        g.games.played[0] = 0;
        g.begin_round(Sport::Hide);
        rooms.push(spots::ALL[g.games.round.as_ref().unwrap().place].room());
    }
    assert!(rooms.windows(2).all(|r| r[0] != r[1]), "{rooms:?}");
    for turn in rooms.as_chunks::<{ Room::ALL.len() }>().0 {
        assert!(Room::ALL.iter().all(|r| turn.contains(r)), "{turn:?}");
    }
}

#[test]
fn leonie_finds_ina_in_every_room_and_they_hug() {
    for from in Room::ALL {
        for place in 0..spots::ALL.len() {
            let mut g = start(from);
            g.begin_round(Sport::Hide);
            g.games.round.as_mut().unwrap().place = place;
            let goal = spots::ALL[place].at;
            let mut way = vec![];
            let mut counted = vec![];
            let mut long = 0;
            let mut found = Vec2::ZERO;
            let said = play(&mut g, 5200, |g| {
                if let Some((n, _)) = g.number()
                    && !counted.contains(&n)
                {
                    counted.push(n);
                }
                long += 1;
                if g.games.round.as_ref().unwrap().phase != Phase::End {
                    found = g.player.feet.xz();
                }
                go(g, Everywhere, goal.xz(), &mut way)
            });
            assert_eq!(counted, [0, 1, 2, 3, 4]);
            assert_eq!(
                said[..7],
                [
                    Line::HideInvite,
                    Line::One,
                    Line::Two,
                    Line::Three,
                    Line::Four,
                    Line::Five,
                    Line::Coming
                ]
            );
            let round = format!("{from:?} {place} after {long}: {said:?}");
            assert!(said.contains(&Line::FoundIna), "{round}");
            assert!(said.contains(&Line::InaFound), "{round}");
            // They hug close to where Leonie found her, never behind a wall.
            let ground = Ground::new(Everywhere, &g);
            let walk = ground.distances(found)(g.player.feet.xz());
            assert!(walk < 5.5, "{walk} m, {round}");
            assert_eq!(Room::of(found), Room::of(g.player.feet.xz()), "{round}");
        }
    }
}

#[test]
fn ina_tells_once_after_every_start_where_she_hides() {
    let mut g = start(Room::Lounge);
    g.games.told = false;
    let words = |g: &mut Journey| {
        let mut said = vec![];
        for _ in 0..Line::HideToday.lasts() + FIRST + 20 {
            step(g, Vec2::X);
            // Nobody asks where she is while she stands there.
            assert!(g.round_speaks_for_itself());
            assert_eq!(g.led(), Some(Vec2::ZERO));
            said.extend(g.game_line().filter(|l| said.last() != Some(l)));
        }
        said
    };
    g.begin_round(Sport::Hide);
    let first = words(&mut g);
    assert_eq!(first, [Line::HideToday, Line::HideInvite, Line::One]);
    g.quit_round();
    // Leonie hides, and then it is Ina's turn once more.
    g.begin_round(Sport::Hide);
    assert_eq!(g.games.round.as_ref().unwrap().phase, Phase::Count);
    g.quit_round();
    g.begin_round(Sport::Hide);
    assert!(!words(&mut g).contains(&Line::HideToday));

    // Whoever runs off in between hears it the next time.
    let mut g = start(Room::Lounge);
    g.games.told = false;
    g.begin_round(Sport::Hide);
    step(&mut g, Vec2::ZERO);
    g.quit_round();
    g.games.played[0] = 0;
    g.begin_round(Sport::Hide);
    assert_eq!(g.games.round.as_ref().unwrap().phase, Phase::Tell);
}

#[test]
fn a_riddle_names_the_room_to_whoever_looks_elsewhere() {
    for room in Room::ALL {
        let from = if room == Room::Lounge {
            Room::Hall
        } else {
            Room::Lounge
        };
        let mut g = start(from);
        g.begin_round(Sport::Hide);
        let place = spots::ALL.iter().position(|s| s.room() == room).unwrap();
        g.games.round.as_mut().unwrap().place = place;
        let mut said = vec![];
        for _ in 0..FIRST + 5 * BEAT + GIGGLE + 1500 {
            step(&mut g, Vec2::ZERO);
            said.extend(g.game_line().filter(|l| said.last() != Some(l)));
        }
        // Only once, and from afar just as clear
        let riddles = said
            .iter()
            .filter(|l| Room::ALL.iter().any(|r| r.riddle() == **l));
        assert_eq!(riddles.collect::<Vec<_>>(), [&room.riddle()], "{said:?}");
        assert!(!said.contains(&Line::Giggle), "{said:?}");
        assert_eq!(g.riddle(), Some(room.riddle()));
        assert_eq!(g.carries(room.riddle()), 1.);
    }
}

#[test]
fn in_the_right_room_ina_only_giggles_until_leonie_leaves_it() {
    let mut g = start(Room::Garden);
    g.begin_round(Sport::Hide);
    let place = spots::ALL.iter().rposition(|s| s.room() == Room::Garden);
    g.games.round.as_mut().unwrap().place = place.unwrap();
    let mut said = vec![];
    let mut listen = |g: &mut Journey, ticks: u64| {
        for _ in 0..ticks {
            step(g, Vec2::ZERO);
            said.extend(g.game_line().filter(|l| said.last() != Some(l)));
        }
        said.last().copied()
    };
    let end = listen(&mut g, FIRST + 5 * BEAT + GIGGLE + 100);
    assert_eq!((end, g.riddle()), (Some(Line::Giggle), None));
    g.player.feet = start(Room::Playground).player.feet;
    assert_eq!(listen(&mut g, 700), Some(Line::RiddleGarden));
}

#[test]
fn doors_on_inas_way_stay_open() {
    let mut g = start(Room::Bedroom);
    g.begin_round(Sport::Hide);
    let place = spots::ALL.iter().position(|s| s.room() == Room::Pantry);
    g.games.round.as_mut().unwrap().place = place.unwrap();
    g.home = crate::home::Home::default();
    g.home.toggle(Door::Bedroom);
    for _ in 0..FIRST + 5 * BEAT + 100 {
        step(&mut g, Vec2::ZERO);
    }
    assert_eq!(
        Door::ALL.map(|d| g.home.open(d)),
        [true, false, true, false, false, false, false]
    );
}

#[test]
fn ina_sees_both_doors_that_face_each_other() {
    let (inside, bedroom) = (vec2(-1.9, 9.), vec2(-1.9, 2.));
    let doors = |a, b| doors_between(a, b).iter().map(|d| d.0).collect::<Vec<_>>();
    assert_eq!(doors(inside, bedroom), [Door::Parents, Door::Bedroom]);
    assert_eq!(doors(bedroom, inside), [Door::Bedroom, Door::Parents]);
    // The bathroom lies beside them, so its door is passed the other way.
    let (hall, bath) = (vec2(-1., 6.), vec2(2., 6.2));
    assert_eq!(doors(hall, bath), [Door::Bath]);
    assert_eq!(doors(hall, vec2(-1., 4.6)), []);
    let (entry, closet) = (vec2(-13.6, 16.9), vec2(-11.4, 17.2));
    assert_eq!(doors(closet, entry), [Door::Guest]);
}

#[test]
fn help_arrives_step_by_step() {
    // Leonie waits in the right room, or in another one.
    let wait = |room: Room, place: Room| {
        let mut g = start(room);
        g.begin_round(Sport::Hide);
        let place = spots::ALL.iter().rposition(|s| s.room() == place).unwrap();
        g.games.round.as_mut().unwrap().place = place;
        let same = spots::ALL[place].room() == room;
        let mut seen = [false; 3];
        for _ in 0..FIRST + 5 * BEAT + TRAIL + 200 {
            step(&mut g, Vec2::ZERO);
            let round = g.games.round.as_ref().unwrap();
            let t = g.tick - round.since;
            if round.phase == Phase::Hunt {
                seen[0] |= matches!(g.games.noise, Some((_, Noise::Giggle)));
                seen[1] |= g.scarf(0.).is_some();
                seen[2] |= !round.trail.is_empty();
                assert_eq!(seen[0], t > GIGGLE - 1);
                assert_eq!(seen[1], t > WAVE && g.drawn(spots::ALL[place].at.xz()));
                assert_eq!(seen[2], t >= if same { TRAIL } else { TO_THE_DOOR });
            }
        }
        assert_eq!(g.games.round.as_ref().unwrap().trail[0], g.player.feet.xz());
        g
    };
    let g = wait(Room::Garden, Room::Garden);
    let round = g.games.round.as_ref().unwrap();
    let end = *round.trail.last().unwrap();
    assert!(end.distance(g.heart.companion.xz()) < 0.3);
    // Hearts all the way, and they stay where they are while she follows them.
    let hearts = g.crumbs();
    let long: f32 = round.trail.windows(2).map(|p| p[0].distance(p[1])).sum();
    assert!((hearts.len() as f32 - long / 0.62).abs() < 4., "{long} m");
    assert!(hearts[0].distance(g.player.feet) < 1.3);
    assert!(hearts.last().unwrap().xz().distance(end) < 1.);

    // From elsewhere the hearts only lead to the door.
    for (from, to, door) in [
        (Room::Lounge, Room::Pantry, Door::Pantry.center()),
        (Room::Kitchen, Room::Bedroom, Door::Bedroom.center()),
        (Room::Kitchen, Room::Garden, Door::Glass.center()),
        (Room::Bedroom, Room::Garden, crate::movement::EXIT.xz()),
        (Room::Garden, Room::Entry, Door::Entry.center()),
    ] {
        let g = wait(from, to);
        let end = *g.games.round.as_ref().unwrap().trail.last().unwrap();
        assert!(end.distance(door) < 0.9, "{from:?} to {to:?}: {end}");
        assert_eq!(Room::of(end), to);
        assert!(!g.crumbs().is_empty(), "{from:?} to {to:?}");
    }
}

#[test]
fn ina_looks_in_two_wrong_places_before_she_finds_leonie() {
    let mut longest = 0;
    for (n, from) in Room::ALL.into_iter().enumerate() {
        for (place, spot) in spots::ALL.iter().enumerate() {
            let mut g = start(from);
            g.tick += (n * 97 + place * 31) as u64;
            g.games.played[0] = 1;
            g.begin_round(Sport::Hide);
            assert!(!g.games.round.as_ref().unwrap().leads);
            let mut way = vec![];
            let mut wrong = vec![];
            let mut was = None;
            let mut hunt = 0;
            let said = play(&mut g, 9000, |g| {
                let round = g.games.round.as_ref().unwrap();
                if round.looks.is_some() && was.is_none() {
                    wrong.push(Room::of(g.heart.companion.xz()));
                }
                was = round.looks;
                hunt += u64::from(round.phase == Phase::Hunt);
                let goal = spot.at.xz();
                if g.player.feet.xz().distance(goal) < 0.3 {
                    return Vec2::ZERO;
                }
                go(g, Everywhere, goal, &mut way)
            });
            longest = longest.max(hunt);
            let round = format!("{from:?} {place} {hunt} {wrong:?}: {said:?}");
            assert!(said.contains(&Line::InaFive), "{round}");
            // Another room first, then a wrong place in this one
            assert!((2..=3).contains(&wrong.len()), "{round}");
            let only = spot.room() == Room::Guest;
            assert!(
                wrong[0] != spot.room() && (wrong[1] == spot.room()) != only,
                "{round}"
            );
            assert!(hunt <= 3000, "{round}");
            assert!(said.contains(&Line::NotHere) && said.contains(&Line::WhereIs));
            assert!(said.contains(&Line::HereYouAre), "{round}");
            // The place of the hug is good for the next choice as well.
            g.goal = Goal::Follow;
            beside(&mut g);
            step(&mut g, Vec2::ZERO);
            assert!(g.picks().is_some(), "{round} at {}", g.player.feet);
        }
    }
    println!("longest search {longest}");
}

#[test]
fn whoever_moves_on_behind_inas_back_is_found_as_well() {
    for (first, then) in [(14, 0), (0, 23), (23, 8), (12, 26), (18, 10), (27, 29)] {
        let mut g = start(Room::Lounge);
        g.games.played[0] = 1;
        g.begin_round(Sport::Hide);
        let mut way = vec![];
        let mut moved = false;
        play(&mut g, 14000, |g| {
            let round = g.games.round.as_ref().unwrap();
            moved |= round.phase == Phase::Hunt && !g.ina_is_near();
            let goal = spots::ALL[if moved { then } else { first }].at.xz();
            if g.player.feet.xz().distance(goal) < 0.3 {
                return Vec2::ZERO;
            }
            go(g, Everywhere, goal, &mut way)
        });
        assert!(moved, "{first} to {then}");
    }
}

#[test]
fn without_a_hiding_place_ina_keeps_waiting() {
    let mut g = start(Room::Bedroom);
    g.games.played[0] = 1;
    g.begin_round(Sport::Hide);
    for _ in 0..3000 {
        step(&mut g, Vec2::ZERO);
    }
    let round = g.games.round.as_ref().unwrap();
    assert_eq!(round.phase, Phase::Count);
    assert_eq!(g.number(), None);
    // Stars shine in every room that is in the picture.
    let shine = |g: &Journey| -> Vec<Room> {
        let on = g.glowing().filter(|(_, share)| *share > 0.5);
        on.map(|(s, _)| s.room()).collect()
    };
    assert_eq!(shine(&g), [Room::Bedroom; 6]);
    g.player.feet = start(Room::Garden).player.feet;
    assert!(shine(&g).contains(&Room::Playground) && !shine(&g).contains(&Room::Bedroom));
    g.player.feet = start(Room::Kitchen).player.feet;
    assert!(shine(&g).contains(&Room::Lounge) && !shine(&g).contains(&Room::Pantry));
    g.home = crate::home::Home::unlocked();
    assert!(shine(&g).contains(&Room::Pantry));
    assert_eq!(g.task_line(), Some(Line::HidePlace));
}

#[test]
fn ina_gets_tired_and_is_caught() {
    let mut g = start(Room::Garden);
    g.begin_round(Sport::Tag);
    // A child who simply runs after her
    let mut way = vec![];
    let mut caught = 0;
    let said = play(&mut g, 6000, |g| {
        let round = g.games.round.as_ref().unwrap();
        if round.phase == Phase::Hunt {
            caught = g.tick - round.since;
        }
        go(g, Area::Garden, g.heart.companion.xz(), &mut way) * 0.9
    });
    println!("caught after {caught}");
    assert!((200..3200).contains(&caught));
    assert_eq!(said[0], Line::CatchMe);
    assert!(said.ends_with(&[Line::GotIna, Line::InaCaught]));
}

#[test]
fn ina_never_leaves_the_garden_or_runs_through_anything() {
    for seed in 0..5 {
        let mut g = start(Room::Garden);
        g.tick += seed * 431;
        g.begin_round(Sport::Tag);
        let mut way = vec![];
        let mut moved = 0.;
        for _ in 0..2500 {
            let was = g.heart.companion.xz();
            // Always close behind, but never fast enough
            let to = go(&g, Area::Garden, was, &mut way);
            let near = g.player.feet.xz().distance(was) < 1.6;
            step(&mut g, if near { Vec2::ZERO } else { to });
            let Some(round) = &g.games.round else { break };
            assert_ne!(round.phase, Phase::End);
            let ina = g.heart.companion.xz();
            moved += was.distance(ina);
            assert!(Ground::new(Area::Garden, &g).free(ina), "{ina}");
        }
        assert!(moved > 25., "only {moved} m");
    }
}

#[test]
fn ina_catches_whoever_stands_and_gives_up_on_a_fast_runner() {
    let begin = || {
        let mut g = start(Room::Garden);
        g.games.played[1] = 1;
        g.begin_round(Sport::Tag);
        g
    };
    let mut g = begin();
    let said = play(&mut g, 2500, |_| Vec2::ZERO);
    assert!(said.contains(&Line::GotLeonie) && !said.contains(&Line::TooFast));

    // Up on the tower nobody is caught.
    let mut g = begin();
    let deck = TOWER.with_y(DECK + 0.01);
    for _ in 0..2900 {
        g.player.feet = deck;
        step(&mut g, Vec2::ZERO);
        let round = g.games.round.as_ref().unwrap();
        assert_ne!(round.phase, Phase::End);
    }
    assert!(g.at_haus());
    g.player.feet = at(12., 0.01, 1.);
    let mut way = vec![];
    let mut goal = vec2(0., 0.);
    let said = play(&mut g, 3000, |g| {
        // Away from her, to and fro across the meadow
        let far = [at(-3., 0., 3.), at(9., 0., 3.)].map(Vec3::xz);
        let ina = g.heart.companion.xz();
        if goal == Vec2::ZERO || goal.distance(g.player.feet.xz()) < 0.5 {
            goal = *far
                .iter()
                .max_by(|a, b| a.distance(ina).total_cmp(&b.distance(ina)))
                .unwrap();
            way.clear();
        }
        go(g, Area::Garden, goal, &mut way)
    });
    assert!(said.contains(&Line::TooFast), "{said:?}");
}

#[test]
fn both_take_turns() {
    let mut g = start(Room::Garden);
    for sport in [Sport::Hide, Sport::Tag] {
        for turn in 0..4 {
            g.begin_round(sport);
            assert_eq!(g.games.round.as_ref().unwrap().leads, turn % 2 == 0);
            g.quit_round();
        }
    }
}

#[test]
fn another_round_is_offered_after_the_hug() {
    let mut g = start(Room::Garden);
    g.games.played[1] = 1;
    g.begin_round(Sport::Tag);
    play(&mut g, 2500, |_| Vec2::ZERO);
    assert_eq!(g.games.choice, Some(Sport::Tag));
    g.goal = Goal::Follow;
    beside(&mut g);
    for _ in 0..60 {
        step(&mut g, Vec2::ZERO);
    }
    assert!(matches!(g.game_line(), Some(Line::Again | Line::AgainToo)));
    assert_eq!(g.picks().map(|p| p.1), Some(2));
    assert_eq!(g.interaction(), Some(Interaction::Invite(Sport::Tag)));
}

#[test]
fn a_chosen_game_comes_before_ladders_and_doors() {
    let mut g = start(Room::Bedroom);
    g.player.feet = vec3(-4.56, 0.01, -1.1);
    beside(&mut g);
    assert_eq!(g.interaction(), Some(Interaction::Up));
    g.games.choice = Some(Sport::Hide);
    assert_eq!(g.interaction(), Some(Interaction::Invite(Sport::Hide)));
    // Two steps on the spot, then a walk to and fro
    for (ticks, choice) in [(100, Some(Sport::Hide)), (100, None)] {
        for i in 0..ticks {
            step(&mut g, Vec2::X * if i % 2 == 0 { 0.4 } else { -0.4 });
        }
        assert_eq!(g.games.choice, choice);
    }
    assert_eq!(g.interaction(), Some(Interaction::Up));
}

#[test]
fn pictures_stay_while_leafing_beside_a_door() {
    let shed = crate::enchantment::DOOR + vec3(0.4, 0.01, 0.9);
    let doors = [
        (shed, Interaction::Investigate),
        (vec3(-9.6, 0.01, 13.2), Interaction::Door(Door::Pantry)),
        (vec3(-2., 0.01, 5.2), Interaction::Door(Door::Bedroom)),
    ];
    for (at, door) in doors {
        let mut g = start(Room::Hall);
        g.player.feet = at;
        beside(&mut g);
        assert_eq!(g.interaction(), Some(door));
        // As after a round of hide and seek
        g.games.choice = Some(Sport::Hide);
        let all = g.pastimes().len();
        for n in 0..all * 2 {
            for _ in 0..200 {
                step(&mut g, Vec2::ZERO);
            }
            assert_eq!(g.picks().unwrap().1, (n + 1) % all, "{door:?}");
            assert!(g.browse_games(1));
        }
        while g.games.choice.is_some() {
            assert!(g.browse_games(1));
        }
        assert_eq!(g.interaction(), Some(Interaction::Hug));
        g.interact(Interaction::Hug);
        step(&mut g, Vec2::ZERO);
        g.goal = Goal::Follow;
        assert_eq!(g.interaction(), Some(door));
    }
}

#[test]
fn leaving_the_area_or_a_toy_ends_the_game() {
    let begin = |sport| {
        let mut g = start(Room::Garden);
        g.begin_round(sport);
        for _ in 0..900 {
            step(&mut g, Vec2::ZERO);
        }
        assert!(g.in_round());
        g
    };
    // Tag stays outside, hide and seek goes on in every room.
    for room in Room::ALL {
        for sport in [Sport::Hide, Sport::Tag] {
            let mut g = begin(sport);
            g.player.feet = start(room).player.feet;
            step(&mut g, Vec2::ZERO);
            assert_eq!(g.in_round(), sport == Sport::Hide || room.outside());
        }
    }
    // The way to the Heart Tree ends both.
    let mut g = begin(Sport::Hide);
    assert!(g.may_travel() && !begin(Sport::Tag).may_travel());
    g.passage.route = crate::location::Route::Portal(g.tick);
    step(&mut g, Vec2::ZERO);
    assert!(!g.in_round() && g.goal != Goal::Hug && g.game_line().is_none());
    assert_eq!(g.games.choice, None);

    for toy in [Play::Swing(0), Play::Bake] {
        let mut g = begin(Sport::Tag);
        g.player.feet = crate::playground::pivot(0).with_y(0.01);
        g.stage(toy, 5, Vec2::ZERO);
        step(&mut g, Vec2::ZERO);
        assert!(!g.in_round(), "{toy:?}");
    }
}

#[test]
fn ina_does_not_follow_through_the_heart_door() {
    let mut g = start(Room::Bedroom);
    g.games.played[0] = 1;
    g.begin_round(Sport::Hide);
    for _ in 0..200 {
        step(&mut g, Vec2::ZERO);
    }
    let ina = g.heart.companion;
    g.player.feet = crate::movement::EXIT + vec3(0., 0.01, 0.9);
    assert_eq!(g.interaction(), Some(Interaction::Leave));
    g.interact(Interaction::Leave);
    step(&mut g, Vec2::ZERO);
    assert!(g.in_round() && g.outside());
    assert!(g.heart.companion.distance(ina) < 0.1);
    g.player.feet = garden::GATE + vec3(0., 0.01, -0.9);
    assert_eq!(g.interaction(), Some(Interaction::Return));
    // Outside a round she comes along.
    g.quit_round();
    g.interact(Interaction::Return);
    assert!(!g.outside() && g.heart.companion.distance(g.player.feet) < 1.2);
}

#[test]
fn eyes_stay_shut_while_somebody_counts() {
    let mut g = start(Room::Bedroom);
    g.begin_round(Sport::Hide);
    for _ in 0..FIRST + 200 {
        step(&mut g, Vec2::X);
    }
    assert_eq!(g.leonie_peeks_not(0.), 1.);
    assert_eq!(g.led(), Some(Vec2::ZERO));
    assert_eq!(g.interaction(), None);
    g.games.played[0] = 1;
    g.begin_round(Sport::Hide);
    for _ in 0..INA_FIRST {
        step(&mut g, Vec2::ZERO);
    }
    assert_eq!((g.ina_peeks_not(0.), g.leonie_peeks_not(0.)), (1., 0.));
    assert_eq!(g.led(), None);
}

/// How long a chase takes, for a runner who always knows the way
fn chases(speed: f32) -> Vec<u64> {
    let mut all: Vec<_> = (0..20)
        .map(|seed| {
            let mut g = start(Room::Garden);
            g.tick += seed * 431;
            let starts = [(-1.6, 3.4), (-4., 3.6), (2., 4.5), (13., 1.2), (-6.5, -2.)];
            let (x, z) = starts[seed as usize % starts.len()];
            g.player.feet = at(x, 0.01, z);
            beside(&mut g);
            g.begin_round(Sport::Tag);
            let mut way = vec![];
            let mut caught = 0;
            play(&mut g, 6000, |g| {
                let round = g.games.round.as_ref().unwrap();
                if round.phase == Phase::Hunt {
                    caught = g.tick - round.since;
                }
                go(g, Area::Garden, g.heart.companion.xz(), &mut way) * speed / 4.8
            });
            caught
        })
        .collect();
    all.sort_unstable();
    all
}

#[test]
fn a_chase_is_neither_over_at_once_nor_endless() {
    // As fast as Leonie can be, and a small child who often stops
    for (speed, most) in [(5., 2600), (2.5, 3400)] {
        let all = chases(speed);
        println!("{speed}: {all:?}");
        assert!(all[2] > 500 && *all.last().unwrap() < most, "{all:?}");
    }
}

/// A game that was chosen on the way must not take the button away at a basin.
#[test]
fn clean_hands_come_before_a_chosen_game() {
    for (i, feet) in [
        vec3(-10.05, 0.01, 17.17),
        vec3(4.85, 0.01, 6.75),
        vec3(-9.3, 0.01, 10.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = start(Room::Bath);
        g.player.feet = feet;
        beside(&mut g);
        let wash = Some(Interaction::Hands(i));
        assert_eq!(g.interaction(), wash);
        g.games.choice = Some(Sport::Hide);
        g.games.browsed = Some(g.tick);
        assert_eq!(g.interaction(), wash);
        assert!(g.picks().is_none());
        // Right after a round Ina asks for another one. Leonie can answer until she
        // takes a step.
        g.games.again = Some(g.tick);
        g.tick += 200;
        g.games.still = 200;
        assert_eq!(g.interaction(), Some(Interaction::Invite(Sport::Hide)));
        g.games.still = 0;
        assert_eq!(g.interaction(), wash);
        // A few steps farther away the game gets its turn again.
        g.player.feet.x -= 1.1;
        beside(&mut g);
        assert_eq!(g.interaction(), Some(Interaction::Invite(Sport::Hide)));
    }
}
