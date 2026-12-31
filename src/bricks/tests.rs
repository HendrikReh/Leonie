use super::*;
use crate::play::CAT_HOME;

/// Open floor in the middle of the rug
const RUG: Vec3 = vec3(1.4, 0.01, 1.);

fn empty() -> Bricks {
    Bricks {
        places: [None; COUNT],
        ..default()
    }
}
fn first(b: &Bricks, kind: Kind) -> usize {
    (0..COUNT).find(|&i| b.waits(i, kind)).expect("left")
}
/// Sets a part by cell and height in half cubes, like the pictures do.
fn put(b: &mut Bricks, kind: Kind, x: i32, z: i32, turn: u8) -> Option<usize> {
    let i = first(b, kind);
    let place = b.settle(
        i,
        Place {
            x,
            z,
            y: 0.,
            turn,
            loose: false,
        },
    )?;
    b.carried = Some(i);
    b.preview = Some(place);
    assert!(b.set(default(), 1));
    Some(i)
}
fn standing(at: Vec3, yaw: f32, toys: &Friends) -> Around<'_> {
    Around {
        feet: at,
        yaw,
        cat: CAT_HOME,
        toys,
    }
}

#[test]
fn a_tower_grows_and_is_taken_apart_from_the_top() {
    let toys = Friends::default();
    let mut b = empty();
    let me = standing(RUG, 0., &toys);
    let mut tower = Vec::new();
    for storey in 0..5 {
        b.fetch();
        b.step(&me, false, true, storey);
        let i = b.carried.unwrap();
        assert!(b.set(default(), storey));
        assert_eq!(b.storey(i), storey as usize);
        tower.push(i);
    }
    // A sixth cube is out of her reach, the light shows a place beside the tower.
    b.fetch();
    b.step(&me, false, true, 9);
    assert!(!b.on_top());
    b.stow(default(), 9);
    while let Some(i) = tower.pop() {
        assert_eq!(b.within_reach(&me), Some(i));
        b.take(i);
        b.stow(default(), 10);
    }
    assert!(!b.any());
    assert_eq!(b.left(Cube), 8);
}

#[test]
fn parts_need_support_below_their_middle_or_at_both_ends() {
    let mut b = empty();
    put(&mut b, Cube, 2, 2, 0).unwrap();
    // A beam holds with its middle on the cube, but not with one end.
    let beam = first(&b, Beam);
    let at = |x, turn| Place {
        x,
        z: 2,
        y: 0.,
        turn,
        loose: false,
    };
    assert!(b.settle(beam, at(2, 0)).is_none());
    assert_eq!(b.settle(beam, at(1, 0)).unwrap().y, U);
    put(&mut b, Cube, 4, 2, 0).unwrap();
    assert_eq!(b.settle(beam, at(2, 0)).unwrap().y, U);
    // Both feet of the arch need the same height.
    let arch = first(&b, Arch);
    assert!(b.settle(arch, at(2, 0)).is_none());
    assert_eq!(b.settle(arch, at(5, 0)).unwrap().y, 0.);
    // Nothing stands on a roof.
    put(&mut b, Cube, 3, 2, 0).unwrap();
    put(&mut b, Roof, 2, 2, 0).unwrap();
    let cube = first(&b, Cube);
    assert!(b.settle(cube, at(2, 0)).is_none());
    assert_eq!(b.settle(cube, at(4, 0)).unwrap().y, U);
}

#[test]
fn only_parts_without_a_load_can_be_taken() {
    let mut toys = Friends::default();
    let mut b = empty();
    let left = put(&mut b, Pillar, 2, 3, 0).unwrap();
    let right = put(&mut b, Pillar, 5, 3, 0).unwrap();
    let arch = put(&mut b, Arch, 2, 3, 0).unwrap();
    let feet = vec3(1.4, 0.01, 0.75);
    for yaw in [-0.7, 0., 0.7] {
        assert_eq!(b.within_reach(&standing(feet, yaw, &toys)), Some(arch));
    }
    // A friend on top keeps the arch in place.
    toys.placed[Toy::Bear as usize] = Some(vec3(1.4, 4. * U + 0.04, 1.4));
    assert_eq!(b.within_reach(&standing(feet, 0., &toys)), None);
    toys.placed = default();
    b.take(arch);
    let found = b.within_reach(&standing(feet, -0.7, &toys));
    assert!(found == Some(left) || found == Some(right));
}

