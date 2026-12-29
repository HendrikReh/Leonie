//! Models and solid bodies of the playground. What moves here only follows the
//! state in the parent module.
use super::{
    ARCH, ARCH_TURN, CHUTE, CHUTE_STEP, DECK, DECK_HALF, NET_FOOT, NET_X, POLE, Play, RAIL_LONG,
    RAIL_Z, SAND, SAND_TOP, SEAT, SWING, TOWER, chute, pivot,
    sand::{BAKE, BOWL, Cake, DIG, MOULDS, TREASURES, mould_way, shelf},
};
use crate::{Journey, garden, heart::ease, props::Prop, view::Presenting};
use avian3d::prelude::*;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub struct Playing;
impl Plugin for Playing {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, (present, cakes).after(Presenting));
    }
}

const TOOLS: [&str; 1 + MOULDS.len()] = [
    "Schaufel",
    "Förmchen1",
    "Förmchen2",
    "Förmchen3",
    "Förmchen4",
    "Förmchen5",
    "Förmchen6",
];
const CAKES: [&str; MOULDS.len()] = [
    "Sandkuchen1",
    "Sandkuchen2",
    "Sandkuchen3",
    "Sandkuchen4",
    "Sandkuchen5",
    "Sandkuchen6",
];
const DECOS: [&str; 4] = ["Zier1", "Zier2", "Zier3", "Zier4"];
const FOUND: [&str; TREASURES.len()] = [
    "Schatz1", "Schatz2", "Schatz3", "Schatz4", "Schatz5", "Schatz6",
];
const HOLES: usize = 10;

#[derive(Component)]
enum Toy {
    Seat(usize),
    Tool(usize),
    Hole(usize),
    Treasure(usize),
}
#[derive(Component)]
struct Baked;

