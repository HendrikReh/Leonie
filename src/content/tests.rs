use super::*;
use std::path::Path;

#[test]
fn packaged_assets_and_ids() {
    let book = packaged().unwrap();
    assets::check(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"), book).unwrap();
    assert_eq!(book.text(Line::BubbleWave), Line::BubbleWave.text());
    assert_eq!(book.camera, garden::GARDEN_VIEW);
    assert!(!safe_spawn(garden::TREE.with_y(0.01)));
    assert!(!safe_spawn(garden::CAPS[0].with_y(0.01)));
    assert!(!safe_spawn(Vec3::splat(100.)));
    assert!(!safe_spawn(Vec3::NAN));
}

#[test]
fn invalid_packages_identify_the_file_and_id() {
    for (old, new) in [
        ("schema: 1", "schema: 2"),
        ("id: GardenWonder", "id: FipsBubble"),
        ("Magic", "MissingClip"),
        ("Grip.R", "LostGrip"),
        ("Leonie.glb", "Missing.glb"),
        ("Wake", "Walk"),
        ("Wave.ogg", "Wave.png"),
        ("radius: 3.0", "radius: NaN"),
    ] {
        let message = Book::parse(&STONE.replace(old, new), GARDEN).err().unwrap();
        assert!(
            message.contains(SHARED) && message.contains("Heartstone"),
            "{message}"
        );
    }
    for (old, new) in [
        ("schema: 1", "schema: 2"),
        ("ReturnAt", "Unsafe"),
        ("BubbleWave", "Unknown"),
        ("Heartstone", "Unknown"),
        ("requires: [Luna]", "requires: [Gate]"),
        ("requires: [Landing]", "requires: []"),
        ("RescueFips", "Cross"),
        ("reward: Fips", "reward: Luna"),
        ("5.05", "55.0"),
    ] {
        let message = Book::parse(STONE, &GARDEN.replace(old, new)).err().unwrap();
        assert!(
            message.contains(HOME) && message.contains("Garden"),
            "{message}"
        );
    }
    let missing = STONE.replace(
        &STONE[STONE.find("(id: BubbleWave").unwrap()..STONE.find(")],").unwrap() + 1],
        "",
    );
    assert!(
        Book::parse(&missing, GARDEN)
            .err()
            .unwrap()
            .contains("BubbleWave")
    );
}

#[test]
fn german_copy_is_independent_of_identity() {
    let changed = Book::parse(&STONE.replace("Schick", "Sende"), GARDEN).unwrap();
    assert!(changed.text(Line::BubbleWave).starts_with("Sende"));
    assert_eq!(changed.stone.id, packaged().unwrap().stone.id);
    assert_eq!(changed.stone.lines[0].id, Prompt::BubbleWave);
}

#[test]
fn fips_wins_a_shared_cast_and_rewards_stay_unique() {
    use crate::{Journey, enchantment::Wonder, lumies::BUBBLE};
    let mut game = Journey::checkpoint(true);
    game.player.feet = BUBBLE.with_y(0.01) + Vec3::Z * 1.65;
    assert_eq!(game.aim(true), Some(Wonder::Flowers));
    assert!(game.aim_fips(true));
    game.wave(true);
    assert!(game.lumies.portal_ready());
    assert_eq!(game.magic.hearts, 0);
    game.tick += 300;
    game.wave(true);
    let hearts = game.magic.hearts;
    assert_eq!(hearts, 1);
    game.tick += 310;
    game.wave(true);
    assert_eq!((game.magic.hearts, game.lumies.saved), (hearts, 1));
}

#[test]
fn picnic_can_charge_before_the_hug_ends() {
    let charge = |ticks| {
        Book::parse(
            &STONE.replace("charge_ticks: 65", &format!("charge_ticks: {ticks}")),
            GARDEN,
        )
    };
    assert!(charge(160).is_ok());
    assert!(charge(161).is_err());
}

#[test]
fn padded_tree_uses_the_same_range_for_hint_and_bloom() {
    let mut game = crate::Journey::checkpoint(true);
    game.content = Arc::new(
        Book::parse(
            &STONE.replace(
                "HeartTree, shape: Disc, sight: false, padding: 0.0",
                "HeartTree, shape: Disc, sight: false, padding: 0.5",
            ),
            GARDEN,
        )
        .unwrap(),
    );
    game.passage.route = crate::location::Route::Island;
    game.player.feet = crate::portal::TREE + Vec3::Z * 3.25;
    assert_eq!(game.garden_hint(), Some(Line::WakeTree));
    game.wave(false);
    assert!(game.passage.bloomed);
}