#[test]
fn nobody_is_built_in_and_the_ways_stay_free() {
    let mut toys = Friends::default();
    let mut b = empty();
    let mut turn = 0.;
    for (n, feet) in [
        RUG,
        vec3(-2.45, 0.01, 2.2),
        vec3(0.35, 0.01, -2.4),
        vec3(-1.9, 0.01, 3.6),
        vec3(5.6, 0.01, 3.4),
        vec3(3.5, 0.01, 0.8),
        vec3(-4.6, BED + 0.01, -2.4),
        vec3(-11., 0.01, 3.4),
        vec3(-9., home::SEAT + 0.01, 0.6),
        vec3(-14.6, 0.01, -2.6),
    ]
    .into_iter()
    .enumerate()
    {
        toys.placed[Toy::Bear as usize] = Some(feet + vec3(0.5, 0.03, 0.5));
        for kind in Kind::ALL {
            let i = first(&b, kind);
            for _ in 0..12 {
                turn += 0.52;
                b.carried = Some(i);
                b.turn = (turn as i32 % 4) as u8;
                let me = standing(feet, turn, &toys);
                let Some(p) = b.aim(i, &me) else { continue };
                assert!(me.free(&p, kind), "{n} {kind:?} {p:?}");
                for (c, _) in p.cells(kind) {
                    let m = middle(c);
                    assert!(ground(c).is_some());
                    assert!(!Door::ALL.iter().any(|d| d.near(m)), "{m}");
                    assert!(
                        m.distance(CHEST.xz()) >= 1.8
                            && !crate::garden::outdoors(m.extend(0.).xzy())
                    );
                }
            }
        }
    }
    b.carried = None;
}

#[test]
fn a_stomp_brings_everything_to_the_floor_and_loses_nothing() {
    for seed in 0..12 {
        let mut toys = Friends::default();
        let mut b = empty();
        for (kind, x, turn) in [
            (Pillar, 2, 0),
            (Pillar, 5, 0),
            (Arch, 2, 0),
            (Cube, 2, 1),
            (Cube, 5, 0),
            (Roof, 3, 0),
            (Flag, 2, 0),
        ] {
            put(&mut b, kind, x, 3, turn).unwrap();
        }
        let alone = put(&mut b, Cube, 4, 5, 0).unwrap();
        let far = put(&mut b, Cube, -3, 7, 0).unwrap();
        let before = b.places;
        toys.placed[Toy::Panda as usize] = Some(vec3(2.2, 5. * U + 0.04, 1.4));
        let at = vec3(1.7, 0.01, 0.95);
        b.knock(at, STOMP, 100 + seed, CAT_HOME, &mut toys);
        // Single parts on the floor only hop, distant ones do not notice.
        assert_eq!(b.places[alone], before[alone]);
        assert_eq!(b.places[far], before[far]);
        assert_eq!(b.places.iter().flatten().count(), 9);
        for (i, kind, p) in b.standing() {
            assert_eq!(p.y, 0., "{kind:?} {p:?}");
            assert!((0..COUNT).all(|j| !b.rests(j, i)));
            // No two of them share a cell.
            for (j, other, q) in b.standing().filter(|o| o.0 > i) {
                let shared = p.cells(kind).any(|c| q.cells(other).any(|d| d.0 == c.0));
                assert!(!shared, "{i} {j}");
            }
        }
        let panda = toys.placed[Toy::Panda as usize].unwrap();
        assert!(panda.y < 0.1 && b.leaves(panda), "{panda}");
        assert!(toys.fell[Toy::Panda as usize].is_some());
        // All motions end exactly at rest.
        for i in 0..COUNT {
            if let Some(rest) = b.rest(i) {
                let end = b.pose(i, 1000.).unwrap();
                assert!(end.translation.distance(rest.translation) < 1e-3);
                assert!(end.rotation.angle_between(rest.rotation) < 1e-2);
                for t in 0..200 {
                    let p = b.pose(i, 100. + seed as f32 + t as f32).unwrap();
                    assert!(p.is_finite() && p.translation.y > -0.02, "{t} {p:?}");
                }
            }
        }
    }
}

