use super::*;
use crate::{
    garden,
    movement::{BED, EXIT, TENT},
    voice::Line,
};

const RUG: Vec3 = vec3(0.3, 0.01, 0.6);

fn pass(j: &mut Journey, ticks: u64) {
    for _ in 0..ticks {
        j.pass_owl_tick();
    }
}
/// The two come in from the garden.
fn return_home(j: &mut Journey) {
    j.player.feet = garden::GATE.with_y(0.01);
    pass(j, 1);
    j.interact(Interaction::Return);
    assert!(j.in_bedroom() && !j.outside());
}
fn seat(j: &Journey) -> Option<usize> {
    match j.owl.state {
        State::Sitting { perch, .. } => Some(perch),
        _ => None,
    }
}
fn wait_until_seated(j: &mut Journey) -> usize {
    for _ in 0..1200 {
        if let Some(perch) = seat(j) {
            return perch;
        }
        pass(j, 1);
    }
    panic!("still {:?}", j.owl.state);
}

#[test]
fn before_ina_wakes_the_owl_is_a_picture_like_all_the_others() {
    let mut j = Journey::default();
    for t in 0..3000 {
        if t % 500 == 0 {
            j.call_owl();
        }
        j.tick += 1;
        j.live_owl();
        assert!(j.bird(0.).is_none() && !j.owl_waits());
        assert_eq!(
            (j.paper_blink(0.), j.paper_glow(0.), j.glance()),
            (0., 0., 0.)
        );
        assert!(j.owl_words().is_none() && j.owl_noise().is_none());
    }
}

#[test]
fn on_the_way_back_it_blinks_and_ina_sees_it() {
    let mut j = Journey::checkpoint(true);
    return_home(&mut j);
    let (mut blinks, mut shut, mut told) = (0, false, 0);
    for t in 0..700 {
        pass(&mut j, 1);
        let now = j.paper_blink(0.) > 0.9;
        blinks += u32::from(now && !shut);
        shut = now;
        if now {
            assert!(j.glance() > 0.99, "nobody sees it at {t}");
        }
        if let Some(line) = j.owl_words() {
            assert_eq!(line, Line::OwlBlinked);
            assert!(blinks == 2 && !j.owl_waits());
            told += 1;
        }
        // Nothing holds her back, not even now.
        assert!(!j.on_stage() && j.led().is_none() && j.bird(0.).is_none());
    }
    assert_eq!((blinks, told), (2, Line::OwlBlinked.lasts()));
    assert!(j.owl_waits() && j.garden_hint() == Some(Line::WakeOwl));
    assert_eq!(j.glance(), 0.);
    // Doors and ladders still say what they are for.
    j.player.feet = EXIT + Vec3::Z * 0.8;
    assert_eq!(j.interaction(), Some(Interaction::Leave));
    assert!(!j.owl_waits());
}

#[test]
fn the_first_wave_lets_it_out_once_and_the_camera_goes_along() {
    let mut j = Journey::checkpoint(true);
    return_home(&mut j);
    j.player.feet = RUG;
    pass(&mut j, 30);
    // Nobody has to wait for the words.
    j.wave(false);
    let mut before: Option<Vec3> = None;
    let (mut scene, mut hoots, mut heard) = (0, 0, Vec::new());
    for _ in 0..1000 {
        pass(&mut j, 1);
        if j.owl_scene().is_some() {
            scene += 1;
            assert!(j.on_stage() && j.interaction().is_none());
            assert_eq!(j.led(), Some(Vec2::ZERO));
            assert!(j.player.feet.distance(RUG) < 0.01);
        }
        hoots += u32::from(j.owl.hoot == Some(j.tick));
        if let Some((noise, _)) = j.owl_noise()
            && !heard.contains(&noise)
        {
            heard.push(noise);
        }
        let Some(bird) = j.bird(0.) else {
            assert!(before.is_none(), "it cannot vanish again");
            continue;
        };
        let at = bird.place.translation;
        if let Some(before) = before {
            assert!(before.distance(at) < 0.11, "jumps from {before} to {at}");
        } else {
            assert!(at.distance(TWIG) < 0.08, "it begins on the paper");
        }
        before = Some(at);
    }
    assert!(
        (500..850).contains(&scene),
        "{scene} ticks without a hand on the stick"
    );
    assert_eq!(hoots, 2);
    assert_eq!(heard, [Heard::Paper, Heard::Wing, Heard::Hoot, Heard::Feet]);
    assert!(!j.on_stage() && seat(&j).is_some());
    // The way into the garden is as free as before.
    j.player.feet = EXIT + Vec3::Z * 0.8;
    assert_eq!(j.interaction(), Some(Interaction::Leave));
}

