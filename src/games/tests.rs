use super::path::Map;
use super::*;
use crate::{garden::at, play::Toy, playground::DECK};

const AREAS: [Area; 3] = [Area::Room, Area::Home, Area::Garden];

fn start(area: Area) -> Journey {
    let mut g = Journey::checkpoint(true);
    g.tick = 1000;
    g.feet = match area {
        Area::Room => vec3(0.6, 0.01, 1.4),
        Area::Home => vec3(-9.6, 0.01, 1.7),
        Area::Garden => at(-1.6, 0.01, 3.4),
    };
    g.grounded = true;
    beside(&mut g);
    assert_eq!(Area::of(&g), Some(area));
    g
}
fn beside(g: &mut Journey) {
    g.previous = g.feet;
    let floor = g.feet.y - 0.01;
    g.heart.companion = vec3(g.feet.x + 0.7, floor + SCARF, g.feet.z);
}

/// One tick. Leonie walks like a child who may be led.
fn step(g: &mut Journey, want: Vec2) {
    g.tick += 1;
    let way = g.led().map_or(want, |w| w * 5.);
    g.previous = g.feet;
    g.speed = way.length();
    g.feet += vec3(way.x, 0., way.y) * DT;
    g.play_round();
}

/// Walks towards a place around everything that is in the way.
fn go(g: &Journey, area: Area, goal: Vec2, way: &mut Vec<Vec2>) -> Vec2 {
    let here = g.feet.xz();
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
            let gap = g.feet.xz().distance(g.heart.companion.xz());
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
    for area in AREAS {
        let g = start(area);
        let ground = Ground::new(area, &g);
        let places = spots::all(area);
        assert!(places.len() >= 5);
        for (i, a) in places.iter().enumerate() {
            assert!(ground.free(a.at.xz()), "{area:?} {i} is blocked");
            assert!(ground.way(g.feet.xz(), a.at.xz()).is_some());
            assert!(a.flag.xz().distance(a.at.xz()) < 1.8);
            for (j, b) in places.iter().enumerate().skip(i + 1) {
                assert!(a.at.distance(b.at) > 1.5, "{area:?} {i} {j}");
                let way = ground.way(a.at.xz(), b.at.xz()).unwrap();
                let mut from = a.at.xz();
                for p in way {
                    assert!(ground.clear(from, p), "{area:?} {i} to {j}");
                    from = p;
                }
            }
        }
    }
}

#[test]
fn maps_agree_with_the_ground_leonie_walks_on() {
    for area in AREAS {
        let map = Map::of(area);
        let g = start(area);
        let ground = Ground::new(area, &g);
        assert!(ground.flat(g.feet.xz()));
        assert!(!ground.free(vec2(90., 90.)));
        assert!(std::ptr::eq(map, Map::of(area)));
    }
    let g = start(Area::Garden);
    let ground = Ground::new(Area::Garden, &g);
    assert!(!ground.free(garden::TREE.xz()) && !ground.free(garden::SHED.xz()));
    // Around the pond, not through it
    let way = ground
        .way(at(1.6, 0., 1.4).xz(), at(6.2, 0., 1.4).xz())
        .unwrap();
    assert!(!way.is_empty());
}

#[test]
fn building_bricks_close_the_way() {
    use crate::bricks::Kind::Cube;
    let mut g = start(Area::Room);
    let before = Ground::new(Area::Room, &g).free(vec2(0., 0.));
    g.bricks.town(&[(Cube, 0, 0, 0), (Cube, 0, 0, 0)]);
    let ground = Ground::new(Area::Room, &g);
    let shut = (-8..8).any(|x| (-8..8).any(|y| !ground.free(vec2(x as f32, y as f32) * 0.25)));
    assert!(before && shut);
}

#[test]
fn pictures_offer_only_what_is_possible() {
    let mut g = start(Area::Garden);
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

    let g = start(Area::Room);
    assert_eq!(g.pastimes(), &[None, Some(Sport::Hide)]);
    // Before she is awake and with a friend in her arms there is only the hug.
    let mut asleep = Journey::default();
    assert!(!asleep.browse_games(1) && asleep.picks().is_none());
    let mut full = start(Area::Room);
    full.friends.pickup(Toy::Bunny);
    assert!(!full.browse_games(1) && full.picks().is_none());
}

#[test]
fn leonie_finds_ina_in_every_area_and_they_hug() {
    for area in AREAS {
        for try_ in 0..6 {
            let mut g = start(area);
            g.tick += try_ * 777;
            g.begin_round(Sport::Hide);
            let place = g.games.round.as_ref().unwrap().place;
            let goal = spots::all(area)[place].at;
            let mut way = vec![];
            let mut counted = vec![];
            let said = play(&mut g, 4000, |g| {
                if let Some((n, _)) = g.number()
                    && !counted.contains(&n)
                {
                    counted.push(n);
                }
                go(g, area, goal.xz(), &mut way)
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
            assert!(said.contains(&Line::FoundIna) && said.contains(&Line::InaFound));
        }
    }
}

#[test]
fn help_arrives_step_by_step() {
    let mut g = start(Area::Garden);
    g.begin_round(Sport::Hide);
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
            assert_eq!(seen[1], t > WAVE);
            assert_eq!(seen[2], t >= TRAIL);
        }
    }
    let round = g.games.round.as_ref().unwrap();
    let end = *round.trail.last().unwrap();
    assert!(end.distance(g.heart.companion.xz()) < 0.3);
    assert_eq!(round.trail[0], g.feet.xz());
    // Hearts all the way, and they stay where they are while she follows them.
    let hearts = g.crumbs();
    println!("{:?} {hearts:?}", g.feet);
    let long: f32 = round.trail.windows(2).map(|p| p[0].distance(p[1])).sum();
    assert!((hearts.len() as f32 - long / 0.62).abs() < 4., "{long} m");
    assert!(hearts[0].distance(g.feet) < 1.3);
    assert!(hearts.last().unwrap().xz().distance(end) < 1.);
}