#[test]
fn a_tumbled_cube_straightens_up_when_it_carries_another() {
    let mut b = Bricks::default();
    assert!(b.places[0].unwrap().loose);
    let p = b.places[0].unwrap();
    put(&mut b, Cube, p.x, p.z, 0).unwrap();
    assert!(!b.places[0].unwrap().loose);
    assert!(b.places[1].unwrap().loose);
}

#[test]
fn every_picture_counts_from_all_sides_and_mirrored() {
    for (n, card) in cards::CARDS.iter().enumerate() {
        for (turn, mirrored) in [(0, false), (1, false), (0, true), (1, true)] {
            let mut b = empty();
            // Something else beside it does not disturb.
            put(&mut b, Beam, -10, 7, 0).unwrap();
            let wide = card.parts.iter().map(|p| p.1 + p.0.wide()).max().unwrap();
            for (k, &(kind, x, h)) in card.parts.iter().enumerate() {
                assert!(b.party.is_none(), "{} after {k} parts", card.name);
                let x = if mirrored { wide - x - kind.wide() } else { x };
                let i = if turn == 0 {
                    put(&mut b, kind, x, 3, 0)
                } else {
                    put(&mut b, kind, 3, x, 1)
                };
                let i = i.unwrap_or_else(|| panic!("{}: {kind:?} at {x} finds no hold", card.name));
                assert!((b.places[i].unwrap().y - h as f32 * U * 0.5).abs() < 1e-4);
            }
            let party = b.party.clone().expect(card.name);
            assert_eq!((party.card, party.parts.len()), (n, card.parts.len()));
            assert_eq!(b.stars, 1 << n);
            // The same building does not celebrate twice.
            b.party = None;
            b.card = None;
            put(&mut b, Beam, -10, 7, 0).unwrap();
            assert!(b.party.is_none());
        }
    }
}

#[test]
fn a_building_with_a_friend_survives_the_next_visit() {
    let mut toys = Friends::default();
    let mut b = empty();
    for x in [2, 3, 2, 3] {
        put(&mut b, Cube, x, 3, 0).unwrap();
    }
    put(&mut b, Roof, 2, 3, 2).unwrap();
    toys.placed[Toy::Bunny as usize] = Some(vec3(2.2, 0.04, 1.4));
    toys.placed[Toy::Ina as usize] = Some(vec3(0., 0.04, 1.4));
    toys.placed[Toy::Doll as usize] = Some(crate::garden::GATE);
    let text = serde_json::to_string(&b.save(&toys)).unwrap();
    let save: Save = serde_json::from_str(&text).unwrap();
    let mut again = Friends::default();
    let back = Bricks::restore(&save, &mut again);
    assert_eq!(back.places, b.places);
    assert_eq!(back.stars, b.stars);
    assert!(back.party.is_none() && back.stars == 0b10);
    assert_eq!(
        again.placed[Toy::Bunny as usize],
        toys.placed[Toy::Bunny as usize]
    );
    // The story decides where Ina is. The doll in the garden comes home.
    assert_eq!(again.placed[Toy::Ina as usize], None);
    assert_eq!(again.placed[Toy::Doll as usize], None);
}