#[test]
fn in_the_garden_it_is_a_picture_again_and_the_next_visit_wakes_it_anew() {
    let mut j = Journey::checkpoint(true);
    j.stage_owl(RUG, 40, 900);
    assert!(j.owl.known && seat(&j).is_some());
    for visit in 0..3 {
        j.player.feet = EXIT + Vec3::Z;
        j.interact(Interaction::Leave);
        pass(&mut j, 5);
        assert!(j.outside() && j.bird(0.).is_none() && j.owl.state == State::Paper);
        return_home(&mut j);
        j.player.feet = RUG;
        pass(&mut j, 700);
        assert!(j.bird(0.).is_none() && !j.owl_waits() && j.owl_words().is_none());
        assert_eq!(j.glance(), 0., "visit {visit}");
        j.wave(false);
        // From now on it flies while she plays on.
        for _ in 0..900 {
            pass(&mut j, 1);
            assert!(!j.on_stage());
        }
        assert!(seat(&j).is_some());
    }
}

#[test]
fn a_wave_in_the_den_or_in_the_air_waits_for_a_free_view() {
    let mut j = Journey::checkpoint(true);
    return_home(&mut j);
    j.player.feet = vec3(crate::movement::DEN, 0.01, -3.);
    assert!(j.crawling());
    pass(&mut j, 1);
    j.wave(false);
    pass(&mut j, 200);
    assert!(j.bird(0.).is_none() && !j.on_stage());
    j.player.feet = RUG;
    j.player.grounded = false;
    pass(&mut j, 20);
    assert!(!j.on_stage());
    j.player.grounded = true;
    pass(&mut j, 2);
    assert!(j.on_stage());
}

#[test]
fn every_wave_calls_it_closer_and_nobody_is_ever_in_its_way() {
    let mut j = Journey::checkpoint(true);
    let places = [
        RUG,
        vec3(5.4, 0.01, 1.9),
        vec3(5.7, 0.01, -1.2),
        vec3(-4.4, 0.01, 1.2),
        vec3(-3.3, BED + 0.01, -2.2),
        vec3(-2.4, BED + 0.01, -3.7),
        vec3(-5.2, BED + 0.01, -3.8),
        TENT.with_y(0.01),
    ];
    j.stage_owl(RUG, 40, 900);
    for feet in places {
        j.player.feet = feet;
        pass(&mut j, 2);
        let first = wait_until_seated(&mut j);
        j.wave(false);
        pass(&mut j, 2);
        let next = wait_until_seated(&mut j);
        assert_ne!(first, next, "at {feet}");
        pass(&mut j, 700);
        let perch = PERCHES[wait_until_seated(&mut j)];
        let way = feet - perch.at;
        assert!(
            way.xz().length() > 0.95 || way.y < -1.75,
            "too close at {feet}"
        );
        assert!(way.length() < 6.5, "far away at {feet}");
        assert!(j.shows(perch.at), "out of the picture at {feet}");
        // On the bed she does not hide it.
        assert!(
            !perch.bed || feet.y < 1. || way.x.abs() > 1.,
            "hidden at {feet}"
        );
    }
}

#[test]
fn it_makes_room_at_once_when_somebody_climbs_up_to_it() {
    let mut j = Journey::checkpoint(true);
    j.stage_owl(vec3(0.35, 0.01, -2.6), 40, 900);
    let perch = seat(&j).unwrap();
    assert_eq!(perch, 0, "the front rail of the bed is the nearest");
    j.player.feet = (PERCHES[0].at - Vec3::Z * 0.6).with_y(BED + 0.01);
    pass(&mut j, 2);
    assert!(matches!(j.owl.state, State::Flying { .. }));
    assert_ne!(wait_until_seated(&mut j), perch);
}

