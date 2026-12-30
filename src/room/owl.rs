//! The owl that comes off its sheet over the bed. What it does is decided in
//! owl.rs, the model comes from art/eule.
use super::*;
use crate::{
    motes::Halo,
    owl::{EYES, NECK, PAPER},
    props::Mood,
};

#[derive(Component)]
pub(crate) enum Plume {
    Body,
    Head,
    /// Eyelids and shimmer of the picture on the wall
    Lids,
    Glow,
}

pub(super) fn build(k: &mut Kit) {
    k.parent = None;
    let room = k.group("eule", Vec3::ZERO);
    k.commands.entity(room).insert(home::Section::Bedroom);
    let part = |k: &mut Kit, parent: Entity, part: Plume, at: Vec3| {
        k.parent = Some(parent);
        let e = k.group("eule.teil", at);
        k.commands
            .entity(e)
            .insert((part, Visibility::Hidden, ChildOf(parent)));
        e
    };
    let body = part(k, room, Plume::Body, PAPER);
    let e = k.prop("Eule", Transform::IDENTITY);
    k.commands.entity(e).insert(Mood::default());
    part(k, body, Plume::Head, Vec3::Y * NECK);
    let e = k.prop("Eulenkopf", Transform::IDENTITY);
    k.commands.entity(e).insert(Mood::default());
    part(k, room, Plume::Lids, PAPER);
    k.prop("Eulenlider", Transform::IDENTITY);
    let glow = part(k, room, Plume::Glow, PAPER + Vec3::Z * 0.12);
    k.commands.entity(glow).insert(Halo {
        color: glide::GOLD,
        size: 0.95,
        strength: 0.,
    });
    k.parent = None;
}

type Feathered<'w> = (
    &'w Plume,
    &'w mut Transform,
    &'w mut Visibility,
    Option<&'w mut Halo>,
    Option<&'w Children>,
);

pub(crate) fn animate(
    game: Res<Journey>,
    menu: Res<crate::Menu>,
    fixed: Res<Time<Fixed>>,
    mut plumes: Query<Feathered>,
    mut moods: Query<&mut Mood>,
) {
    // The start screen shows the room before the story.
    let here = !menu.at_title();
    let ahead = if !menu.at_title() {
        fixed.overstep_fraction()
    } else {
        0.
    };
    let bird = game.bird(ahead).filter(|_| here);
    let blink = if here { game.paper_blink(ahead) } else { 0. };
    let shine = if here { game.paper_glow(ahead) } else { 0. };
    for (plume, mut t, mut visible, halo, children) in &mut plumes {
        let shown = match plume {
            Plume::Body | Plume::Head => bird.is_some(),
            Plume::Lids => blink > 0.02,
            Plume::Glow => shine > 0.,
        };
        visible.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(mut halo) = halo {
            halo.strength = 0.20 * shine;
        }
        match (plume, bird) {
            (Plume::Body, Some(bird)) => *t = bird.place,
            (Plume::Head, Some(bird)) => t.rotation = bird.head,
            (Plume::Lids, _) => {
                // They come down from the upper edge of the eyes.
                t.translation = PAPER + vec3(0., (EYES + 0.06) * (1. - blink), 0.066);
                t.scale.y = blink.max(0.02);
            }
            _ => {}
        }
        if let Some(bird) = bird {
            for child in children.into_iter().flatten() {
                if let Ok(mut mood) = moods.get_mut(*child) {
                    *mood = Mood {
                        arms: bird.wings,
                        shut: bird.shut,
                        ..default()
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::{Page, pause_clock};
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use std::time::Duration;

    #[test]
    fn pause_mid_blink_keeps_fractional_pose() {
        let mut game = Journey::checkpoint(true);
        game.feet = crate::movement::SPAWN;
        game.live_owl();
        game.tick += crate::owl::BLINK + 3;
        assert_ne!(game.paper_blink(0.), game.paper_blink(0.6));
        let mut app = App::new();
        app.add_plugins(TimePlugin)
            .insert_resource(game)
            .init_resource::<crate::Menu>()
            .insert_resource(Time::<Fixed>::from_hz(100.))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                16,
            )))
            .add_systems(PreUpdate, pause_clock)
            .add_systems(Update, animate);
        let lids = app
            .world_mut()
            .spawn((Plume::Lids, Transform::default(), Visibility::Inherited))
            .id();
        let mut frame = |page| {
            let mut menu = app.world_mut().resource_mut::<crate::Menu>();
            menu.open(page);
            menu.from_pause = true;
            app.update();
            *app.world().get::<Transform>(lids).unwrap()
        };
        frame(Page::Playing);
        let held = frame(Page::Playing);
        assert_eq!(frame(Page::Pause), held);
        assert_eq!(frame(Page::Options), held);
        assert_eq!(frame(Page::Playing), held);
    }
}
