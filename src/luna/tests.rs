use super::*;
use crate::{
    climb::{STEPS, perch},
    portal::{BACK, CENTER, LAND},
};

/// The tree has just bloomed, Leonie stands on the grass.
fn bloomed(at: Vec3) -> Journey {
    let mut j = Journey::checkpoint(true);
    j.passage.route = crate::location::Route::Island;
    j.passage.bloomed = true;
    j.player.feet = at;
    j.player.previous = at;
    j.heart.companion = at + vec3(0.88, 0.58, 0.08);
    j.stage_meeting(0);
    j
}
/// The order of movement::simulate and companion
fn tick(j: &mut Journey) {
    j.player.previous = j.player.feet;
    j.tick += 1;
    j.try_meeting();
    match j.meeting() {
        Some(t) => j.direct(t),
        None => j.visit_luna(),
    }
    j.follow();
}
fn after() -> Journey {
    let mut j = bloomed(LAND);
    while j.meeting().is_some() {
        tick(&mut j);
    }
    j
}
fn from_trunk(p: Vec3) -> f32 {
    (p - TREE).xz().length()
}

#[test]
fn the_scene_is_short_and_every_sentence_can_be_read() {
    const { assert!(LENGTH <= 2500) };
    let mut end = 0;
    for (i, (from, to, who, line)) in WORDS.into_iter().enumerate() {
        let words = line.text();
        assert_eq!(line.speaker(), who.name());
        assert!(from >= end && to < LENGTH, "{words}");
        // With the voices switched off a child has to read them.
        let count = words.split(' ').count() as u64;
        let shown = WORDS.get(i + 1).map_or(to, |next| next.0) - from;
        assert!(shown >= count * 40, "{words}: {shown}");
        end = to;
    }
    assert!(!WORDS.iter().any(|w| w.3.text().len() > 60));
}

#[test]
fn it_waits_for_the_bloom_the_grass_and_free_arms_and_comes_only_once() {
    let mut j = Journey::checkpoint(true);
    j.passage.route = crate::location::Route::Island;
    // A profile whose tree bloomed long ago: nothing until the next heart wave.
    j.passage.bloomed = true;
    j.player.feet = CENTER;
    j.player.grounded = true;
    for _ in 0..600 {
        tick(&mut j);
    }
    assert!(j.meeting().is_none() && !j.blossom_gone());
    j.wave(false);
    let wave = j.tick;
    j.player.grounded = false;
    while j.tick < wave + 2 * WAIT {
        tick(&mut j);
    }
    assert!(j.meeting().is_none(), "She was in the air");
    j.player.grounded = true;
    j.goal = Goal::Hug;
    tick(&mut j);
    assert!(j.meeting().is_none(), "They cuddled");
    j.goal = Goal::Follow;
    tick(&mut j);
    assert_eq!(j.meeting(), Some(0));
    assert!(j.on_stage() && j.interaction().is_none() && j.led() == Some(Vec2::ZERO));
    let mut told = Vec::new();
    while let Some(t) = j.meeting() {
        assert!(!j.passage.luna, "{t}");
        if let Some((_, words)) = j.meeting_words()
            && told.last() != Some(&words)
        {
            told.push(words);
        }
        tick(&mut j);
    }
    assert_eq!(told, WORDS.map(|w| w.3));
    assert!(j.passage.luna && j.blossom_gone());
    for _ in 0..3 {
        j.wave(false);
        for _ in 0..2 * WAIT {
            tick(&mut j);
            assert!(j.meeting().is_none());
        }
    }
}

#[test]
fn leonie_walks_to_her_place_from_anywhere_and_never_through_the_trunk() {
    for ring in [1.05_f32, 1.6, 2.6, 4.2, 7.] {
        for i in 0..24 {
            let a = i as f32 * TAU / 24.;
            let start = island_floor(TREE + vec3(a.sin(), 0., a.cos()) * ring).with_y(0.01);
            let mut j = bloomed(start);
            let mut arrived = None;
            for t in 0..PLUCK {
                tick(&mut j);
                let step = j.player.feet.distance(j.player.previous);
                assert!(step < 0.05 && j.player.feet.y < 0.02, "{start}: {step}");
                assert!(
                    from_trunk(j.player.feet) > 1.03,
                    "{start}: {}",
                    j.player.feet
                );
                if arrived.is_none() && j.player.feet.distance(MARK) < 0.05 {
                    arrived = Some(t);
                }
            }
            assert!(arrived.is_some_and(|t| t < 300), "{start}: {arrived:?}");
        }
    }
}

