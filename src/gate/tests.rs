use super::*;
use crate::{
    climb::{STEPS, perch},
    luna::Who,
    movement::Interaction,
    portal::{CENTER, LAND},
};

fn put(j: &mut Journey, p: Vec3) {
    j.player.feet = p;
    j.player.previous = p;
    j.heart.companion = p + vec3(0.88, 0.58, 0.08);
}
fn in_the_nest() -> Journey {
    let mut j = Journey::checkpoint(true);
    j.tick = 2000;
    j.passage.route = crate::location::Route::Island;
    j.passage.bloomed = true;
    j.passage.luna = true;
    j.passage.home = true;
    j.lumies.saved = 1;
    put(&mut j, perch(TOP).at + Vec3::Y * 0.01);
    j.arrive(TOP);
    j
}
/// The order of movement::simulate and companion
fn tick(j: &mut Journey) {
    j.player.previous = j.player.feet;
    j.tick += 1;
    if j.rising() {
        j.rise();
    } else if let Some(t) = j.opening() {
        j.direct(t);
    } else if j.goal == Goal::Hug {
        if j.tick - j.hug_start >= 160 {
            j.goal = Goal::Follow;
        }
        j.try_gate();
    }
    j.follow();
}
fn hug(j: &mut Journey) {
    j.goal = Goal::Hug;
    j.hug_start = j.tick;
    for _ in 0..161 {
        tick(j);
    }
}
fn play_to_the_end(j: &mut Journey) {
    assert!(j.opening().is_some());
    while j.opening().is_some() {
        tick(j);
    }
}

#[test]
fn a_heart_wave_never_opens_the_gate() {
    let mut j = in_the_nest();
    for n in 0..30 {
        j.wave(n % 2 == 0);
        for _ in 0..90 + 40 * (n % 5) {
            tick(&mut j);
            assert!(!j.passage.gate && j.opening().is_none());
        }
    }
    // It glows, and that is not the wave of the whole tree.
    j.wave(false);
    for _ in 0..70 {
        tick(&mut j);
    }
    assert!(j.glimmer(0.) > 0.9);
    assert_eq!(j.passage.bloom_tick, None);
    for _ in 0..200 {
        tick(&mut j);
    }
    assert_eq!(j.glimmer(0.), 0.);
    assert_eq!(j.wood(0.), 0.);
}

#[test]
fn ina_explains_it_after_the_glow_and_only_up_there() {
    let mut j = in_the_nest();
    assert_eq!(j.sleepy(), None);
    j.wave(false);
    for _ in 0..SLEEPY.0 + 5 {
        assert_eq!(j.sleepy(), None);
        tick(&mut j);
        if j.tick >= 2000 + SLEEPY.0 {
            break;
        }
    }
    assert_eq!(j.sleepy(), Some(SLEEPY.2));
    assert_eq!(j.spoken(), Some((Who::Ina, SLEEPY.2)));
    assert!(j.says(Who::Ina));
    // Long enough to read, and another wave does not take it away.
    assert!(SLEEPY.1 - SLEEPY.0 >= SLEEPY.2.text().split(' ').count() as u64 * 40);
    j.wave(false);
    assert_eq!(j.sleepy(), Some(SLEEPY.2));
    j.climb.on = None;
    assert_eq!(j.sleepy(), None);
}

#[test]
fn a_hug_in_the_nest_always_opens_it() {
    // With and without a wave before, from any place in the nest
    for i in 0..12 {
        let mut j = in_the_nest();
        let a = i as f32 * TAU / 12.;
        put(
            &mut j,
            perch(TOP).at + vec3(a.sin() * 1.2, 0.01, a.cos() * 1.2),
        );
        if i % 3 == 1 {
            j.wave(false);
        }
        if i % 3 == 2 {
            for _ in 0..400 {
                tick(&mut j);
            }
        }
        hug(&mut j);
        play_to_the_end(&mut j);
        assert!(j.passage.gate && j.goal == Goal::Follow && j.player.grounded);
        assert!(
            j.player.feet.distance(perch(TOP).at) < 1.3,
            "{}",
            j.player.feet
        );
        assert_eq!((j.wood(0.), j.greening(0.)), (1., 1.));
        // Only once
        hug(&mut j);
        assert!(j.opening().is_none());
    }
}

