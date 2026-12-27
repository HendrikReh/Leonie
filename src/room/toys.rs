//! The toy pile in the castle. Coordinates are relative to the centre of the tent.
use super::*;
use bevy::math::vec3;

pub(super) fn arrange(k: &mut Kit) {
    // Cushions and basket are part of the room. The centre aisle stays open for Ina.
    place(k, Toy::Bear, vec3(-0.15, 0.52, -1.13), 1.02);
    place(k, Toy::Cap, vec3(-0.8, 0.49, -0.88), 0.77);
    place(k, Toy::GreyBunny, vec3(0.65, 0.47, -0.92), 0.98);
    place(k, Toy::Orange, vec3(1.14, 0.27, -0.49), 0.73);
    place(k, Toy::Panda, vec3(-0.38, 0.35, -0.46), 0.76);
    place(k, Toy::Doll, vec3(-1.09, 0.11, -0.35), 1.03);
    place(k, Toy::Cub, vec3(0.55, 0.06, -0.22), 1.09);
    place(k, Toy::Chick, vec3(1.16, 0.31, 0.1), 0.85);
    place(k, Toy::Cat, vec3(0.95, 0.06, 0.55), 0.88);

    place(k, Toy::Bunny, vec3(-0.91, 0.17, 0.33), 0.55);
    place(k, Toy::Bird, vec3(-1.26, 0.26, 0.45), 0.56);

    // One low boundary per cluster avoids catching feet between individual toys.
    for (x, z, w, d) in [
        (0., -0.8, 2.4, 1.12),
        (-1., 0.15, 0.68, 0.83),
        (0.96, 0.19, 0.7, 1.12),
    ] {
        k.solid(TENT + vec3(x, 0.45, z), vec3(w, 0.9, d));
    }
}

fn place(k: &mut Kit, toy: Toy, at: Vec3, scale: f32) {
    let pose = Transform::from_translation(TENT + at)
        .with_rotation(Quat::from_rotation_y(-at.x * 0.25) * Quat::from_rotation_x(-0.12))
        .with_scale(Vec3::splat(scale));
    friend(k, toy, pose);
    k.prop(toy.model(), Transform::IDENTITY);
}

pub(super) fn friend(k: &mut Kit, toy: Toy, pose: Transform) {
    let e = k.group(toy.label(), pose.translation);
    k.mark(e, Part::Friend(toy, pose));
    let height = match toy {
        Toy::Ina => 0.34,
        Toy::Orange => 1.26,
        Toy::Bird => 0.5,
        // Aim between the ears, below the chick in the row behind the cat.
        Toy::Cat => 0.65,
        Toy::Chick => 0.72,
        _ => 1.03,
    };
    k.commands.spawn((
        crate::ui::ToyTop(toy),
        Transform::from_xyz(0., height, 0.),
        ChildOf(e),
    ));
}