#[test]
fn a_damaged_save_never_leaves_parts_in_the_air() {
    let floating = Place {
        x: 3,
        z: 3,
        y: 1.2,
        turn: 9,
        loose: false,
    };
    let outside = Place {
        x: 9000,
        y: 0.,
        ..floating
    };
    let inside_the_tent = Place {
        x: 10,
        z: -5,
        y: 0.,
        ..floating
    };
    let save = Save {
        places: vec![Some(floating), Some(outside), Some(inside_the_tent), None]
            .into_iter()
            .chain([Some(floating); 40])
            .collect(),
        toys: vec![(0, [0.; 3]), (99, [0.; 3]), (3, [f32::NAN, 0., 0.])],
        stars: 0xff,
    };
    let mut toys = Friends::default();
    let b = Bricks::restore(&save, &mut toys);
    assert!(!b.any());
    assert_eq!(b.stars, cards::ALL);
    assert!(toys.placed.iter().all(Option::is_none));
    let b = Bricks::restore(&serde_json::from_str("{}").unwrap(), &mut toys);
    assert!(!b.any());
}

#[test]
fn holding_the_button_at_the_chest_tidies_up_once() {
    let mut game = Journey::default();
    game.player.feet = vec3(5.8, 0.01, 3.3);
    assert_eq!(
        game.interaction(),
        Some(crate::movement::Interaction::Chest)
    );
    game.friends.placed[Toy::Bunny as usize] = Some(vec3(3.8, U + 0.04, 2.6));
    // A short press changes nothing.
    for tick in 0..40 {
        game.tick = tick;
        game.build(tick < 30);
    }
    assert!(game.bricks.any());
    for tick in 40..400 {
        game.tick = tick;
        game.build(true);
    }
    assert!(!game.bricks.any());
    assert_eq!(
        Kind::ALL.map(|k| game.bricks.left(k)).iter().sum::<usize>(),
        COUNT
    );
    assert!(game.friends.placed[Toy::Bunny as usize].unwrap().y < 0.1);
    assert!((0..COUNT).all(|i| game.bricks.pose(i, 400.).is_none()));
}

#[test]
fn the_chest_offers_every_kind_and_every_card_once_per_round() {
    let mut b = Bricks::default();
    let mut seen = vec![b.choice];
    loop {
        b.browse(1);
        if b.choice == seen[0] {
            break;
        }
        assert!(!seen.contains(&b.choice));
        seen.push(b.choice);
    }
    assert_eq!(seen.len(), 12);
    b.browse(-1);
    assert_eq!(b.choice, Choice::Card(5));
    b.fetch();
    assert_eq!(b.card, Some(5));
    b.fetch();
    assert_eq!(b.card, None);
    // The only flag is in her hands, so the chest offers something else.
    b.choice = Choice::Part(Flag);
    b.fetch();
    assert_eq!(b.carried, Some(COUNT - 1));
    assert_eq!(b.choice, Choice::Part(Cube));
}

/// Leonie as a point with arms: she walks, and a part that gives way slides ahead.
fn stroll(b: &mut Bricks, toys: &mut Friends, feet: &mut Vec3, way: Vec2, tick: &mut u64) {
    *tick += 1;
    // Whatever was set down has long come to rest.
    b.motions = [None; COUNT];
    let pushed = b.shove(*feet, way, CAT_HOME, toys, *tick).is_some();
    let step = way * if pushed { 0.5 } else { 1. };
    let next = *feet + vec3(step.x, 0., step.y);
    // The solid parts stop her as in the real room.
    let wall = (0..COUNT).filter_map(|i| Some((SET[i], b.places[i]?, b.rest(i)?)));
    let hits = |(kind, p, at): (Kind, Place, Transform)| {
        let d = (at.translation.xz() - next.xz()).abs() - p.half(kind);
        kind != Flag && p.y < next.y + 0.3 && d.max(Vec2::ZERO).length() < 0.26
    };
    if !wall.into_iter().any(hits) {
        *feet = next;
    }
    b.glide(toys, *tick);
}
fn rest(b: &mut Bricks, toys: &mut Friends, tick: &mut u64) {
    for _ in 0..200 {
        *tick += 1;
        b.glide(toys, *tick);
    }
    assert!(b.slides.iter().all(Option::is_none));
}

