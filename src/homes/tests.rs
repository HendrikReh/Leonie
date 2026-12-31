use super::*;
use crate::{
    climb::{TOP, perch},
    lumies::TRIO,
    portal::LAND,
};

fn arrived(lumies: u8) -> Journey {
    let mut j = Journey::checkpoint(true);
    j.tick = 2000;
    j.passage.route = crate::location::Route::Island;
    j.passage.bloomed = true;
    j.passage.luna = true;
    j.lumies.saved = lumies;
    j.player.feet = LAND;
    j.player.previous = LAND;
    j.heart.companion = LAND + vec3(0.88, 0.58, 0.08);
    j
}
/// The order of movement::simulate and companion
fn tick(j: &mut Journey) {
    j.player.previous = j.player.feet;
    j.tick += 1;
    j.try_moving();
    if let Some(t) = j.moving() {
        j.direct(t);
    }
    j.follow();
    j.flutter();
}
fn reach_the_house(j: &mut Journey) {
    j.stage_house(0);
    assert_eq!(j.moving(), Some(0));
    while j.moving().is_some() {
        tick(j);
    }
}

#[test]
fn fips_moves_in_once_at_the_resting_place() {
    let mut j = arrived(1);
    for _ in 0..50 {
        tick(&mut j);
    }
    assert!(j.moving().is_none() && !j.passage.home, "Only up there");
    reach_the_house(&mut j);
    assert!(j.passage.home && j.lives(Lumie::Fips));
    for _ in 0..200 {
        tick(&mut j);
    }
    assert!(j.moving().is_none(), "It happens only once");
    let home = j.lodging(Lumie::Fips, 0.).unwrap();
    assert!(home.share == 1. && home.at.distance(HOUSE) < 1.2);
}

#[test]
fn nobody_moves_in_before_luna_has_sent_them_up_or_during_a_hug() {
    let mut j = arrived(1);
    j.passage.luna = false;
    j.stage_house(0);
    assert!(j.moving().is_none());
    j.passage.luna = true;
    j.goal = Goal::Hug;
    tick(&mut j);
    assert!(j.moving().is_none());
    j.goal = Goal::Follow;
    tick(&mut j);
    assert!(j.moving().is_some());
}

#[test]
fn empty_places_fill_up_when_the_others_are_rescued_later() {
    let mut j = arrived(1);
    reach_the_house(&mut j);
    for who in [Lumie::Blubbi, Lumie::Knoepfchen] {
        assert!(!j.lives(who) && j.lodging(who, 0.).is_none());
    }
    assert!(
        j.places() == 1. && j.door_ajar(0.) > 0.1,
        "There to be seen"
    );
    // Back in the garden they find Blubbi, on another day Knöpfchen.
    for (who, place) in [(Lumie::Blubbi, NEST), (Lumie::Knoepfchen, DOOR)] {
        j.return_to_garden();
        assert!(j.passage.home && !j.lives(Lumie::Fips), "He flies along");
        j.lumies.rescue(who, j.tick);
        j.passage.route = crate::location::Route::Island;
        j.passage.landed = Some(j.tick);
        j.player.feet = LAND;
        assert!(j.lodging(who, 0.).unwrap().share < 0.01);
        for _ in 0..400 {
            tick(&mut j);
        }
        assert!(j.lives(who));
        let at = j.lumie_position(who, 0.);
        assert!(at.distance(place) < 0.8, "{who:?} at {at}");
    }
    assert!(TRIO.into_iter().all(|who| j.lives(who)));
}

#[test]
fn everybody_flies_without_a_jump() {
    let mut j = arrived(7);
    // They have come up with her, and she is about to land.
    j.player.feet = perch(REST).at + Vec3::Y * 0.01;
    j.heart.companion = j.player.feet + vec3(0., 0.58, -0.88);
    for _ in 0..400 {
        tick(&mut j);
    }
    j.stage_house(0);
    let place = |j: &Journey| {
        TRIO.map(|who| match who {
            Lumie::Fips => j.fips_position(j.heart.companion + Vec3::Y * 0.5, 0.),
            who => j.lumie_position(who, 0.),
        })
    };
    let mut was = place(&j);
    for t in 0..LENGTH + 500 {
        tick(&mut j);
        let now = place(&j);
        for (a, b) in was.into_iter().zip(now) {
            assert!(a.distance(b) < 0.16, "{} at {t}: {a} {b}", a.distance(b));
        }
        was = now;
        assert!(j.player.feet.distance(perch(REST).at) < perch(REST).size);
    }
}

#[test]
fn the_sentence_can_be_read_and_leonie_stays_outside_the_house() {
    let (from, to, words) = WORDS;
    assert!(to < LENGTH && to - from >= words.text().split(' ').count() as u64 * 40);
    const { assert!(OFF < IN && IN < LENGTH) };
    let r = perch(REST).size;
    for i in 0..360 {
        let a = (i as f32).to_radians();
        let mut p = HOUSE + vec3(a.sin(), 0.05, a.cos()) * 0.2;
        for _ in 0..40 {
            p = around(p);
        }
        assert!((p - HOUSE).xz().length() > 0.65);
    }
    // There is enough room left on the blossom and in the nest.
    assert!((HOUSE - perch(REST).at).xz().length() - 0.66 > 0.5 * r);
    let nest = perch(TOP).at;
    assert_eq!(around(nest), nest);
    assert_eq!(around(LAND), LAND);
}
