mod actors;
mod controls;
mod enchantment;
mod garden;
mod heart;
mod jump;
mod look;
mod lumies;
mod movement;
mod play;
#[cfg(feature = "playtest")]
mod playtest;
mod portal;
mod room;
mod settings;
mod ui;
mod view;
mod voice;

use avian3d::prelude::PhysicsPlugins;
use bevy::prelude::*;
use controls::{Actions, Menu};
use movement::Journey;
use settings::Profiles;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Leonie & Ina – Das Geheimnis der Zaubersteine".into(),
            resolution: (1280, 800).into(),
            ..default()
        }),
        ..default()
    }))
    .add_plugins(PhysicsPlugins::default())
    .insert_resource(Time::<Fixed>::from_hz(100.0))
    .insert_resource(Profiles::load())
    .init_resource::<Journey>()
    .init_resource::<Menu>()
    .init_resource::<Actions>()
    .add_plugins((
        controls::Controls,
        movement::Movement,
        view::Presentation,
        actors::Actors,
        ui::Interface,
        voice::Voices,
    ))
    .add_systems(Startup, room::build)
    .add_systems(
        Update,
        (
            room::garden_sky,
            room::outdoors::animate,
            room::enchanted::animate,
            room::passage::animate,
        ),
    );
    #[cfg(feature = "playtest")]
    app.add_systems(PostStartup, playtest::prepare_capture)
        .add_systems(Last, playtest::check_hug)
        .add_systems(
            PreUpdate,
            playtest::drive
                .after(bevy::input::InputSystems)
                .before(controls::read_mouse),
        );
    #[cfg(feature = "playtest")]
    if std::env::var_os("LEONIE_ROOM_TEST").is_some() {
        app.add_systems(
            PostUpdate,
            playtest::inspect_room.before(TransformSystems::Propagate),
        );
    }
    app.run();
}