#[test]
fn a_single_part_slides_ahead_and_ends_in_a_cell() {
    for (kind, turn) in [
        (Cube, 0),
        (Beam, 0),
        (Beam, 1),
        (Pillar, 0),
        (Arch, 0),
        (Roof, 1),
    ] {
        let mut toys = Friends::default();
        let mut b = empty();
        let i = put(&mut b, kind, 1, 2, turn).unwrap();
        let from = b.places[i].unwrap();
        b.dirty = false;
        let mut feet = from.centre(kind) + vec3(0., 0.01, 1.4);
        let mut tick = 10;
        for _ in 0..200 {
            let was = b.rest(i).unwrap().translation;
            stroll(&mut b, &mut toys, &mut feet, vec2(0., -0.05), &mut tick);
            let now = b.rest(i).unwrap().translation;
            assert!(now.distance(was) < 0.055 && now.z <= was.z, "{kind:?}");
            let half = from.half(kind).y;
            assert!(feet.z - now.z - half > 0.27, "{kind:?} touches her");
        }
        rest(&mut b, &mut toys, &mut tick);
        let to = b.places[i].unwrap();
        assert!(to.x == from.x && to.z < from.z - 3, "{kind:?} {to:?}");
        assert_eq!((to.turn, to.y, to.loose), (from.turn, 0., false));
        assert!(b.dirty, "nobody would save it");
        let end = b.rest(i).unwrap();
        assert!(end.translation.distance(to.centre(kind)) < 1e-4);
        // She has to be able to pick it up again.
        assert_eq!(b.within_reach(&standing(feet, PI, &toys)), Some(i));
    }
}

#[test]
fn a_nudge_is_forgiven() {
    let mut toys = Friends::default();
    let mut b = empty();
    let i = put(&mut b, Cube, 2, 2, 0).unwrap();
    b.dirty = false;
    let from = b.places[i];
    let mut feet = from.unwrap().centre(Cube) + vec3(-0.58, 0.01, 0.05);
    let mut tick = 10;
    for _ in 0..7 {
        stroll(&mut b, &mut toys, &mut feet, vec2(0.05, 0.), &mut tick);
    }
    assert!(b.rest(i).unwrap().translation.x > from.unwrap().centre(Cube).x + 0.05);
    rest(&mut b, &mut toys, &mut tick);
    assert_eq!(b.places[i], from);
    assert!(!b.dirty && b.snapped.is_none());
}

#[test]
fn buildings_stand_firm_and_let_only_loose_parts_go() {
    let mut toys = Friends::default();
    let mut b = empty();
    // A wall of two, a small tower, and a cube that merely lies beside them
    let wall = [2, 3].map(|x| put(&mut b, Cube, x, 1, 0).unwrap());
    let foot = put(&mut b, Cube, -2, 1, 0).unwrap();
    put(&mut b, Cube, -2, 1, 0).unwrap();
    let before = b.places;
    let mut tick = 10;
    for (part, side) in [(wall[0], Vec2::NEG_X), (wall[1], Vec2::Y), (foot, Vec2::Y)] {
        let mut feet = before[part].unwrap().centre(Cube) + vec3(side.x, 0.01, side.y);
        for _ in 0..80 {
            stroll(&mut b, &mut toys, &mut feet, -side * 0.05, &mut tick);
        }
        assert_eq!(b.places, before);
        assert!(b.slides.iter().all(Option::is_none));
    }
    // With a part in her hands she wants to build, not to push.
    let alone = put(&mut b, Cube, 0, 4, 0).unwrap();
    b.fetch();
    assert!(b.carried.is_some());
    let mut feet = b.places[alone].unwrap().centre(Cube) + vec3(0., 0.01, 0.6);
    for _ in 0..40 {
        stroll(&mut b, &mut toys, &mut feet, vec2(0., -0.05), &mut tick);
    }
    assert_eq!(b.places[alone].unwrap().z, 4);
}

