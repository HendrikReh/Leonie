//! The toy pile in the castle. Coordinates are relative to the centre of the tent.
use super::*;
use bevy::math::vec3;

const COCOA: u32 = 0x653d35;
const HONEY: u32 = 0xd89552;
const PEACH: u32 = 0xffc690;
const BLUSH: u32 = 0xffd9df;
const GREY: u32 = 0xb7abb2;
const SIDES: [f32; 2] = [-1., 1.];

pub(super) fn arrange(k: &mut Kit) {
    // Layer the back row on a cushion. Keep the centre aisle open for Ina.
    k.oval(vec3(0., 0.27, -0.87), vec3(2.4, 0.68, 1.1), BERRY);
    k.oval(vec3(1.13, 0.17, -0.13), vec3(0.74, 0.33, 1.12), PETAL);
    place(k, Toy::Bear, vec3(-0.15, 0.52, -1.13), 1.02, |k| {
        bear(k, false)
    });
    place(k, Toy::Cap, vec3(-0.8, 0.49, -0.88), 0.77, |k| {
        bear(k, true)
    });
    place(k, Toy::GreyBunny, vec3(0.65, 0.47, -0.92), 0.98, |k| {
        bunny(k, GREY)
    });
    place(k, Toy::Orange, vec3(1.14, 0.27, -0.49), 0.73, orange_friend);
    place(k, Toy::Panda, vec3(-0.38, 0.35, -0.46), 0.76, panda);
    place(k, Toy::Doll, vec3(-1.09, 0.11, -0.35), 1.03, doll);
    place(k, Toy::Cub, vec3(0.55, 0.06, -0.22), 1.09, cub);
    place(k, Toy::Chick, vec3(1.16, 0.31, 0.1), 0.85, chick);
    place(k, Toy::Cat, vec3(0.95, 0.06, 0.55), 0.88, cat);

    k.group("basket", TENT + vec3(-0.99, 0.04, 0.32));
    k.block(vec3(0., 0.13, 0.), vec3(0.72, 0.26, 0.54), HONEY);
    for i in -3..=3 {
        k.block(
            vec3(i as f32 * 0.095, 0.13, 0.27),
            vec3(0.052, 0.25, 0.016),
            PEACH,
        );
    }
    for y in [0.04, 0.15, 0.255] {
        k.block(vec3(0., y, 0.), vec3(0.75, 0.035, 0.58), 0xf1ba75);
    }
    place(k, Toy::Bunny, vec3(-0.91, 0.17, 0.33), 0.55, |k| {
        bunny(k, WHITE)
    });
    place(k, Toy::Bird, vec3(-1.26, 0.26, 0.45), 0.56, bird);

    // One low boundary per cluster avoids catching feet between individual toys.
    for (x, z, w, d) in [
        (0., -0.8, 2.4, 1.12),
        (-1., 0.15, 0.68, 0.83),
        (0.96, 0.19, 0.7, 1.12),
    ] {
        k.solid(TENT + vec3(x, 0.45, z), vec3(w, 0.9, d));
    }
}

