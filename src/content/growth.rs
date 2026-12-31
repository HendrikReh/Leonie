//! Test-only proof for Leonie-h4x.4. No Emerald IDs enter production content or saves.
use super::*;

#[derive(Component)]
struct Growth {
    fragments: u8,
    grown: bool,
}
#[derive(Component, Default)]
struct Sway(u32);

fn cast(world: &mut World, fragments: u8, held: u64) -> usize {
    let stone = &packaged().unwrap().stone;
    if held != 0 && !stone.charged_at(held) {
        return 0;
    }
    let pulse = stone.pulse(held != 0, held, Vec3::ZERO);
    let mut rewards = 0;
    for (at, rule, mut plant) in world
        .query::<(&Transform, &Reaction, &mut Growth)>()
        .iter_mut(world)
    {
        let distance = at.translation.xz().distance(pulse.origin.xz());
        if !plant.grown && fragments >= plant.fragments && rule.accepts(pulse.mode, distance, true)
        {
            plant.grown = true;
            rewards += 1;
        }
    }
    // A repeatable playful reaction may coexist with a one-time unlock.
    for (at, rule, mut sway) in world
        .query::<(&Transform, &Reaction, &mut Sway)>()
        .iter_mut(world)
    {
        if rule.accepts(
            pulse.mode,
            at.translation.xz().distance(pulse.origin.xz()),
            true,
        ) {
            sway.0 += 1;
        }
    }
    rewards
}

#[test]
fn three_stages_and_repeatable_play_are_independent() {
    let mut world = World::new();
    let rule = packaged().unwrap().stone.reaction(Target::GardenWonder);
    let mut plant = |fragments, distance| {
        world
            .spawn((
                Transform::from_xyz(distance, 0., 0.),
                rule,
                Growth {
                    fragments,
                    grown: false,
                },
            ))
            .id()
    };
    let flower = plant(0, 1.);
    let vine = plant(1, 3.);
    let bridge = plant(2, 5.5);
    let far = plant(0, 5.6);
    world.entity_mut(flower).insert(Sway::default());
    let grass = world
        .spawn((Transform::default(), rule, Sway::default()))
        .id();
    let grown = |w: &World, e| w.get::<Growth>(e).unwrap().grown;
    assert_eq!(cast(&mut world, 0, 0), 1);
    assert!(grown(&world, flower) && !grown(&world, vine));
    assert_eq!(cast(&mut world, 0, 65), 0);
    assert_eq!(cast(&mut world, 1, 0), 1);
    assert!(grown(&world, vine));
    assert_eq!(cast(&mut world, 1, 65), 0);
    assert_eq!(cast(&mut world, 2, 0), 0);
    assert_eq!(cast(&mut world, 2, 64), 0);
    assert!(!grown(&world, bridge));
    assert_eq!(cast(&mut world, 2, 65), 1);
    assert_eq!(cast(&mut world, 2, 65), 0);
    assert!(grown(&world, bridge) && !grown(&world, far));
    assert_eq!(world.get::<Sway>(flower).unwrap().0, 7);
    assert_eq!(world.get::<Sway>(grass).unwrap().0, 7);
    assert!(world.get::<Growth>(grass).is_none());
}