#[test]
fn a_friend_rides_on_top_and_stays_in_the_middle() {
    let mut toys = Friends::default();
    let mut b = empty();
    let i = put(&mut b, Cube, 0, 3, 0).unwrap();
    let foot = b.places[i].unwrap().centre(Cube);
    toys.placed[Toy::Bear as usize] = Some(foot + Vec3::Y * (U + 0.04));
    toys.placed[Toy::Panda as usize] = Some(foot + vec3(1.0, 0.04, -0.6));
    let panda = toys.placed[Toy::Panda as usize];
    let mut feet = foot + vec3(-0.8, 0.01, 0.);
    let mut tick = 10;
    for _ in 0..150 {
        stroll(&mut b, &mut toys, &mut feet, vec2(0.05, 0.), &mut tick);
        let bear = toys.placed[Toy::Bear as usize].unwrap();
        let seat = b.rest(i).unwrap().translation;
        assert!(bear.xz().distance(seat.xz()) < 0.01, "{bear} {seat}");
    }
    rest(&mut b, &mut toys, &mut tick);
    let bear = toys.placed[Toy::Bear as usize].unwrap();
    let to = b.places[i].unwrap();
    assert!(to.x > 2 && bear.xz().distance(to.centre(Cube).xz()) < 0.01);
    assert!(b.seats(i, bear));
    assert_eq!(toys.placed[Toy::Panda as usize], panda);
}

#[test]
fn pushing_around_for_a_while_never_breaks_anything() {
    let mut moved = 0;
    for seed in 0..40u32 {
        let luck = |n: u32| noise(seed * 7919 + n);
        let mut toys = Friends::default();
        toys.placed[Toy::Bunny as usize] = Some(vec3(1.8, 0.04, 1.4));
        toys.placed[Toy::Bear as usize] = Some(vec3(-0.6, 0.04, 3.3));
        let mut b = Bricks::default();
        put(&mut b, Beam, 3, 5, 0).unwrap();
        put(&mut b, Pillar, -4, 6, 0).unwrap();
        put(&mut b, Roof, 6, 1, 1).unwrap();
        let start = b.places;
        let friends = toys.placed;
        let mut feet = vec3(0.6, 0.01, 1.);
        let mut tick = 10;
        for leg in 0..60 {
            // Towards one of the parts and on
            let goals: Vec<_> = b.standing().map(|(_, k, p)| p.centre(k).xz()).collect();
            let goal = goals[(luck(leg * 3) * 0.999 * goals.len() as f32) as usize];
            let way = (goal - feet.xz()).normalize_or_zero() * 0.05;
            for _ in 0..90 {
                let before = feet;
                stroll(&mut b, &mut toys, &mut feet, way, &mut tick);
                if !open_floor(feet.xz()) {
                    feet = before;
                }
            }
        }
        rest(&mut b, &mut toys, &mut tick);
        moved += (0..COUNT).filter(|&i| b.places[i] != start[i]).count();
        assert_eq!(toys.placed, friends);
        for (i, kind, p) in b.standing() {
            assert_eq!(p.y, 0.);
            assert!(p.cells(kind).all(|c| ground(c.0) == Some(0.)), "{p:?}");
            for toy in toys.placed.iter().flatten() {
                assert!(!p.meets(kind, plush(*toy)));
            }
            for (j, other, q) in b.standing().filter(|o| o.0 > i) {
                let shared = p.cells(kind).any(|c| q.cells(other).any(|d| d.0 == c.0));
                assert!(!shared, "{i} {j}");
            }
        }
        // It all comes back like this on the next visit.
        let again = Bricks::restore(&b.save(&toys), &mut Friends::default());
        assert_eq!(again.places, b.places);
    }
    assert!(moved > 120, "{moved}");
}

