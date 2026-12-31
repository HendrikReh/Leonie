use super::*;
use crate::{movement::Goal, play::Toy};
use std::f32::consts::TAU;

fn standing(x: f32, y: f32, z: f32) -> Journey {
    let mut j = Journey::checkpoint(true);
    j.player.feet = at(x, y, z);
    j.player.previous = j.player.feet;
    j.player.grounded = true;
    j
}
/// One tick of the clock for everything that moves by itself
fn tick(j: &mut Journey) {
    j.tick += 1;
    j.play_along();
}
/// Rides until Leonie leaves the toy, then lets her fall down.
fn ride(j: &mut Journey, kind: Play, stick: impl Fn(&Ride) -> Vec2) -> u32 {
    let mut ride = j.play_start(kind, true);
    for n in 1..4000 {
        let input = stick(&ride);
        match j.play_on(ride, input, false, false) {
            Some(next) => ride = next,
            None => {
                land(j);
                return n;
            }
        }
        assert!(
            j.player.feet.is_finite() && contains(j.player.feet.xz()),
            "{:?}",
            j.player.feet
        );
        tick(j);
    }
    panic!("{kind:?} never ends, {ride:?}");
}
fn land(j: &mut Journey) {
    for _ in 0..400 {
        if j.player.grounded {
            assert!(
                contains(j.player.feet.xz()),
                "Outside at {:?}",
                j.player.feet
            );
            return;
        }
        tick(j);
        j.advance_for_test(Vec2::ZERO, |feet, v| {
            let mut next = feet + v * 0.01;
            let floor = floor(next) + 0.01;
            let land = next.y <= floor && v.y <= 0.;
            if land {
                next.y = floor;
            }
            (next, land)
        });
    }
    panic!("Still in the air at {:?}", j.player.feet);
}

#[test]
fn the_slide_is_one_smooth_way_down_to_the_ground() {
    for (i, h) in CHUTE.into_iter().enumerate() {
        assert!((chute(i as f32 * CHUTE_STEP) - h).abs() < 1e-4);
    }
    assert_eq!(chute(0.), DECK);
    for i in 0..400 {
        let u = i as f32 * 0.01;
        assert!(chute(u + 0.01) <= chute(u) + 1e-4, "Uphill at {u}");
        // Walking up works without a jump.
        assert!(chute(u) - chute(u + 0.05) < STEP);
        let p = chute_point(u);
        assert!((floor(p) - chute(u)).abs() < 0.03, "{u}: {}", floor(p));
    }
}

#[test]
fn nobody_is_lifted_onto_the_deck_from_below() {
    assert_eq!(floor(TOWER + vec3(0., 0.01, 1.05)), 0.);
    assert_eq!(floor(TOWER + vec3(0., DECK, 0.)), DECK);
    assert!(on_deck(TOWER + vec3(0., DECK + 0.01, 0.)));
    assert_eq!(floor(SAND), SAND_TOP);
    let rim = SAND + Vec3::X * SAND_HALF.x;
    assert!((floor(rim) - RIM).abs() < 0.01);
}

#[test]
fn the_arch_leads_to_every_toy() {
    // From the pond through the arch, always on the lawn
    for i in 0..=40 {
        let p = at(9., 0., -0.6).lerp(at(12.5, 0., -0.9), i as f32 / 40.);
        assert!(contains(p.xz()), "{p:?}");
    }
    for p in [SWING, TOWER, SAND, pivot(0), pivot(1), sand::BOWL] {
        assert!(area(p.with_y(0.)), "{p:?}");
    }
    let mut asleep = Journey::checkpoint(false);
    asleep.player.feet = SAND;
    assert!(asleep.at_playground(), "Open from the first visit on");
}

#[test]
fn pushing_along_swings_high_but_never_over_the_top() {
    let mut p = Pendulum {
        angle: 0.,
        rate: 0.5,
    };
    let mut highest = 0_f32;
    for _ in 0..3000 {
        p.step(swing_push(vec2(p.rate.signum(), 0.), p.rate), 0.);
        highest = highest.max(p.angle.abs());
    }
    assert!((1.0..=HIGHEST).contains(&highest), "{highest}");
    // Holding the stick up is slower, but it works as well.
    let mut easy = Pendulum {
        angle: 0.,
        rate: 0.5,
    };
    for _ in 0..4000 {
        easy.step(swing_push(Vec2::NEG_Y, easy.rate), 0.);
    }
    assert!(easy.reach() > 0.6, "{}", easy.reach());
    // Without a push it comes to rest.
    for _ in 0..12000 {
        p.step(0., 0.35);
    }
    assert!(p.power() < 0.001);
}

