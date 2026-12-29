//! Fussel, Luna and her wool at the Heart Tree. Where they are and how they feel
//! is decided in luna.rs, the models come from art/schatten and art/freunde.
use super::*;
use crate::{garden, props::Mood};

/// Pieces of the thread on the grass
const THREAD: usize = 64;
const WOOL: u32 = 0xef4a82;

#[derive(Component)]
pub(crate) enum Cast {
    Fussel,
    Blossom,
    Luna,
    Loop,
    Wool,
    Thread(usize),
    /// Luna's ball of wool in the garden
    Left,
}
/// The model below its place, with a face
#[derive(Component)]
pub(crate) enum Face {
    Fussel,
    Luna,
}

fn place(k: &mut Kit, part: Cast) -> Entity {
    let e = k.group("herzbaum.luna", Vec3::ZERO);
    k.commands.entity(e).insert((part, Visibility::Hidden));
    e
}

pub(super) fn build(k: &mut Kit) {
    for (part, name, face) in [
        (Cast::Fussel, "Fussel", Face::Fussel),
        (Cast::Luna, "Luna", Face::Luna),
    ] {
        place(k, part);
        let e = k.prop(name, Transform::IDENTITY);
        k.commands.entity(e).insert((face, Mood::default()));
    }
    place(k, Cast::Blossom);
    k.prop(passage::blossom(crate::luna::MISSING), Transform::IDENTITY);
    for part in [Cast::Wool, Cast::Left] {
        place(k, part);
        k.prop("Wollknäuel", Transform::IDENTITY);
    }
    k.stuff = "filz";
    place(k, Cast::Loop);
    k.form(k.ring.clone(), Vec3::ZERO, Vec3::ONE, WOOL, Quat::IDENTITY);
    for i in 0..THREAD {
        place(k, Cast::Thread(i));
        k.oval(Vec3::ZERO, Vec3::ONE, WOOL);
    }
    k.parent = None;
}

pub(crate) fn animate(
    game: Res<Journey>,
    menu: Res<crate::Menu>,
    fixed: Res<Time<Fixed>>,
    mut parts: Query<(&Cast, &mut Transform, &mut Visibility)>,
    mut faces: Query<(&Face, &mut Mood)>,
) {
    let ahead = if menu.page == crate::controls::Page::Playing {
        fixed.overstep_fraction()
    } else {
        0.
    };
    let (fussel, luna) = (game.fussel(ahead), game.professor(ahead));
    for (part, mut t, mut visible) in &mut parts {
        let place = match *part {
            Cast::Fussel => fussel.map(|p| p.transform()),
            Cast::Luna => luna.map(|p| p.transform()),
            Cast::Blossom => game.stolen_blossom(ahead),
            Cast::Loop => game.loop_of_wool(ahead),
            Cast::Wool => game.wool(ahead),
            Cast::Thread(i) => game.thread(i, THREAD, ahead),
            Cast::Left => (game.outside() && !game.at_tree() && !game.passage.glade).then(|| {
                Transform::from_translation(
                    garden::LUNA + vec3(0.52, crate::luna::BALL + 0.02, 0.42),
                )
            }),
        };
        visible.set_if_neq(if place.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(place) = place {
            *t = place;
        }
    }
    for (face, mut mood) in &mut faces {
        let pose = match face {
            Face::Fussel => fussel,
            Face::Luna => luna,
        };
        if let Some(pose) = pose {
            *mood = pose.mood;
        }
    }
}
