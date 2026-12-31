use super::*;
use crate::{
    climb::perch,
    movement::Interaction,
    portal::{LAND, TREE},
    settings::Aids,
};

fn put(j: &mut Journey, p: Vec3) {
    j.player.feet = p;
    j.player.previous = p;
    j.heart.companion = p + vec3(0.88, 0.58, 0.08);
}
/// In the nest in front of the open gate
fn in_the_nest() -> Journey {
    let mut j = Journey::checkpoint(true);
    j.tick = 2000;
    j.passage.route = crate::location::Route::Island;
    j.passage.bloomed = true;
    j.passage.luna = true;
    j.passage.home = true;
    j.passage.gate = true;
    j.lumies.saved = 7;
    put(&mut j, perch(TOP).at + Vec3::Y * 0.01);
    j.arrive(TOP);
    j
}
fn on_the_clearing(p: Vec3) -> Journey {
    let mut j = in_the_nest();
    j.stage_glade(p);
    j
}
/// The order of movement::simulate and companion
fn tick(j: &mut Journey, dir: Vec2, jump: bool) {
    let dir = j.steer(dir, Vec2::ZERO, false, DT);
    j.player.previous = j.player.feet;
    j.tick += 1;
    let dir = j.try_blossom(dir);
    if j.passing().is_some() {
        j.pass();
    } else {
        j.try_hill();
        if let Some(t) = j.listening() {
            j.direct(t);
        } else {
            let jump = jump.then_some(j.tick);
            if j.passage.island() {
                j.walk_island(dir, jump, Aids::default(), DT);
            } else {
                j.walk_glade(dir, jump, Aids::default(), DT);
            }
        }
    }
    j.follow();
}
/// The stick that leads to a place
fn way(j: &Journey, to: Vec3) -> Vec2 {
    let v = Quat::from_rotation_y(-j.look.bearing()) * (to - j.player.feet).with_y(0.);
    (v.xz() * 2.).clamp_length_max(1.)
}
fn go(j: &mut Journey, to: Vec3) {
    for _ in 0..1500 {
        if j.player.feet.xz().distance(to.xz()) < 0.12 {
            return;
        }
        let dir = way(j, to);
        tick(j, dir, false);
    }
    panic!("She never comes from {} to {to}", j.player.feet);
}
fn through(j: &mut Journey) {
    let was = j.passage.glade();
    let goal = if was { DOOR } else { GATE };
    for _ in 0..900 {
        let dir = way(j, goal);
        tick(j, dir, false);
        if j.passing().is_some() {
            break;
        }
    }
    assert!(j.passing().is_some(), "No way in at {}", j.player.feet);
    while let Some(age) = j.passing() {
        let expected = if was ^ (age >= CUT) {
            crate::location::Place::Glade
        } else {
            crate::location::Place::Island
        };
        assert_eq!(j.location().place, expected);
        assert_eq!(j.location().transit, crate::location::Transit::Blossom);
        assert_eq!(j.passing_view().is_some(), age < CUT);
        let (focus, eye) = j.passing_view().unwrap_or_else(|| {
            if j.passage.glade() {
                j.glade_view(j.player.feet)
            } else {
                j.climb_camera(j.player.feet)
            }
        });
        assert!(focus.is_finite() && eye.is_finite());
        tick(j, Vec2::NEG_Y, false);
    }
    assert_eq!((j.passage.glade(), j.passage.island()), (!was, was));
}
fn rest(j: &mut Journey, ticks: usize) {
    for _ in 0..ticks {
        tick(j, Vec2::ZERO, false);
    }
}

#[test]
fn both_ways_work_again_and_again() {
    let mut j = in_the_nest();
    j.passage.bear = true;
    for _ in 0..10 {
        through(&mut j);
        assert!(j.player.grounded && j.player.feet.y < 0.02);
        assert!((1.2..2.0).contains(&j.player.feet.xz().distance(DOOR.xz())));
        // The stick is still held, and that does not lead back at once.
        for _ in 0..200 {
            tick(&mut j, Vec2::NEG_Y, false);
            assert!(j.passing().is_none() && j.passage.glade());
        }
        rest(&mut j, 3);
        go(&mut j, by(-2.4, 0., 2.6));
        through(&mut j);
        assert_eq!(j.climb.on, Some(TOP));
        assert!(j.player.feet.distance(perch(TOP).at) < 1.5 && j.player.grounded);
        for _ in 0..200 {
            tick(&mut j, Vec2::NEG_Y, false);
            assert!(j.passing().is_none() && j.passage.island());
        }
        rest(&mut j, 3);
        assert!(j.heart.companion.distance(j.player.feet) < 2.2);
    }
}

