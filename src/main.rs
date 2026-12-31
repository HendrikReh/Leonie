mod actions;
mod actors;
mod bath;
mod bindings;
mod bricks;
mod climb;
mod clock;
mod content;
mod controls;
mod enchantment;
mod fabric;
mod games;
mod garden;
mod gate;
mod glade;
mod glide;
mod heart;
mod home;
mod homes;
mod intent;
mod jump;
mod location;
mod look;
mod lumies;
mod luna;
mod motes;
mod movement;
mod owl;
mod play;
mod playground;
#[cfg(feature = "playtest")]
mod playtest;
mod portal;
mod props;
mod room;
mod settings;
mod sky;
mod sound;
mod spatial;
pub mod storybook;
mod timeline;
mod title;
mod ui;
mod view;
mod voice;
mod wash;
mod world;

use avian3d::prelude::PhysicsPlugins;
use bevy::{prelude::*, window::RawHandleWrapperHolder};
use controls::{Actions, Menu};
use movement::Journey;
use settings::Profiles;

/// The app for download keeps its files in Contents/Resources beside the program.
/// Everywhere else Bevy looks in the project folder.
fn assets() -> String {
    let bundled = || {
        let program = std::env::current_exe().ok()?.canonicalize().ok()?;
        let folder = program.parent()?.parent()?.join("Resources/assets");
        folder.is_dir().then_some(folder)?.to_str().map(Into::into)
    };
    bundled().unwrap_or_else(|| "assets".into())
}

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--diagnose")) {
        if settings::export_diagnostics().is_err() {
            eprintln!(
                "Export fehlgeschlagen. Prüft den Ordner und verschiebt eine vorhandene Diagnose.txt."
            );
            std::process::exit(2)
        }
        return;
    }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--profile")) {
        if let Err(e) = settings::manage_profiles() {
            eprintln!("Profilverwaltung: {e}");
            std::process::exit(2)
        }
        return;
    }
    if let Err(message) = content::packaged() {
        eprintln!("Ungültiger Spielinhalt: {message}");
        std::process::exit(2)
    }
    let profiles = Profiles::load().unwrap_or_else(|e| {
        eprintln!("Spielstand oder Testordner nicht verfügbar: {e}");
        std::process::exit(2)
    });
    let mut app = App::new();
    let window = WindowPlugin {
        primary_window: Some(Window {
            title: "Leonie & Ina – Das Geheimnis der Zaubersteine".into(),
            resolution: (1280, 800).into(),
            ..default()
        }),
        ..default()
    };
    let files = AssetPlugin {
        file_path: assets(),
        ..default()
    };
    app.add_plugins(DefaultPlugins.set(window).set(files))
        .add_plugins(PhysicsPlugins::default())
        .add_plugins(clock::Clocks)
        .insert_resource(profiles)
        .add_systems(Last, settings::drain_saves)
        .init_resource::<Journey>()
        .init_resource::<Menu>()
        .init_resource::<Actions>()
        .add_plugins((
            controls::Controls,
            movement::Movement,
            view::Presentation,
            actors::Actors,
            fabric::Fabrics,
            glide::Gliding,
            ui::Interface,
            voice::Voices,
            sound::Sounds,
            world::Worlds,
            props::Props,
            sky::Skies,
            motes::Motes,
            bricks::show::Building,
            (playground::show::Playing, games::show::Rounds),
        ))
        .add_systems(Startup, room::build)
        .add_systems(
            Update,
            (
                (room::home::bind, room::home::animate, room::home::live)
                    .chain()
                    .after(view::Presenting),
                room::outdoors::animate,
                room::enchanted::animate,
                room::passage::animate,
                room::blossoms::animate,
                room::luna::animate,
                room::owl::animate,
                (
                    room::crown::animate,
                    room::glade::animate,
                    room::glade::veil,
                ),
                room::lumies::doze,
            ),
        );
    #[cfg(feature = "content-dev")]
    app.add_systems(PreUpdate, content::dev::inspect.after(controls::read_input));
    #[cfg(feature = "playtest")]
    if std::env::var_os("LEONIE_RESIDENCY_TEST").is_some() {
        app.add_systems(Last, props::probe);
    }
    #[cfg(feature = "playtest")]
    app.add_systems(PostStartup, playtest::prepare_capture)
        .add_systems(Last, playtest::check_hug)
        .add_systems(
            PostUpdate,
            playtest::clip.before(TransformSystems::Propagate),
        )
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
    // The gallery and the pictures of the room set up their own scenes behind
    // the title page.
    #[cfg(feature = "playtest")]
    let staged = std::env::var_os("LEONIE_VIEWS").is_none()
        && std::env::var_os("LEONIE_ROOM_TEST").is_none();
    #[cfg(not(feature = "playtest"))]
    let staged = true;
    if staged {
        app.add_plugins(title::Titles);
    }
    #[cfg(feature = "playtest")]
    if std::env::var_os("LEONIE_VIEWS").is_some() {
        app.add_systems(
            PostUpdate,
            playtest::gallery.before(TransformSystems::Propagate),
        );
    }
    // Bevy drops its window references in no fixed order on exit. If the render
    // thread releases the last one, winit closes the window via the main thread,
    // which is itself waiting for the render thread. Keep one until both are done.
    let window = app
        .world_mut()
        .query::<&RawHandleWrapperHolder>()
        .single(app.world())
        .expect("WindowPlugin creates the primary window")
        .clone();
    app.run();
    drop(window);
}

#[cfg(test)]
mod scenario;