#[test]
fn ina_looks_in_two_wrong_places_before_she_finds_leonie() {
    for area in AREAS {
        for (place, spot) in spots::all(area).iter().enumerate() {
            let mut g = start(area);
            g.games.played[0] = 1;
            g.begin_round(Sport::Hide);
            assert!(!g.games.round.as_ref().unwrap().leads);
            let mut way = vec![];
            let mut wrong = 0;
            let mut was = None;
            let said = play(&mut g, 9000, |g| {
                let looks = g.games.round.as_ref().unwrap().looks;
                if looks.is_some() && was.is_none() {
                    wrong += 1;
                }
                was = looks;
                let goal = spot.at.xz();
                if g.feet.xz().distance(goal) < 0.3 {
                    return Vec2::ZERO;
                }
                go(g, area, goal, &mut way)
            });
            let round = format!("{area:?} {place}: {said:?}");
            assert!(said.contains(&Line::InaFive), "{round}");
            assert!((2..=3).contains(&wrong), "{wrong} {round}");
            assert!(said.contains(&Line::NotHere) && said.contains(&Line::WhereIs));
            assert!(said.contains(&Line::HereYouAre), "{round}");
            // The place of the hug is good for the next choice as well.
            g.goal = Goal::Follow;
            beside(&mut g);
            step(&mut g, Vec2::ZERO);
            assert!(g.picks().is_some(), "{round} at {}", g.feet);
        }
    }
}

#[test]
fn without_a_hiding_place_ina_keeps_waiting() {
    let mut g = start(Area::Room);
    g.games.played[0] = 1;
    g.begin_round(Sport::Hide);
    for _ in 0..3000 {
        step(&mut g, Vec2::ZERO);
    }
    let round = g.games.round.as_ref().unwrap();
    assert_eq!(round.phase, Phase::Count);
    assert_eq!(g.number(), None);
    assert!(g.glowing().all(|(_, share)| share > 0.5));
    assert_eq!(g.task_line(), Some(Line::HidePlace));
}

#[test]
fn ina_gets_tired_and_is_caught() {
    let mut g = start(Area::Garden);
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
        let mut g = start(Area::Garden);
        g.tick += seed * 431;
        g.begin_round(Sport::Tag);
        let mut way = vec![];
        let mut moved = 0.;
        for _ in 0..2500 {
            let was = g.heart.companion.xz();
            // Always close behind, but never fast enough
            let to = go(&g, Area::Garden, was, &mut way);
            let near = g.feet.xz().distance(was) < 1.6;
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
        let mut g = start(Area::Garden);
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
        g.feet = deck;
        step(&mut g, Vec2::ZERO);
        let round = g.games.round.as_ref().unwrap();
        assert_ne!(round.phase, Phase::End);
    }
    assert!(g.at_haus());
    g.feet = at(12., 0.01, 1.);
    let mut way = vec![];
    let mut goal = vec2(0., 0.);
    let said = play(&mut g, 3000, |g| {
        // Away from her, to and fro across the meadow
        let far = [at(-3., 0., 3.), at(9., 0., 3.)].map(Vec3::xz);
        let ina = g.heart.companion.xz();
        if goal == Vec2::ZERO || goal.distance(g.feet.xz()) < 0.5 {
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
    let mut g = start(Area::Garden);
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
    let mut g = start(Area::Garden);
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
    let mut g = start(Area::Room);
    g.feet = vec3(-4.56, 0.01, -1.1);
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
fn leaving_the_area_or_a_toy_ends_the_game() {
    let begin = |sport| {
        let mut g = start(Area::Garden);
        g.begin_round(sport);
        for _ in 0..900 {
            step(&mut g, Vec2::ZERO);
        }
        assert!(g.in_round());
        g
    };
    let mut g = begin(Sport::Hide);
    g.feet = vec3(0.6, 0.01, 1.4);
    step(&mut g, Vec2::ZERO);
    assert!(!g.in_round() && g.goal != Goal::Hug && g.game_line().is_none());
    assert_eq!(g.games.choice, None);

    for toy in [Play::Swing(0), Play::Bake] {
        let mut g = begin(Sport::Tag);
        g.feet = crate::playground::pivot(0).with_y(0.01);
        g.stage(toy, 5, Vec2::ZERO);
        step(&mut g, Vec2::ZERO);
        assert!(!g.in_round(), "{toy:?}");
    }
}

#[test]
fn eyes_stay_shut_while_somebody_counts() {
    let mut g = start(Area::Room);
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
            let mut g = start(Area::Garden);
            g.tick += seed * 431;
            let starts = [(-1.6, 3.4), (-4., 3.6), (2., 4.5), (13., 1.2), (-6.5, -2.)];
            let (x, z) = starts[seed as usize % starts.len()];
            g.feet = at(x, 0.01, z);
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