#[test]
fn a_leap_from_the_swing_flies_forward_and_getting_off_is_gentle() {
    let mut j = standing(14.1, 0.01, 3.05);
    assert_eq!(j.play_choice(), Some(Swing(0)));
    let mut ride = j.play_start(Swing(0), false);
    for _ in 0..1500 {
        let rate = j.playground.swings[0].rate;
        ride = j
            .play_on(ride, vec2(rate.signum(), 0.), false, false)
            .unwrap();
        tick(&mut j);
    }
    while j.playground.swings[0].angle < 0.4 || j.playground.swings[0].rate < 1. {
        ride = j.play_on(ride, Vec2::X, false, false).unwrap();
        tick(&mut j);
    }
    let from = j.player.feet;
    assert!(j.play_on(ride, Vec2::X, false, true).is_none());
    assert!(!j.player.grounded && j.playground.leapt.is_some());
    land(&mut j);
    assert!(
        j.player.feet.x > from.x + 1.2,
        "{from:?} -> {:?}",
        j.player.feet
    );

    let mut j = standing(14.1, 0.01, 1.35);
    assert_eq!(j.play_choice(), Some(Swing(1)));
    let mut ride = j.play_start(Swing(1), false);
    for n in 0..2500 {
        tick(&mut j);
        match j.play_on(ride, Vec2::ZERO, n == 60, false) {
            Some(next) => ride = next,
            None => {
                assert!(j.player.grounded && j.player.feet.y < 0.05);
                return;
            }
        }
    }
    panic!("Never got off");
}

#[test]
fn every_way_up_ends_on_the_deck_and_every_way_down_on_the_ground() {
    let up = [
        (Ladder { up: true }, climb(Ladder { up: true })[0]),
        (Net { up: true }, climb(Net { up: true })[0]),
        (Rails { home: true }, hang(RAIL_LONG)),
    ];
    for (kind, from) in up {
        let mut j = standing(0., 0., 0.);
        j.player.feet = from.with_y(0.01);
        assert_eq!(j.play_choice(), Some(kind));
        ride(&mut j, kind, |_| Vec2::ZERO);
        assert!(
            on_deck(j.player.feet),
            "{kind:?} ends at {:?}",
            j.player.feet
        );
    }
    let deck = |x: f32, z: f32| TOWER + vec3(x, DECK + 0.01, z);
    let down = [
        (Ladder { up: false }, deck(LADDER_X, 0.8)),
        (Net { up: false }, deck(NET_X, 0.8)),
        (Rails { home: false }, deck(1., RAIL_Z)),
        (Pole, deck(1., POLE.y)),
        (Chute, deck(-1., 0.)),
    ];
    for (kind, from) in down {
        let mut j = standing(0., 0., 0.);
        j.player.feet = from;
        assert_eq!(j.play_choice(), Some(kind));
        ride(&mut j, kind, |_| Vec2::ZERO);
        assert!(
            j.player.feet.y < 0.3,
            "{kind:?} ends at {:?}",
            j.player.feet
        );
    }
}

#[test]
fn climbing_can_turn_round_and_walking_on_is_enough() {
    let foot = climb(Ladder { up: true })[0];
    let mut j = standing(0., 0., 0.);
    j.player.feet = foot.with_y(0.01);
    assert_eq!(j.play_approach(Vec2::NEG_Y), Some(Ladder { up: true }));
    assert_eq!(j.play_approach(Vec2::Y), None);
    let ticks = ride(&mut j, Ladder { up: true }, |r| {
        if r.age < 60 { Vec2::NEG_Y } else { Vec2::Y }
    });
    assert!(ticks < 140 && j.player.feet.y < 0.05);
    // From the deck every edge with a way down answers to its direction.
    for (x, z, dir, kind) in [
        (-1., 0., Vec2::NEG_X, Chute),
        (LADDER_X, 0.8, Vec2::Y, Ladder { up: false }),
        (NET_X, 0.8, Vec2::Y, Net { up: false }),
        (1., RAIL_Z, Vec2::X, Rails { home: false }),
        (1., POLE.y, Vec2::X, Pole),
    ] {
        j.player.feet = TOWER + vec3(x, DECK + 0.01, z);
        assert_eq!(j.play_approach(dir), Some(kind));
        assert_eq!(j.play_approach(-dir), None);
    }
}