#[test]
fn a_closed_bud_is_no_way() {
    let mut j = in_the_nest();
    j.passage.gate = false;
    for _ in 0..900 {
        let dir = way(&j, GATE);
        tick(&mut j, dir, false);
        assert!(j.passing().is_none() && !j.passage.glade());
    }
}

#[test]
fn nobody_walks_or_jumps_into_the_bear() {
    let deep = |p: Vec3| {
        BODIES
            .iter()
            .map(|b| ((p - b.0) / b.1).length())
            .fold(f32::MAX, f32::min)
    };
    for n in 0..24 {
        let a = n as f32 * TAU / 24.;
        let start = around(by(a.sin() * 5.2, 0.01, a.cos() * 5.2));
        let mut j = on_the_clearing(start);
        j.passage.bear = true;
        for k in 0..900 {
            if j.passing().is_some() {
                break;
            }
            let dir = way(&j, HILL);
            tick(&mut j, dir, k % 55 == 10);
            assert!(
                deep(j.player.feet) > 0.93,
                "{n} {k}: {} {}",
                j.player.feet,
                deep(j.player.feet)
            );
            assert!(deep(j.heart.companion) > 0.9, "{n} {k}: Ina");
            assert!((j.player.feet - CENTER).xz().length() < WALK + 0.01);
            assert!((0. ..4.5).contains(&j.player.feet.y), "{}", j.player.feet);
        }
        // Whoever has landed on the moss slides down softly.
        for _ in 0..400 {
            tick(&mut j, Vec2::ZERO, false);
        }
        if j.passage.glade() {
            assert!(
                j.player.grounded && j.player.feet.y < 0.02,
                "{n}: {}",
                j.player.feet
            );
        }
    }
}

#[test]
fn everything_on_the_clearing_can_be_reached() {
    let mut j = on_the_clearing(by(0., 0.01, 4.));
    j.passage.bear = true;
    // Once around the hill
    for n in 0..=16 {
        let a = n as f32 * TAU / 16.;
        let p = around(by(a.sin() * 4.6, 0.01, a.cos() * 4.1));
        if p.distance(DOOR) > 2.2 {
            go(&mut j, p);
        }
    }
    for i in 0..FLOWERS {
        let f = flower(i);
        assert!(f.at.xz().distance(CENTER.xz()) < WALK, "flower {i}");
        assert!(
            f.at.xz().distance(DOOR.xz()) > 1.6,
            "flower {i} at the gate"
        );
        for k in 0..i {
            let far = f.at.distance(flower(k).at);
            assert!(far > 2., "flowers {i} and {k}: {far}");
        }
    }
}

#[test]
fn the_hill_has_the_shape_of_the_model() {
    let model: serde_json::Value =
        serde_json::from_str(include_str!("../../art/spatial/generated/glade.json")).unwrap();
    let vector = |value: &serde_json::Value| {
        Vec3::from_array(serde_json::from_value(value.clone()).unwrap())
    };
    assert_eq!(model["proxies"].as_array().unwrap().len(), BODIES.len());
    for (i, (at, radii)) in BODIES.iter().enumerate() {
        let proxy = &model["proxies"][i];
        assert!((*at - CENTER).distance(vector(&proxy["center"])) < 0.00001);
        assert_eq!(*radii, vector(&proxy["radii"]));
    }
    assert!((HILL - CENTER).distance(vec3(-0.2, 0., -0.9)) < 0.001);
    assert!((DOOR - CENTER).distance(vec3(-4.7, 0., -3.6)) < 0.001);
    assert!((DOOR_YAW - 4.7_f32.atan2(3.6)).abs() < 0.01);
    assert!((HEAD - HILL).distance(vec3(1.75, 0.46, 1.30)) < 0.001);
}

#[test]
fn he_breathes_calmly_and_never_wakes() {
    let mut j = on_the_clearing(by(0.4, 0.01, 3.4));
    let (mut low, mut high, mut last) = (9_f32, -9_f32, j.breath(0.));
    for n in 0..9000 {
        if n % 130 == 0 {
            j.wave(n % 260 == 0);
        }
        tick(&mut j, Vec2::ZERO, false);
        let full = j.breath(0.);
        // Soft at every moment, whatever they do
        assert!((full - last).abs() < 0.035, "{n}: {last} to {full}");
        last = full;
        low = low.min(full);
        high = high.max(full);
        let head = j.bear_head(0.);
        assert!(head.translation.distance(HEAD) < 0.13);
    }
    assert!(low > -0.05 && low < 0.1 && high > 0.95 && high < 2.4);
    // One breath takes between five and six seconds.
    assert!((500. ..620.).contains(&BREATH));
}