/// Solid boxes and bodies, everything that is too high to step on
pub(crate) fn solids() -> Vec<(Collider, Transform)> {
    let mut all = vec![];
    let mut block = |at: Vec3, size: Vec3, turn: f32| {
        all.push((
            Collider::cuboid(size.x, size.y, size.z),
            Transform::from_translation(at).with_rotation(Quat::from_rotation_z(turn)),
        ));
    };
    // The meadow
    block(garden::at(16.5, -0.16, 0.7), vec3(13.4, 0.32, 13.4), 0.);
    // Below the deck there is a little house. It leaves room to walk between its
    // wall and the pole.
    block(
        TOWER.with_y(DECK * 0.5 - 0.03),
        vec3(2.2, DECK - 0.06, 1.9),
        0.,
    );
    let deck = |x: f32, z: f32| TOWER + vec3(x, DECK, z);
    let (w, d) = (DECK_HALF.x, DECK_HALF.y);
    for (x, z) in [(-w, -d), (w, -d), (-w, d), (w, d)] {
        block(deck(x, z) + Vec3::Y, vec3(0.16, 2., 0.16), 0.);
    }
    // Rails with a gap for every way down
    let high = 0.55;
    let mut rail = |x0: f32, z0: f32, x1: f32, z1: f32| {
        let (a, b) = (deck(x0, z0), deck(x1, z1));
        let size = (b - a).abs() + vec3(0.08, high, 0.08);
        block((a + b) * 0.5 + Vec3::Y * high * 0.5, size, 0.);
    };
    rail(-w, -d, w, -d);
    rail(-w, -d, -w, -0.62);
    rail(-w, 0.62, -w, d);
    rail(-w, d, -0.98, d);
    rail(-0.22, d, 0.08, d);
    rail(1.12, d, w, d);
    rail(w, 0.05, w, 0.12);
    // Legs of the swing and the end of the rails
    for z in [-1.8, 1.8] {
        for (x, lean) in [(-0.46, -0.32), (0.46, 0.32)] {
            block(
                SWING.with_y(1.35) + vec3(x, 0., z),
                vec3(0.12, 2.85, 0.12),
                lean,
            );
        }
    }
    let end = TOWER.x + w + 0.28 + RAIL_LONG + 0.42;
    for z in [-0.27, 0.27] {
        block(
            vec3(end, 1.35, TOWER.z + RAIL_Z + z),
            vec3(0.12, 2.7, 0.12),
            0.,
        );
    }
    // Both posts of the arch
    let side = Quat::from_rotation_y(ARCH_TURN) * Vec3::X;
    for s in [-1.05, 1.05] {
        all.push((
            Collider::cylinder(0.15, 2.4),
            Transform::from_translation(ARCH + side * s + Vec3::Y * 1.2),
        ));
    }
    all.push((
        Collider::cylinder(0.03, DECK + 1.6),
        Transform::from_translation(TOWER + vec3(POLE.x, (DECK + 1.6) * 0.5, POLE.y)),
    ));
    // Pole of the parasol and the little bench for the treasures
    all.push((
        Collider::cylinder(0.05, 2.),
        Transform::from_translation(SAND + vec3(2.37, 1., -1.80)),
    ));
    all.push((
        Collider::cuboid(1.4, 0.32, 0.26),
        Transform::from_translation(BOWL.with_y(0.16)),
    ));
    // Below the net and the slide nobody can walk through.
    let hull = |points: Vec<Vec3>| Collider::convex_hull(&points).expect("a solid wedge");
    let mut net = vec![];
    for x in [NET_X - 0.42, NET_X + 0.42] {
        net.extend([
            vec3(x, 0., d),
            vec3(x, DECK - 0.2, d),
            vec3(x, 0., NET_FOOT - 0.42),
        ]);
    }
    all.push((hull(net), Transform::from_translation(TOWER)));
    for i in 0..CHUTE.len() - 1 {
        let (a, b) = (i as f32 * CHUTE_STEP, (i + 1) as f32 * CHUTE_STEP);
        // Well below the surface, so only the soft floor carries her there.
        let (ya, yb) = (chute(a) - 0.16, chute(b) - 0.16);
        if ya.min(yb) < 0.2 {
            break;
        }
        let mut body = vec![];
        for z in [-0.34, 0.34] {
            body.extend([
                vec3(-w - a, 0., z),
                vec3(-w - a, ya, z),
                vec3(-w - b, 0., z),
                vec3(-w - b, yb, z),
            ]);
        }
        all.push((hull(body), Transform::from_translation(TOWER)));
    }
    all
}

fn spawn(mut commands: Commands) {
    for (body, place) in solids() {
        commands.spawn((RigidBody::Static, body, place));
    }
    let ground = |p: Vec3| p.with_y(0.);
    for (name, place) in [
        ("Spielwiese", Transform::from_translation(garden::ORIGIN)),
        (
            "Rosenbogen",
            Transform::from_translation(ARCH).with_rotation(Quat::from_rotation_y(ARCH_TURN)),
        ),
        (
            "Schaukelgestell",
            Transform::from_translation(ground(SWING)),
        ),
        ("Spielturm", Transform::from_translation(TOWER)),
        ("Wellenrutsche", Transform::from_translation(TOWER)),
        ("Sandkasten", Transform::from_translation(SAND)),
        ("Schatzschale", Transform::from_translation(BOWL)),
    ] {
        commands.spawn((Prop(name), place, Visibility::Inherited));
    }
    for i in 0..2 {
        commands.spawn((
            Prop(["Schaukelsitz1", "Schaukelsitz2"][i]),
            Toy::Seat(i),
            Transform::from_translation(pivot(i)),
            Visibility::Inherited,
        ));
    }
    let mut hidden = |name, toy| {
        commands.spawn((Prop(name), toy, Transform::default(), Visibility::Hidden));
    };
    for (i, name) in TOOLS.into_iter().enumerate() {
        hidden(name, Toy::Tool(i));
    }
    for (i, name) in FOUND.into_iter().enumerate() {
        hidden(name, Toy::Treasure(i));
    }
    for i in 0..HOLES {
        hidden("Kuhle", Toy::Hole(i));
    }
}