#[test]
fn standing_still_on_the_slide_sits_down_but_walking_up_goes_on() {
    let mut j = standing(0., 0., 0.);
    j.player.feet = chute_point(2.) + Vec3::Y * 0.01;
    for _ in 0..200 {
        assert!(!j.play_sit(Vec2::X));
    }
    let wait = (0..100).take_while(|_| !j.play_sit(Vec2::ZERO)).count();
    assert!((5..30).contains(&wait), "{wait}");
    let from = j.player.feet;
    let ride = j.play_start(Chute, true);
    j.play_on(ride, Vec2::ZERO, false, false);
    assert!(
        j.player.feet.distance(from) < 0.05,
        "Jumped to {:?}",
        j.player.feet
    );
}

fn work(j: &mut Journey) -> Play {
    let act = j.play_choice().expect("something to do in the sand");
    let mut ride = j.play_start(act, true);
    for _ in 0..200 {
        tick(j);
        match j.play_on(ride, Vec2::ZERO, false, false) {
            Some(next) => ride = next,
            None => {
                j.ride_for_test(None);
                return act;
            }
        }
        j.ride_for_test(Some(ride));
    }
    panic!("{act:?} never ends");
}
/// Stands in the sand so that the marked spot is at `spot`.
fn aim(j: &mut Journey, spot: Vec2) {
    let away = if spot.y > 0. { -0.58 } else { 0.58 };
    j.player.yaw = if spot.y > 0. { 0. } else { PI };
    j.player.feet = SAND + vec3(spot.x, SAND_TOP + 0.01, spot.y + away);
    tick(j);
    assert!(j.playground.sand.spot.unwrap().distance(spot) < 0.01);
}

#[test]
fn cakes_are_baked_decorated_flattened_and_kept() {
    // Ina sleeps, or she would add a cake of her own.
    let mut j = Journey::checkpoint(false);
    j.player.grounded = true;
    j.friends.held = None;
    for mould in 0..MOULDS_COUNT {
        aim(&mut j, vec2(-1.5 + 0.55 * mould as f32, 0.6));
        j.playground.sand.tool = mould + 1;
        assert_eq!(work(&mut j), Bake);
        assert_eq!(j.playground.sand.cakes[mould].mould, mould as u8);
        for deco in 1..=4 {
            assert_eq!(work(&mut j), Adorn);
            assert_eq!(j.playground.sand.cakes[mould].deco, deco);
        }
    }
    let save = j.playground.sand.save();
    let text = serde_json::to_string(&save).unwrap();
    let again = Sandbox::restore(&serde_json::from_str(&text).unwrap());
    assert_eq!(again.save(), save);
    assert_eq!(again.cakes.len(), MOULDS_COUNT);
    j.sand_flatten();
    let left = j.playground.sand.cakes.len();
    assert!(left < MOULDS_COUNT && left > 0);
    assert_eq!(j.playground.sand.crumbs.len(), MOULDS_COUNT - left);
}
const MOULDS_COUNT: usize = sand::MOULDS.len();

#[test]
fn the_sandbox_never_overflows_and_a_broken_save_is_harmless() {
    let mut j = standing(0., 0., 0.);
    j.playground.sand.tool = 1;
    for i in 0..18 {
        aim(
            &mut j,
            vec2(-1.7 + 0.5 * (i % 7) as f32, [-1., 0.1, 1.][i / 7]),
        );
        assert_eq!(work(&mut j), Bake, "{i}");
    }
    assert_eq!(j.playground.sand.cakes.len(), 14);
    let broken =
        r#"{"cakes":[[9,0,0.0,0.0],[1,9,0.0,0.0],[1,1,50.0,0.0],[1,1,0.5,0.5]],"found":255}"#;
    let sand = Sandbox::restore(&serde_json::from_str(broken).unwrap());
    assert_eq!(sand.cakes.len(), 1);
    assert!(sand.full());
    assert_eq!(serde_json::from_str::<sand::Save>("{}").unwrap(), default());
}