#[test]
fn nobody_jumps_from_place_to_place_or_walks_through_the_tree() {
    let grow = |a: Option<Vec3>, b: Option<Vec3>, most: f32, t: f32, who: &str| {
        if let (Some(a), Some(b)) = (a, b) {
            assert!(a.distance(b) < most, "{who} at {t}: {a} to {b}");
        }
        // Everybody comes and goes behind the trunk.
        if a.is_some() != b.is_some() {
            let p = a.or(b).unwrap();
            assert!(p.with_y(0.).distance(HIDE) < 0.35, "{who} at {t}: {p}");
        }
    };
    for t in 0..LENGTH {
        let (t, u) = (t as f32, t as f32 + 1.);
        let at = |p: Option<Pose>| p.map(|p| p.at);
        let place = |p: Option<Transform>| p.map(|p| p.translation);
        grow(at(fussel(t)), at(fussel(u)), 0.10, t, "Fussel");
        grow(at(professor(t)), at(professor(u)), 0.08, t, "Luna");
        grow(place(wool(t)), place(wool(u)), 0.10, t, "Wool");
        if t > PLUCK as f32 {
            let blossom = |t| stolen(t).map(|p| p.translation.with_y(0.));
            if let (Some(a), Some(b)) = (blossom(t), blossom(u)) {
                assert!(a.distance(b) < 0.12, "Blossom at {t}");
            }
        }
        for (pose, who) in [(fussel(t), "Fussel"), (professor(t), "Luna")] {
            let Some(p) = pose else { continue };
            assert!(
                p.at.is_finite() && p.at.y >= -0.001,
                "{who} at {t}: {}",
                p.at
            );
            assert!(from_trunk(p.at) > 1.1, "{who} at {t}: {}", p.at);
            assert!((0.7..1.3).contains(&p.tall) && p.nod.abs() < 0.5, "{t}");
            // Fussel is shy and Luna polite.
            assert!(p.at.distance(MARK) > 1.4, "{who} at {t}");
        }
    }
    let end = professor(LENGTH as f32).unwrap();
    let j = after();
    let home = j.professor(0.).unwrap();
    assert!(end.at.distance(home.at) < 0.02 && from_trunk(HOME) > 1.3);
    let ball = j.wool(0.).unwrap().translation;
    assert!(wool(LENGTH as f32).unwrap().translation.distance(ball) < 0.02);
}

#[test]
fn the_camera_moves_calmly_and_stays_outside_the_tree() {
    let j = Journey::checkpoint(true);
    let eye = |t: f32| {
        let (focus, offset) = j.meeting_camera(t);
        (focus, focus + offset)
    };
    for t in 0..LENGTH {
        let (a, b) = (eye(t as f32), eye(t as f32 + 1.));
        assert!(a.1.distance(b.1) < 0.20 && a.0.distance(b.0) < 0.12, "{t}");
        assert!(a.1.y > 0.4 && a.1.z - TREE.z > 3.5, "{t}: {}", a.1);
    }
}

#[test]
fn luna_opens_the_way_up_and_a_break_before_that_loses_nothing() {
    let mut j = bloomed(LAND);
    while j.meeting().is_some_and(|t| t < CALL - 1) {
        tick(&mut j);
        assert!(j.perches().is_empty());
    }
    // Whoever stops here sees the scene again after the next heart wave.
    assert!(!j.passage.luna && j.passage.bloomed);
    while j.meeting().is_some() {
        tick(&mut j);
    }
    assert_eq!(j.perches().len(), STEPS.len());
    assert!(j.garden_hint().is_none());
}

#[test]
fn luna_stays_at_the_tree_and_has_something_to_say() {
    let mut j = after();
    let near = HOME + vec3(1.1, 0.01, 1.2);
    let mut heard = Vec::new();
    for _ in 0..6 {
        j.player.feet = LAND;
        tick(&mut j);
        assert_eq!(j.spoken(), None);
        j.player.feet = near;
        tick(&mut j);
        heard.push(j.luna_says().unwrap());
    }
    assert_eq!(heard[0], LATER);
    assert!(TIPS.iter().all(|tip| heard.contains(tip)));
    assert_eq!(heard[0..3], heard[3..6]);
    assert_eq!(j.spoken().unwrap().0, Who::Luna);
    // Those who have been in the nest need no tips.
    j.climb.best = TOP + 1;
    assert_eq!(j.luna_says(), Some(LATER));
    j.goal = Goal::Hug;
    assert_eq!(j.luna_says(), None);
    j.goal = Goal::Follow;
    j.return_to_garden();
    tick(&mut j);
    assert!(j.luna_says().is_none() && j.professor(0.).is_none() && j.wool(0.).is_none());
}

#[test]
fn she_sits_beside_every_way() {
    for free in [LAND, BACK, MARK, perch(0).at] {
        assert!(free.xz().distance(HOME.xz()) > 1.2, "{free}");
        assert_eq!(around(free), free);
    }
    for i in 0..40 {
        let a = i as f32 * TAU / 40.;
        let mut p = HOME + vec3(a.sin() * 0.1, 0.01, a.cos() * 0.1);
        for _ in 0..30 {
            let next = island_floor(around(p));
            assert!(next.distance(p) < 0.08);
            p = next;
        }
        assert!(p.xz().distance(HOME.xz()) > 0.6, "{a}: {p}");
    }
}