fn place(k: &mut Kit, toy: Toy, at: Vec3, scale: f32, build: impl FnOnce(&mut Kit)) {
    let pose = Transform::from_translation(TENT + at)
        .with_rotation(Quat::from_rotation_y(-at.x * 0.25) * Quat::from_rotation_x(-0.12))
        .with_scale(Vec3::splat(scale));
    friend(k, toy, pose);
    build(k);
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

fn eyes(k: &mut Kit, centre: Vec3, gap: f32, d: f32) {
    for s in SIDES {
        let p = centre + Vec3::X * (gap * s);
        k.round(p, d, INK);
        k.round(p + vec3(-0.15, 0.19, 0.42) * d, d * 0.28, WHITE);
    }
}

fn seated(k: &mut Kit, body: u32, limbs: u32) {
    k.oval(vec3(0., 0.34, 0.), vec3(0.52, 0.6, 0.46), body);
    for s in SIDES {
        k.roll(
            vec3(s * 0.26, 0.39, 0.05),
            vec3(0.17, 0.36, 0.19),
            body,
            s * 0.58,
        );
        k.oval(vec3(s * 0.18, 0.13, 0.16), vec3(0.23, 0.26, 0.32), limbs);
    }
}

fn bear(k: &mut Kit, cap: bool) {
    let fur = if cap { HONEY } else { 0xf3d5a4 };
    seated(k, if cap { 0x398569 } else { fur }, fur);
    k.round(Vec3::Y * 0.71, 0.59, fur);
    for s in SIDES {
        k.round(vec3(s * 0.23, 0.93, 0.), 0.2, fur);
    }
    k.oval(vec3(0., 0.64, 0.26), vec3(0.32, 0.22, 0.19), WHITE);
    k.oval(vec3(0., 0.69, 0.35), vec3(0.105, 0.075, 0.06), COCOA);
    eyes(k, vec3(0., 0.765, 0.262), 0.11, 0.065);
    if cap {
        k.oval(vec3(0., 0.94, 0.), vec3(0.57, 0.22, 0.55), 0x358e5a);
        k.oval(vec3(0., 0.92, 0.23), vec3(0.54, 0.065, 0.37), 0x60b56b);
    } else {
        k.block(vec3(0.325, 0.97, 0.), vec3(0.11, 0.09, 0.04), GOLD);
    }
}

fn bunny(k: &mut Kit, fur: u32) {
    seated(k, fur, fur);
    k.round(Vec3::Y * 0.69, 0.53, fur);
    for s in SIDES {
        k.roll(
            vec3(s * 0.31, 0.61, 0.),
            vec3(0.18, 0.58, 0.19),
            fur,
            s * 0.52,
        );
    }
    eyes(k, vec3(0., 0.72, 0.236), 0.103, 0.052);
    k.round(
        vec3(0., 0.64, 0.25),
        0.1,
        if fur == GREY { PETAL } else { COCOA },
    );
}

fn cub(k: &mut Kit) {
    seated(k, WHITE, WHITE);
    k.round(vec3(0., 0.71, 0.04), 0.68, WHITE);
    for s in SIDES {
        k.round(vec3(s * 0.28, 0.94, 0.), 0.215, INK);
        k.round(vec3(s * 0.275, 0.93, 0.047), 0.166, WHITE);
        k.roll(
            vec3(s * 0.228, 0.755, 0.274),
            vec3(0.16, 0.041, 0.048),
            INK,
            s * 0.26,
        );
        k.roll(
            vec3(s * 0.125, 0.91, 0.277),
            vec3(0.043, 0.142, 0.042),
            INK,
            -s * 0.32,
        );
    }
    k.oval(vec3(0., 0.945, 0.278), vec3(0.043, 0.176, 0.06), INK);
    eyes(k, vec3(0., 0.72, 0.353), 0.14, 0.088);
    k.oval(vec3(0., 0.61, 0.331), vec3(0.35, 0.23, 0.24), WHITE);
    k.oval(vec3(0., 0.643, 0.45), vec3(0.106, 0.075, 0.068), 0xda856e);
}

fn doll(k: &mut Kit) {
    let red = 0xe03c62;
    seated(k, red, red);
    k.round(Vec3::Y * 0.73, 0.54, PEACH);
    for s in SIDES {
        k.round(vec3(s * 0.325, 0.8, 0.), 0.26, 0xf78e33);
        for i in -1..=1 {
            k.roll(
                vec3(s * (0.348 + i as f32 * 0.064), 0.76, 0.087),
                vec3(0.07, 0.32, 0.075),
                0xffad48,
                s * 0.6,
            );
        }
        k.round(vec3(s * 0.226, 0.89, 0.107), 0.092, PINK);
    }
    k.oval(vec3(0., 0.948, 0.), vec3(0.505, 0.17, 0.43), 0xf78e33);
    eyes(k, vec3(0., 0.76, 0.246), 0.1, 0.062);
    k.heart(vec3(0., 0.38, 0.23), 0.17, WHITE);
}

fn panda(k: &mut Kit) {
    seated(k, WHITE, INK);
    k.round(Vec3::Y * 0.68, 0.59, WHITE);
    for s in SIDES {
        k.round(vec3(s * 0.22, 0.91, 0.), 0.195, INK);
        k.roll(
            vec3(s * 0.115, 0.693, 0.243),
            vec3(0.16, 0.22, 0.103),
            INK,
            s * 0.48,
        );
    }
    eyes(k, vec3(0., 0.711, 0.294), 0.11, 0.075);
    k.round(vec3(0., 0.61, 0.294), 0.074, INK);
}

fn orange_friend(k: &mut Kit) {
    let orange = 0xff9538;
    seated(k, orange, BLUE);
    k.round(Vec3::Y * 0.73, 0.58, orange);
    for s in SIDES {
        k.roll(
            vec3(s * 0.067, 1.08, 0.),
            vec3(0.043, 0.27, 0.044),
            INK,
            s * 0.37,
        );
        k.round(vec3(s * 0.022, 1.21, 0.), 0.1, orange);
    }
    eyes(k, vec3(0., 0.83, 0.25), 0.09, 0.078);
    k.oval(vec3(0., 0.675, 0.26), vec3(0.39, 0.214, 0.12), INK);
    k.heart(vec3(0., 0.64, 0.322), 0.106, PINK);
}

fn chick(k: &mut Kit) {
    k.round(Vec3::Y * 0.37, 0.72, WHITE);
    eyes(k, vec3(0., 0.47, 0.312), 0.145, 0.09);
    k.oval(vec3(0., 0.404, 0.36), vec3(0.177, 0.113, 0.135), 0xff9240);
    for s in SIDES {
        k.roll(
            vec3(s * 0.365, 0.33, 0.),
            vec3(0.24, 0.096, 0.12),
            WHITE,
            -s * 0.37,
        );
    }
    k.block(vec3(0.05, 0.2, 0.32), vec3(0.122, 0.088, 0.045), PETAL);
    k.round(vec3(0.05, 0.256, 0.337), 0.054, BERRY);
}

fn cat(k: &mut Kit) {
    k.oval(Vec3::Y * 0.35, vec3(0.81, 0.66, 0.84), BLUSH);
    for s in SIDES {
        k.form(
            k.cone.clone(),
            vec3(s * 0.25, 0.65, 0.09),
            vec3(0.235, 0.315, 0.235),
            BLUSH,
            Quat::from_rotation_z(-s * 0.31),
        );
        k.round(vec3(s * 0.177, 0.386, 0.35), 0.21, 0x52cbe9);
        k.round(vec3(s * 0.22, 0.08, 0.17), 0.16, BLUSH);
    }
    eyes(k, vec3(0., 0.405, 0.385), 0.177, 0.172);
    k.round(vec3(0., 0.323, 0.426), 0.042, BERRY);
    k.roll(vec3(0., 0.6, 0.262), vec3(0.241, 0.13, 0.106), PINK, 0.49);
}

fn bird(k: &mut Kit) {
    k.oval(vec3(0., 0.205, 0.), vec3(0.44, 0.42, 0.55), 0xf9d799);
    k.round(vec3(0., 0.348, 0.136), 0.34, HONEY);
    for s in SIDES {
        k.oval(
            vec3(s * 0.185, 0.238, -0.044),
            vec3(0.143, 0.236, 0.39),
            0x9d6947,
        );
    }
    eyes(k, vec3(0., 0.387, 0.276), 0.085, 0.055);
    k.oval(vec3(0., 0.33, 0.35), vec3(0.086, 0.08, 0.195), GOLD);
}