#[test]
fn the_last_step_of_the_stairs_may_be_pushed_into_place() {
    let mut toys = Friends::default();
    let mut b = empty();
    for x in [2, 2, 3, 3, 3] {
        put(&mut b, Cube, x, 3, 0).unwrap();
    }
    let step = put(&mut b, Cube, -2, 3, 0).unwrap();
    b.places[step].as_mut().unwrap().loose = true;
    assert!(b.party.is_none());
    let mut feet = b.places[step].unwrap().centre(Cube) + vec3(-0.7, 0.01, 0.);
    let mut tick = 10;
    for _ in 0..160 {
        stroll(&mut b, &mut toys, &mut feet, vec2(0.05, 0.), &mut tick);
    }
    rest(&mut b, &mut toys, &mut tick);
    let p = b.places[step].unwrap();
    assert_eq!((p.x, p.z, p.loose), (1, 3, false));
    let party = b.party.as_ref().expect("the stairs are a picture");
    assert_eq!(cards::CARDS[party.card].name, "Treppe");
    // Now it belongs to the stairs.
    let mut feet = p.centre(Cube) + vec3(0., 0.01, 0.6);
    for _ in 0..60 {
        stroll(&mut b, &mut toys, &mut feet, vec2(0., -0.05), &mut tick);
    }
    assert_eq!(b.places[step], Some(p));
}

/// The part of each kind that Leonie takes along into the den
fn into_the_den(kind: Kind, feet: Vec3, yaw: f32) -> Journey {
    let mut j = Journey::checkpoint(true);
    j.player.feet = feet;
    j.player.yaw = yaw;
    j.bricks.carried = SET.iter().position(|k| *k == kind);
    assert!(j.crawling() && j.loaded());
    j
}

#[test]
fn every_part_lies_on_her_back_while_she_crawls() {
    use crate::movement::DEN;
    for kind in Kind::ALL {
        for (step, yaw) in [(0., 0.), (1.5, 0.), (4.6, 2.), (0.7, -2.6)] {
            let mut j = into_the_den(kind, vec3(DEN, 0.01, -3.1), yaw);
            j.player.step = step;
            let part = j.carried_brick();
            let half = kind.half();
            let mut low = f32::MAX;
            for corner in 0..8 {
                let side = |bit: i32| if corner & bit == 0 { -1. } else { 1. };
                let p = half * vec3(side(1), side(2), side(4)) + Vec3::Y * half.y;
                let p = Quat::from_rotation_y(-yaw) * (part * p - j.player.feet);
                low = low.min(p.y);
                // Behind her head, and high parts behind the brim of the hat
                assert!(p.z < 0.15 && (p.y < 0.69 || p.z < 0.08), "{kind:?} {p}");
            }
            // It neither sinks to the floor nor floats above her back.
            assert!((0.27..0.42).contains(&low), "{kind:?} at {low}");
        }
        let mut j = into_the_den(kind, vec3(DEN, 0.01, -3.1), 0.);
        j.player.feet.z = 1.;
        assert!(!j.crawling());
        let t = j.carried_brick();
        assert!(
            t.translation.z > j.player.feet.z + 0.4,
            "back into her hands"
        );
    }
}

#[test]
fn awake_ina_never_stands_in_the_part_on_leonies_back() {
    use crate::movement::DEN;
    let spots = [
        (0., -3.1),
        (0., -3.85),
        (-1.8, -3.8),
        (1.8, -3.),
        (0., -1.5),
    ];
    for kind in Kind::ALL {
        for (x, z) in spots {
            for turn in 0..8 {
                let yaw = turn as f32 * TAU / 8.;
                let mut j = into_the_den(kind, vec3(DEN + x, 0.01, z), yaw);
                j.heart.companion = j.player.feet + vec3(0.9, 0.58, 0.);
                for _ in 0..200 {
                    j.follow();
                }
                let part = j.carried_brick();
                let ina = j.heart.companion;
                let near = ina.distance(j.player.feet) < 1.3;
                assert!(
                    (ina.y - 0.59).abs() < 0.01 && ina.z > -4. && near,
                    "{x} {z} {turn} {ina} {}",
                    j.player.feet
                );
                for y in 1..11 {
                    let p = part
                        .to_matrix()
                        .inverse()
                        .transform_point3(ina.with_y(y as f32 * 0.1));
                    let gap = (p - Vec3::Y * kind.half().y).abs() - kind.half();
                    let gap = gap.max(Vec3::ZERO).length() * part.scale.x;
                    assert!(gap > 0.12, "{kind:?} {x} {z} {yaw}: {gap}");
                }
            }
        }
    }
}