#[test]
fn digging_at_every_glitter_finds_all_treasures_and_hides_them_again() {
    let mut j = standing(0., 0., 0.);
    for found in 0..sand::TREASURES.len() {
        assert_eq!(j.playground.sand.found.count_ones() as usize, found);
        let next = j.playground.sand.glints().next().unwrap() - SAND;
        aim(&mut j, next.xz());
        assert_eq!(work(&mut j), Dig);
        assert!(j.playground.sand.treasure.is_some());
    }
    assert!(j.playground.sand.full() && j.playground.sand.glints().next().is_none());
    j.player.feet = sand::BOWL.with_y(0.01) - Vec3::Z * 0.4;
    assert_eq!(work(&mut j), Hide);
    assert_eq!(j.playground.sand.found, 0);
}

#[test]
fn a_friend_in_the_arms_comes_first_in_the_sand() {
    let mut j = standing(0., 0., 0.);
    aim(&mut j, vec2(0.4, 0.2));
    j.friends.pickup(Toy::Cat);
    assert!(j.sand_full_hands() && j.play_choice().is_none());
    // The swing takes both of them.
    j.player.feet = pivot(0).with_y(0.01);
    assert_eq!(j.play_choice(), Some(Swing(0)));
}

#[test]
fn ina_plays_along_only_when_she_is_awake() {
    let mut j = standing(14.1, 0.01, 3.05);
    j.playground.swings = default();
    let mut ride = j.play_start(Swing(0), false);
    for _ in 0..1200 {
        let rate = j.playground.swings[0].rate;
        ride = j
            .play_on(ride, vec2(rate.signum(), 0.), false, false)
            .unwrap();
        j.ride_for_test(Some(ride));
        if let Some((seat, _)) = j.ina_seat() {
            j.heart.companion = seat;
        }
        tick(&mut j);
    }
    assert!(j.playground.ina_on(Fun::Swing(1)));
    let (own, hers) = (j.playground.swings[0], j.playground.swings[1]);
    assert!(hers.reach() > 0.4 && hers.reach() < own.reach());

    let mut asleep = Journey::checkpoint(false);
    asleep.player.feet = SAND;
    asleep.goal = Goal::Follow;
    for _ in 0..1000 {
        tick(&mut asleep);
    }
    assert!(asleep.playground.fun.is_none());
}

#[test]
fn ina_bakes_her_own_cake_and_comes_down_the_slide() {
    let mut j = standing(0., 0., 0.);
    j.player.feet = SAND + vec3(0.8, SAND_TOP + 0.01, 0.6);
    for _ in 0..1400 {
        tick(&mut j);
    }
    assert!(j.playground.ina_on(Fun::Sand));
    assert_eq!(j.playground.sand.cakes.len(), 1, "One cake is enough");
    let mut j = standing(0., 0., 0.);
    j.player.feet = TOWER + vec3(-1., DECK + 0.01, 0.);
    let ride = j.play_start(Chute, true);
    j.ride_for_test(Some(ride));
    tick(&mut j);
    j.ride_for_test(None);
    let mut last = f32::MAX;
    let mut down = 0;
    while j.playground.ina_on(Fun::Chute) {
        let x = j.ina_seat().unwrap().0.x;
        assert!(x <= last + 0.02);
        last = x;
        down += 1;
        assert!(down < 1000);
        tick(&mut j);
    }
    assert!(down > 100);
}

#[test]
fn poses_stay_finite_on_every_toy() {
    let mut j = standing(0., 0., 0.);
    aim(&mut j, vec2(0.4, 0.2));
    for kind in [
        Swing(0),
        Ladder { up: true },
        Net { up: true },
        Rails { home: false },
        Pole,
        Chute,
        Bake,
        Dig,
    ] {
        let ride = j.play_start(kind, true);
        j.ride_for_test(Some(ride));
        for joint in ["Arm", "Fore", "Thigh", "Shin", "Spine", "Head"] {
            for side in ["L", "R"] {
                if let Some(q) = j.play_joint(joint, side) {
                    assert!(q.is_normalized() && q.to_axis_angle().1.abs() < TAU);
                }
            }
        }
        assert!(j.play_pose().unwrap().turn.is_normalized());
    }
}