#[test]
fn the_scene_plays_once_and_ends_where_it_should() {
    for n in 0..12 {
        let a = n as f32 * TAU / 12. + 0.2;
        let start = around(by(a.sin() * 5.4, 0.01, a.cos() * 5.4));
        let mut j = on_the_clearing(start);
        j.clearing.came = j.tick - 300;
        for _ in 0..900 {
            let dir = way(&j, HILL);
            tick(&mut j, dir, false);
            if j.listening().is_some() || j.passing().is_some() {
                break;
            }
        }
        if j.passing().is_some() {
            continue;
        }
        assert!(j.listening().is_some(), "{n}: nothing at {}", j.player.feet);
        assert!(j.leaf(0, 0.).is_some() && j.bare(0.) == 0.);
        let mut words = vec![];
        while let Some(t) = j.listening() {
            if let Some(w) = j.spoken()
                && words.last() != Some(&w)
            {
                words.push(w);
            }
            if t > 560 {
                assert!(
                    j.player.feet.distance(MARK) < 0.15,
                    "{n} {t}: {}",
                    j.player.feet
                );
            }
            tick(&mut j, Vec2::X, true);
        }
        assert_eq!(
            words,
            [(Who::Ina, Line::HillBreathes), (Who::Leonie, Line::Hush)]
        );
        assert!(j.passage.bear && j.player.grounded);
        assert!((0..LEAF_COUNT).all(|i| j.leaf(i, 0.).is_none()));
        assert_eq!(j.bare(0.), 1.);
        for _ in 0..600 {
            let dir = way(&j, HILL);
            tick(&mut j, dir, false);
            assert!(j.listening().is_none());
        }
        // The next visit begins without leaves on his face.
        j.stage_glade(start);
        assert!(j.leaf(3, 0.).is_none() && j.bare(0.) == 1.);
    }
}

#[test]
fn words_stay_long_enough_and_do_not_overlap() {
    for (from, to, who, line) in WORDS {
        assert_eq!(line.speaker(), who.name());
        assert!(to - from >= 60 * line.text().split(' ').count() as u64);
        assert!(to < LENGTH);
    }
    assert!(WORDS[0].1 < WORDS[1].0);
    const { assert!(BARE > WORDS[0].0 && BARE < WORDS[1].0) }
}

#[test]
fn flowers_answer_the_wave_and_stay_awake() {
    let mut j = on_the_clearing(by(4.2, 0.01, 1.));
    j.passage.bear = true;
    assert_eq!(j.bloomed(), 0);
    j.wave(false);
    let mut rung = vec![];
    for _ in 0..170 {
        tick(&mut j, Vec2::ZERO, false);
        rung.extend((0..FLOWERS).filter(|&i| j.rings(i)));
    }
    assert!(!rung.is_empty() && rung.len() < FLOWERS, "{rung:?}");
    assert_eq!(j.bloomed(), rung.len());
    let first = rung[0];
    rest(&mut j, 200);
    assert_eq!(j.flower_open(first, 0.), 1.);
    // Everywhere on the clearing a wave wakes somebody, until all are awake.
    let mut notes = 0;
    for i in 0..FLOWERS {
        let p = flower(i).at;
        let near = around(CENTER + (p - CENTER) * 0.72);
        put(&mut j, near.with_y(0.01));
        j.wave(false);
        for _ in 0..170 {
            tick(&mut j, Vec2::ZERO, false);
            notes += (0..FLOWERS).filter(|&i| j.rings(i)).count();
        }
        assert!(j.flower_open(i, 0.) > 0., "flower {i}");
    }
    assert!(notes >= FLOWERS && j.bloomed() == FLOWERS);
    assert!(j.chorus(0.).is_some());
    assert_eq!(j.glade_title(), Some(Line::AllAwake));
    // They sleep again on the next visit.
    j.stage_glade(by(0., 0.01, 4.));
    assert_eq!((j.bloomed(), j.chorus(0.)), (0, None));
}

#[test]
fn a_big_wave_reaches_further() {
    let count = |big| {
        let mut j = on_the_clearing(by(0., 0.01, 2.6));
        j.passage.bear = true;
        j.wave(big);
        rest(&mut j, 200);
        j.bloomed()
    };
    assert!(count(true) > count(false));
}