#[test]
fn it_flies_around_the_tent_and_over_all_heads() {
    let mut from: Vec<(Vec3, bool)> = PERCHES.iter().map(|p| (p.at, false)).collect();
    from.push((waking(OFF as f32).place.translation, true));
    for (start, round) in from {
        for to in PERCHES {
            if to.at == start {
                continue;
            }
            let points = way(start, to.at, round);
            for i in 0..=200 {
                let p = curve(&points, i as f32 / 200.);
                let name = format!("{start} to {} at {p}", to.at);
                assert!(
                    (-6.2..7.1).contains(&p.x) && (-4.3..3.).contains(&p.z),
                    "{name}"
                );
                assert!((0.02..4.6).contains(&p.y), "{name}");
                assert!(!in_tent(p), "{name}: tent");
                // Leonie with her hat, wherever she stands on the floor
                let ends = p.xz().distance(start.xz()).min(p.xz().distance(to.at.xz()));
                assert!(p.y > 1.75 || ends < 1.2, "{name}: head");
            }
        }
    }
}

#[test]
fn alone_it_falls_asleep_and_a_friend_wakes_it_gently() {
    let mut j = Journey::checkpoint(true);
    j.stage_owl(RUG, 40, 900);
    pass(&mut j, 3200);
    assert!(j.bird(0.).unwrap().shut > 0.99);
    let mut last = 1.;
    j.wave(false);
    pass(&mut j, 60);
    assert!(j.bird(0.).unwrap().shut < 0.1);
    pass(&mut j, 4200);
    assert_eq!(j.bird(0.).unwrap().shut, 1.);
    let perch = PERCHES[seat(&j).unwrap()].at;
    j.player.feet = (perch + vec3(1.3, 0., 1.3)).with_y(0.01);
    j.player.speed = 2.;
    for _ in 0..80 {
        pass(&mut j, 1);
        let shut = j.bird(0.).unwrap().shut;
        assert!((last - shut).abs() < 0.1, "it does not start up");
        last = shut;
    }
    assert!(last < 0.05);
}

#[test]
fn it_looks_at_leonie_and_never_right_through_itself() {
    let mut j = Journey::checkpoint(true);
    j.stage_owl(RUG, 40, 900);
    let mut faces = std::collections::HashSet::new();
    for t in 0..4000 {
        j.owl.stir = j.tick;
        pass(&mut j, 1);
        let bird = j.bird(0.).unwrap();
        let (yaw, ..) = bird.head.to_euler(EulerRot::YXZ);
        assert!(yaw.abs() < 2.2, "{yaw} at {t}");
        assert!((0. ..=1.).contains(&bird.wings), "{} at {t}", bird.wings);
        faces.insert((bird.wings * 4.) as i32);
    }
    assert!(faces.len() > 2, "it only ever sits there");
}

#[test]
fn it_sits_where_the_camera_shows_it() {
    let mut j = Journey::checkpoint(true);
    j.goal = Goal::Follow;
    let (mut all, mut seen, mut waved) = (0, 0, 0);
    for x in -11..=11 {
        for z in -6..=12 {
            j.player.feet = vec3(x as f32 * 0.5, 0.01, z as f32 * 0.5);
            j.player.previous = j.player.feet;
            j.heart.companion = j.player.feet + vec3(0.88, 0.58, 0.);
            if j.crawling() || j.in_home() {
                continue;
            }
            let best = j.nicest(None).unwrap();
            seen += u32::from(j.shows(PERCHES[best].at));
            let next = j.nicest(Some(best)).unwrap();
            all += 1;
            waved += u32::from(j.shows(PERCHES[next].at));
        }
    }
    // Only right beside the ladder there is nothing but the bed in the picture.
    assert!(seen * 100 > all * 97, "{seen} of {all}");
    assert!(waved * 100 > all * 90, "after a wave {waved} of {all}");
}

#[test]
fn on_the_rug_it_makes_room_for_toys_and_blocks() {
    let mut j = Journey::checkpoint(true);
    j.stage_owl(vec3(0.35, 0.01, -2.6), 40, 900);
    assert_eq!(seat(&j), Some(0));
    // It comes down to her.
    j.wave(false);
    pass(&mut j, 2);
    assert_eq!(wait_until_seated(&mut j), 5);
    let spot = PERCHES[5].at.xz();
    let cell = (spot / crate::bricks::U).floor().as_ivec2();
    j.bricks
        .town(&[(crate::bricks::Kind::Cube, cell.x, cell.y, 0)]);
    assert!(j.bricks.blocks(spot, 0.42));
    pass(&mut j, 2);
    assert_ne!(wait_until_seated(&mut j), 5);
}