#[test]
fn hugs_elsewhere_leave_it_asleep() {
    for place in [LAND, perch(0).at, perch(5).at, perch(8).at] {
        let mut j = in_the_nest();
        put(&mut j, place);
        j.climb.on = (0..STEPS.len()).find(|&i| perch(i).at == place);
        hug(&mut j);
        assert!(!j.passage.gate && j.opening().is_none(), "{place}");
    }
}

#[test]
fn the_title_can_be_read_and_everything_moves_smoothly() {
    let (from, to, words) = TITLE;
    assert!(to <= LENGTH && to - from >= words.text().split(' ').count() as u64 * 40);
    let mut j = in_the_nest();
    j.goal = Goal::Hug;
    j.hug_start = j.tick;
    let mut camera = None;
    let mut bud = j.bud_frame(0.);
    let mut petals = [0, 1, 2].map(|ring| j.petal(ring, 0, 0.));
    let mut titles = 0;
    for _ in 0..FELT + LENGTH + 700 {
        tick(&mut j);
        let next = j.bud_frame(0.);
        assert!(bud.translation.distance(next.translation) < 0.03);
        assert!(bud.rotation.angle_between(next.rotation) < 0.03);
        assert!((bud.scale - next.scale).length() < 0.02);
        bud = next;
        for (ring, was) in petals.iter_mut().enumerate() {
            let next = j.petal(ring, 0, 0.);
            assert!(was.rotation.angle_between(next.rotation) < 0.03);
            assert!(was.translation.distance(next.translation) < 0.02);
            *was = next;
        }
        if let Some(t) = j.opening() {
            let (focus, offset) = j.gate_camera(t as f32);
            if let Some((a, b)) = camera {
                let step = focus.distance(a) + offset.distance(b);
                assert!(step < 0.3, "{t}: {step}");
            }
            camera = Some((focus, offset));
            titles += usize::from(j.gate_title() == Some(words));
        }
    }
    assert_eq!(titles as u64, to - from);
    assert!(bud.translation.distance(GATE) < 0.01);
}

#[test]
fn the_blossom_blocks_the_way_until_there_is_one() {
    for x in -10..=10 {
        for z in -20..=4 {
            let p = GATE + vec3(x as f32 * 0.1, -0.6, z as f32 * 0.1);
            let q = around(p);
            assert!(q.z >= GATE.z + 0.43 || q.z < GATE.z - 0.8, "{p} {q}");
        }
    }
    assert_eq!(around(perch(TOP).at), perch(TOP).at);
    assert_eq!(around(CENTER), CENTER);
}

#[test]
fn the_wind_carries_them_up_only_when_the_gate_is_open() {
    let mut j = in_the_nest();
    j.climb = default();
    put(&mut j, WIND + Vec3::Y * 0.01);
    assert_ne!(j.interaction(), Some(Interaction::Wind));
    j.passage.gate = true;
    assert_eq!(j.interaction(), Some(Interaction::Wind));
    j.take_the_wind();
    assert!(j.rising());
    let mut was = j.player.feet;
    let mut ticks = 0;
    while j.rising() {
        tick(&mut j);
        ticks += 1;
        assert!(!j.rising() || crate::voice::Line::hint(&j).is_none());
        assert!(
            j.player.feet.distance(was) < 0.09,
            "{} at {ticks}",
            j.player.feet
        );
        // Never through a blossom of the way up
        for i in 0..TOP {
            let s = perch(i);
            let inside = (j.player.feet - s.at).xz().length() < s.size * 0.9
                && (s.at.y - 1.3..s.at.y + 0.05).contains(&j.player.feet.y);
            assert!(!inside, "Through blossom {i} at {}", j.player.feet);
        }
        was = j.player.feet;
    }
    assert!((300..400).contains(&ticks));
    assert_eq!(j.climb.on, Some(TOP));
    assert_eq!(j.climb.best, STEPS.len());
    assert!(j.player.grounded && !j.heart.glide);
    assert!(j.player.feet.distance(perch(TOP).at) < 0.3);
    assert_eq!(j.interaction(), Some(Interaction::Hug));
}

#[test]
fn the_place_of_the_wind_is_free() {
    assert!(WIND.distance(CENTER) + REACH < 5.85);
    for p in [
        crate::portal::BACK,
        crate::luna::HOME,
        crate::homes::NEST,
        perch(0).at.with_y(0.),
    ] {
        assert!(p.xz().distance(WIND.xz()) > REACH + 0.6, "{p}");
    }
}
