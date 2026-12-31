//! Explicit local authoring loop. No watcher or file IO in normal gameplay.
use super::*;
use crate::Journey;
use crate::{Menu, Profiles};
use std::path::Path;

fn replace(current: &mut Arc<Book>, root: &Path, shared: &str, home: &str) -> Result<(), String> {
    let candidate = Book::parse(shared, home)?;
    assets::check(&root.join("assets"), &candidate)?;
    *current = Arc::new(candidate);
    Ok(())
}

fn reload(current: &mut Arc<Book>) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |file: &str, id: &str| {
        std::fs::read_to_string(root.join(file)).map_err(|e| format!("{file} [{id}] {e}"))
    };
    replace(
        current,
        root,
        &read(SHARED, "Heartstone")?,
        &read(HOME, "Garden")?,
    )
}

pub(crate) fn inspect(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Journey>,
    menu: Res<Menu>,
    profiles: Res<Profiles>,
    mut live: Local<Option<Arc<Book>>>,
    mut pending: Local<bool>,
) {
    let current = live.get_or_insert_with(|| game.content.clone());
    // A held action must cross its original threshold exactly once.
    *pending |= keys.just_pressed(KeyCode::F9);
    if *pending && game.magic.press.is_none() && game.goal != crate::movement::Goal::Hug {
        *pending = false;
        match reload(current) {
            Ok(()) => eprintln!("Heartstone + Garden geladen"),
            Err(e) => eprintln!("Änderung verworfen – {e}"),
        }
    }
    // A profile resume reconstructs Journey. Keep the last validated authoring data.
    if !Arc::ptr_eq(current, &game.content) {
        game.content = current.clone();
    }
    if keys.just_pressed(KeyCode::F8) {
        let stone = &current.stone;
        eprintln!(
            "Garden {:?}, Tick {}, {:?}, Eingabe {}, Testprofil {}, Speicherhinweis {}, Herzen {:07b}, Lumies {:03b}, Hinweis {:?}, Kamera {:?}, Heartstone {} / {} m bei {} Ticks, Dauer {}, Welle {:?}, Modell {}, Zugriff {:?}, Szene {:?}, Luna {}, Tor {}",
            game.location(),
            game.tick,
            game.goal,
            menu.device(&profiles).label(),
            profiles.active + 1,
            profiles.notice().is_some(),
            game.magic.hearts,
            game.lumies.saved,
            game.garden_hint(),
            current.camera,
            stone.tap.radius,
            stone.charged.radius,
            stone.charge_ticks,
            stone.duration,
            game.heart.pulse,
            stone.actor.model,
            game.access,
            game.scene(),
            game.passage.luna,
            game.passage.gate
        );
    }
}

#[test]
fn reload_is_atomic_and_preserves_a_cast_and_progress() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut game = Journey::checkpoint(true);
    game.player.feet = crate::garden::CAPS[1];
    game.wave(false);
    assert!(game.lumies.portal_ready());
    let saved = game.lumies.saved;
    let mut profile = Profiles::default();
    profile.remember_garden(game.magic.hearts, saved, &game.passage);
    let before = serde_json::to_vec(&profile).unwrap();
    let shared = STONE.replace("3.0", "3.25").replace("Schick", "Sende");
    let home = GARDEN.replace("5.05", "5.20");
    replace(&mut game.content, root, &shared, &home).unwrap();
    let good = game.content.clone();
    assert_eq!(good.camera.y, 5.2);
    assert_eq!(good.stone.tap.radius, 3.25);
    assert!(good.text(Line::BubbleWave).starts_with("Sende"));
    assert_eq!(game.heart.pulse.unwrap().mode.radius, 3.);
    let err = replace(
        &mut game.content,
        root,
        STONE,
        &home.replace("ReturnAt", "Lost"),
    )
    .unwrap_err();
    assert!(err.contains("Lost") && err.contains(HOME), "{err}");
    assert!(replace(&mut game.content, &root.join("missing"), STONE, GARDEN).is_err());
    assert!(Arc::ptr_eq(&good, &game.content));
    assert_eq!(game.lumies.saved, saved);
    profile.remember_garden(game.magic.hearts, game.lumies.saved, &game.passage);
    assert_eq!(serde_json::to_vec(&profile).unwrap(), before);
    assert!(
        serde_json::from_slice::<Profiles>(&before)
            .unwrap()
            .resume()
            .lumies
            .portal_ready()
    );
    game.tick += 100;
    game.wave(false);
    assert_eq!(game.heart.pulse.unwrap().mode.radius, 3.25);
}

#[test]
fn inspection_defers_reload_until_the_active_gesture_ends() {
    use crate::movement::Goal;
    for hug in [false, true] {
        let mut game = Journey::checkpoint(true);
        game.content = Arc::new(
            Book::parse(
                &STONE.replace("charge_ticks: 65", "charge_ticks: 90"),
                GARDEN,
            )
            .unwrap(),
        );
        if hug {
            game.goal = Goal::Hug;
        } else {
            game.magic.press = Some(game.tick);
        }
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::F9);
        keys.press(KeyCode::F8);
        let mut app = App::new();
        app.insert_resource(game)
            .insert_resource(keys)
            .init_resource::<Menu>()
            .init_resource::<Profiles>()
            .add_systems(PreUpdate, inspect);
        app.update();
        assert_eq!(
            app.world().resource::<Journey>().content.stone.charge_ticks,
            90
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        {
            let mut game = app.world_mut().resource_mut::<Journey>();
            game.goal = Goal::Follow;
            game.magic.press = None;
        }
        app.update();
        assert_eq!(
            app.world().resource::<Journey>().content.stone.charge_ticks,
            65
        );
    }
}