/// Up in an arc, once around, a moment for everybody to see it, then to the bowl
pub fn treasure_way(i: usize, from: Vec3, hero: Vec3, age: f32) -> Transform {
    let above = hero + vec3(0., 1.72, 0.12);
    let up = ease(age, 0., 0.55);
    let home = ease(age, 1.75, 2.55);
    let at = from.lerp(above, up) + Vec3::Y * 0.5 * up * (1. - up);
    let at = at.lerp(shelf(i), home) + Vec3::Y * 1.1 * home * (1. - home);
    Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y((1. - home) * age * TAU * 0.8))
        .with_scale(Vec3::splat(1. + 0.9 * up * (1. - home)))
}

fn present(
    game: Res<Journey>,
    fixed: Res<Time<Fixed>>,
    mut toys: Query<(&Toy, &mut Transform, &mut Visibility)>,
) {
    if !game.outside() || game.passage.island {
        return;
    }
    let part = fixed.overstep_fraction();
    let now = (game.tick as f32 + part) * 0.01;
    let play = &game.playground;
    let sand = &play.sand;
    let work = game.play_ride().filter(|r| r.kind.digs());
    let spot = sand.spot.map(|s| SAND + vec3(s.x, SAND_TOP, s.y));
    for (toy, mut t, mut visible) in &mut toys {
        let mut show = true;
        match *toy {
            Toy::Seat(i) => {
                let p = play.swings[i];
                // Between two ticks of the clock like Leonie herself
                let angle = p.angle - p.rate * 0.01 * (1. - part);
                t.rotation = Quat::from_rotation_z(angle);
            }
            Toy::Tool(i) => {
                show = false;
                if let Some(spot) = spot
                    && i == sand.tool
                    && game.friends.held.is_none()
                {
                    match work.map(|r| (r.kind, r.age as f32 + part)) {
                        Some((Play::Bake, age)) if i > 0 => {
                            let (up, turn) = mould_way(age);
                            let gone = ease(age, BAKE as f32 - 14., BAKE as f32);
                            *t = Transform::from_translation(spot + Vec3::Y * up)
                                .with_rotation(Quat::from_rotation_z(turn))
                                .with_scale(Vec3::splat(1. - gone));
                            show = gone < 1.;
                        }
                        Some((Play::Dig, age)) => {
                            // Three scoops to the side
                            let u = (age / DIG as f32 * 3.).min(2.999).fract();
                            let dip = (u * PI).sin();
                            *t = Transform::from_translation(
                                spot + vec3(0.12 * (1. - u), 0.30 - 0.26 * dip, 0.05),
                            )
                            .with_rotation(
                                Quat::from_rotation_y(game.yaw)
                                    * Quat::from_rotation_x(0.9 - 1.5 * u),
                            );
                            show = true;
                        }
                        None if game.grounded => {
                            // The chosen tool waits above the marked spot.
                            let free = sand.cake().is_none();
                            *t = Transform::from_translation(
                                spot + Vec3::Y * (0.50 + 0.035 * (now * 2.4).sin()),
                            )
                            .with_rotation(
                                Quat::from_rotation_y(now * 0.9)
                                    * Quat::from_rotation_z(if i == 0 { 0.5 } else { 0.22 }),
                            )
                            .with_scale(Vec3::splat(0.86));
                            show = free;
                        }
                        _ => {}
                    }
                }
            }
            Toy::Hole(i) => {
                show = false;
                if let Some((at, tick)) = sand.holes.iter().rev().nth(i) {
                    let age = (game.tick - tick) as f32 * 0.01;
                    let size = ease(age, 0., 0.25) * (1. - ease(age, 11., 15.));
                    *t = Transform::from_translation(SAND + vec3(at.x, SAND_TOP, at.y))
                        .with_rotation(Quat::from_rotation_y(at.x * 7.))
                        .with_scale(vec3(1., size.max(0.01), 1.));
                    show = size > 0.01;
                }
            }
            Toy::Treasure(i) => {
                show = sand.has(i);
                let place = Transform::from_translation(shelf(i));
                *t = match sand.treasure {
                    Some((k, tick)) if k == i && game.tick < tick + 256 => {
                        let from = spot.unwrap_or(place.translation);
                        let age = (game.tick - tick) as f32 * 0.01 + part * 0.01;
                        treasure_way(i, from, game.feet, age)
                    }
                    _ => place,
                };
            }
        }
        visible.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The models of one cake and of its decoration
struct Slot {
    cake: Cake,
    body: Entity,
    deco: Option<Entity>,
}

/// Cakes come and go, their models follow.
fn cakes(
    mut commands: Commands,
    game: Res<Journey>,
    mut slots: Local<Vec<Slot>>,
    mut bodies: Query<&mut Transform, With<Baked>>,
) {
    let wanted = &game.playground.sand.cakes;
    let same = |a: &Cake, b: &Cake| a.at == b.at && a.mould == b.mould && a.born == b.born;
    slots.retain(|slot| {
        let stays = wanted.iter().any(|c| same(c, &slot.cake));
        if !stays {
            commands.entity(slot.body).despawn();
        }
        stays
    });
    for cake in wanted {
        let slot = match slots.iter_mut().position(|s| same(&s.cake, cake)) {
            Some(i) => &mut slots[i],
            None => {
                let body = commands
                    .spawn((
                        Baked,
                        Prop(CAKES[cake.mould as usize]),
                        Transform::from_translation(cake.place())
                            .with_rotation(Quat::from_rotation_y(cake.at.x * 0.9)),
                        Visibility::Inherited,
                    ))
                    .id();
                slots.push(Slot {
                    cake: Cake { deco: 0, ..*cake },
                    body,
                    deco: None,
                });
                slots.last_mut().unwrap()
            }
        };
        if slot.cake.deco != cake.deco {
            if let Some(old) = slot.deco.take() {
                commands.entity(old).despawn();
            }
            if cake.deco > 0 {
                slot.deco = Some(
                    commands
                        .spawn((
                            Prop(DECOS[cake.deco as usize - 1]),
                            ChildOf(slot.body),
                            Transform::from_xyz(0., top(cake.mould), 0.),
                            Visibility::Inherited,
                        ))
                        .id(),
                );
            }
        }
        slot.cake = *cake;
        if let Ok(mut t) = bodies.get_mut(slot.body) {
            // It trembles when she brushes past, and hops with its decoration.
            let age = |tick: u64| (game.tick.saturating_sub(tick)) as f32 * 0.01;
            let near = (1. - cake.place().distance(game.feet) / 0.42).clamp(0., 1.);
            let shake = near * (game.tick as f32 * 0.31).sin() * game.speed.min(1.) * 0.10;
            let hop = if cake.dressed > 0 && age(cake.dressed) < 0.6 {
                0.16 * (age(cake.dressed) * PI / 0.3).sin() * (1. - age(cake.dressed) / 0.6)
            } else {
                0.
            };
            t.scale = vec3(1. - hop * 0.5 + shake, 1. + hop, 1. - hop * 0.5 - shake);
        }
    }
}
/// Height of the cakes, in the order of the moulds
const TOPS: [f32; MOULDS.len()] = [0.17, 0.17, 0.17, 0.34, 0.24, 0.23];
pub fn top(mould: u8) -> f32 {
    TOPS[mould as usize]
}

/// Middle between both seats, for the camera
pub fn swing_middle() -> Vec3 {
    SWING.with_y(1.35) + Vec3::Z * SEAT * 0.2
}
