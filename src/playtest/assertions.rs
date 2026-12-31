use super::*;

// Verify the actual skinned skeletons after TransformSystems::Propagate.
// The right palm holds the opposite side of Ina when she turns to face Leonie.
pub fn check_hug(
    game: Res<Journey>,
    joints: Query<(&Name, &GlobalTransform), With<bevy::animation::AnimatedBy>>,
) {
    if !game.scene().is_some_and(|t| (3970..3975).contains(&t)) {
        return;
    }
    let at = |key: &str| {
        joints
            .iter()
            .find(|(name, _)| name.as_str() == key)
            .unwrap_or_else(|| panic!("missing hug joint {key}"))
            .1
            .translation()
    };
    let error = at("Grip.R").distance(at("Carry.L"));
    println!("Hug grip error: {error:.5} m");
    assert!(error < 0.004, "Ina slipped out of Leonie's hand");
}

pub(super) fn check_progress(r: &Run, game: &Journey, menu: &Menu) {
    assert!(
        r.frame < 28000,
        "Blocked on step {} at {:?}, grounded {}, menu {:?}",
        r.step,
        game.player.feet,
        game.player.grounded,
        menu.page
    );
}
