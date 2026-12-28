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
    game.feet = vec3(5.8, 0.01, 3.3);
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