#[test]
fn the_wood_has_its_own_rules() {
    let mut j = on_the_clearing(by(0., 0.01, 4.));
    assert!(j.outside() && j.away() && !j.at_tree() && !j.in_tunnel());
    assert!(!j.enchanted() && !j.at_playground() && !j.acting());
    assert_eq!(j.garden_hint(), None);
    // Ina is always there for a hug, and no game begins here.
    assert_eq!(j.interaction(), Some(Interaction::Hug));
    assert!(j.pastimes().iter().flatten().next().is_none());
    assert_eq!(j.glade_title(), Some(Line::WhatHill));
    j.passage.bear = true;
    assert_eq!(j.glade_title(), Some(Line::WakeFlowers));
    // Far away from the island and the garden
    const { assert!(CENTER.x - TREE.x > 60. && CENTER.x - LAND.x > 60.) }
}

#[test]
fn views_stay_out_of_the_trees_and_the_hill() {
    let mut j = on_the_clearing(by(0., 0.01, 4.));
    j.passage.bear = true;
    for n in 0..16 {
        let a = n as f32 * TAU / 16.;
        for far in [2.8, 4.4, 6.2] {
            let feet = around(by(a.sin() * far, 0.01, a.cos() * far));
            put(&mut j, feet);
            let (focus, offset) = j.glade_view(feet);
            for turn in 0..24 {
                j.turn_view(turn as f32 * TAU / 24. - TAU / 2., 0.);
                let (at, arm) = j.orbit(feet, focus, offset);
                let eye = at + arm;
                let q = eye - CENTER;
                assert!(eye.y > 0.4, "{feet} {turn}: {eye}");
                assert!(q.z > 6. || q.xz().length() < 9., "{feet} {turn}: {eye}");
            }
        }
    }
}
#[test]
fn the_gate_can_be_reached_from_everywhere_in_the_nest() {
    let nest = perch(TOP);
    for n in 0..24 {
        for share in [0.3, 0.65, 0.95] {
            let a = n as f32 * TAU / 24.;
            let mut j = in_the_nest();
            j.passage.bear = true;
            let from = nest.at + vec3(a.sin(), 0., a.cos()) * nest.size * share;
            put(&mut j, crate::gate::around(from + Vec3::Y * 0.01));
            let mut ticks = 0;
            while j.passing().is_none() {
                let dir = way(&j, GATE);
                tick(&mut j, dir, false);
                ticks += 1;
                assert!(ticks < 160, "{n} {share}: {}", j.player.feet);
            }
        }
    }
}

#[test]
fn a_hug_is_seen_from_everywhere() {
    let mut j = on_the_clearing(by(0., 0.01, 4.));
    j.passage.bear = true;
    j.goal = Goal::Hug;
    let mut turned = 0;
    for n in 0..48 {
        let a = n as f32 * TAU / 48.;
        for far in [2., 3.4, 4.6, 6.2] {
            let feet = around(by(a.sin() * far, 0.01, a.cos() * far));
            put(&mut j, (0..60).fold(feet, |p, _| around(p)));
            j.steer(Vec2::ZERO, Vec2::ZERO, false, DT);
            let base = j.look.bearing();
            turned += usize::from(base != 0.);
            let middle = j.player.feet + Vec3::Y * 0.74;
            let (at, arm) = j.orbit(j.player.feet, middle, vec3(0., 0.85, 3.62));
            for k in 3..=10 {
                let p = at + arm * k as f32 * 0.1;
                assert!(
                    BODIES.iter().all(|b| outwards(p, *b, 0.2).is_none()),
                    "{}: {base}",
                    j.player.feet
                );
            }
        }
    }
    assert!(turned > 20);
    j.goal = Goal::Follow;
    j.steer(Vec2::ZERO, Vec2::ZERO, false, DT);
    assert_eq!(j.look.bearing(), 0.);
}

#[test]
fn flower_response_matches_wave_front_including_padded_edge() {
    for (big, reach) in [(false, 3.), (true, 5.5)] {
        for (distance, expected) in [(reach * 0.5, 77), (reach + 0.25, 155)] {
            let mut j = on_the_clearing(flower(0).at + Vec3::X * distance);
            j.passage.bear = true;
            j.wave(big);
            j.tick += expected - 1;
            assert!(!j.rings(0));
            j.tick += 1;
            assert!(j.rings(0));
            j.tick += 1;
            assert!(!j.rings(0));
        }
    }
}
