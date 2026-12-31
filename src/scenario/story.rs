//! Exercise the real pause clock and capture phase as well as read-only playback.
use super::*;
use crate::{
    controls::MouseInput,
    play::Toy,
    settings::Progress,
    timeline::Scene::{self, *},
};

const SCENES: [(Scene, u64, u64); 5] = [
    (Awakening, 4650, 3910),
    (Luna, 2500, 2175),
    (MoveIn, 640, 430),
    (Gate, 960, 150),
    (Bear, 1060, 350),
];

fn fixture(scene: Scene) -> (Journey, Profiles) {
    let mut game = Journey::checkpoint(scene != Awakening);
    game.tick = 2000;
    let mut profiles = Profiles::default();
    if scene == Awakening {
        profiles.remember(Progress::Stone);
        game.start_scene();
    } else {
        game.passage.route = crate::location::Route::Island;
        game.passage.bloomed = true;
        game.passage.luna = scene != Luna;
        game.passage.home = matches!(scene, Gate | Bear);
        game.passage.gate = scene == Bear;
        game.passage.dust = 0b101;
        game.lumies.saved = 1;
        game.magic.hearts = 0b10101;
        profiles.remember_garden(game.magic.hearts, game.lumies.saved, &game.passage);
        match scene {
            Luna => {
                game.player.feet = portal::CENTER + vec3(0., 0.01, 0.05);
                game.player.previous = game.player.feet;
                game.heart.companion = game.player.feet + vec3(0.88, 0.58, 0.);
                game.stage_meeting(0);
            }
            MoveIn => game.stage_house(0),
            Gate => game.stage_gate(0),
            Bear => game.stage_hill(0),
            Awakening => unreachable!(),
        }
    }
    assert_eq!(game.elapsed_in(scene), Some(0));
    (game, profiles)
}

#[derive(Debug, PartialEq)]
struct Outcome {
    tick: u64,
    feet: Vec3,
    companion: Vec3,
    yaw: f32,
    goal: crate::movement::Goal,
    flags: [bool; 5],
    hearts: u8,
    saved: u8,
    dust: u8,
}
fn outcome(game: &Journey) -> Outcome {
    let p = &game.passage;
    Outcome {
        tick: game.tick,
        feet: game.player.feet,
        companion: game.heart.companion,
        yaw: game.player.yaw,
        goal: game.goal,
        flags: [game.awake(), p.luna, p.home, p.gate, p.bear],
        hearts: game.magic.hearts,
        saved: game.lumies.saved,
        dust: p.dust,
    }
}

fn tick(app: &mut App, n: u64) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        10,
    )));
    for _ in 0..n {
        app.update();
    }
}

#[test]
fn first_view_interrupt_pause_skip_and_read_only_replay() {
    for (scene, length, mark) in SCENES {
        let (game, profiles) = fixture(scene);
        assert!(profiles.chapter(scene).is_none());
        let before = serde_json::to_vec(&profiles).unwrap();
        let mut app = headless(Route::Garden, SEED);
        app.insert_resource(profiles).insert_resource(game);
        tick(&mut app, mark - 1);
        for at in [mark - 1, mark, mark + 1, length - 1] {
            let time = app.world().resource::<Journey>().elapsed_in(scene).unwrap();
            tick(&mut app, at - time);
            let world = app.world();
            let game = world.resource::<Journey>();
            assert_eq!(game.elapsed_in(scene), Some(at));
            let profiles = world.resource::<Profiles>();
            assert!(!game.skippable(profiles));
            assert_eq!(serde_json::to_vec(profiles).unwrap(), before);
            let disk: Profiles = serde_json::from_slice(&before).unwrap();
            let restored = disk.resume();
            assert!(restored.story.is_none() && !restored.on_stage());
            assert_eq!(restored.awake(), scene != Awakening);
            assert_eq!(restored.passage.island(), scene != Awakening);
            assert!(disk.chapter(scene).is_none());
            assert_eq!(restored.lumies.saved, game.lumies.saved);
            assert_eq!(restored.magic.hearts, game.magic.hearts);
            let pose = outcome(game);
            let caption = game.caption(true);
            let camera = game.story_camera();
            check_pause(&mut app);
            let game = app.world().resource::<Journey>();
            assert_eq!(pose, outcome(game));
            assert_eq!(camera, game.story_camera());
            assert_eq!(caption, game.caption(true));
        }
        tick(&mut app, 1);
        let world = app.world();
        let game = world.resource::<Journey>();
        assert!(game.story.is_none() && !game.on_stage());
        assert_eq!(game.goal, crate::movement::Goal::Follow);
        assert!(game.awake() && game.friends.held.is_none());
        assert!(game.friends.placed[Toy::Ina as usize].is_none());
        let profiles = world.resource::<Profiles>();
        let chapter = profiles.chapter(scene).expect("only now may we skip");
        let saved = serde_json::to_vec(profiles).unwrap();
        let reloaded: Profiles = serde_json::from_slice(&saved).unwrap();
        assert!(reloaded.chapter(scene).is_some());
        for at in [0, mark - 1, mark, mark + 1, length - 1] {
            let (mut another, unseen) = fixture(scene);
            for _ in 0..at {
                another.story_tick();
            }
            assert!(!another.skip_story(&unseen));
            assert!(another.skip_story(&reloaded));
            assert!(!another.skip_story(&reloaded));
            assert_eq!(outcome(&another), outcome(game), "{scene:?} skip {at}");
        }
        for skip in [false, true] {
            let mut reader = chapter.open();
            assert!(reader.camera().is_some());
            for _ in 0..mark {
                assert!(reader.advance());
            }
            if skip {
                reader.skip();
            } else {
                for at in mark + 1..=length {
                    assert_eq!(reader.advance(), at < length);
                }
            }
            assert!(!reader.advance());
            assert!(reader.camera().is_none() && reader.caption(true).is_none());
            assert_eq!(serde_json::to_vec(profiles).unwrap(), saved);
        }
    }
}

#[test]
fn menu_requires_a_completed_scene_and_an_explicit_confirmation() {
    let (game, profiles) = fixture(Awakening);
    let mut app = App::new();
    app.insert_resource(game)
        .insert_resource(profiles)
        .init_resource::<Menu>()
        .init_resource::<Actions>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<MouseInput>()
        .add_systems(PreUpdate, crate::controls::read_input);
    app.world_mut().resource_mut::<Menu>().open(Page::Pause);
    let rows = |app: &App| {
        app.world()
            .resource::<Menu>()
            .entries(app.world().resource::<Profiles>())
    };
    app.update();
    assert_eq!(rows(&app).len(), 4);
    app.world_mut().resource_mut::<Profiles>().progress[0] = Progress::Awake;
    app.update();
    assert_eq!(rows(&app)[4], "Szene überspringen");
    assert_eq!(app.world().resource::<Menu>().cursor, 0);
    app.world_mut().resource_mut::<Menu>().cursor = 4;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.update();
    assert_eq!(app.world().resource::<Menu>().page, Page::Playing);
    assert!(app.world().resource::<Journey>().awake());
}

fn voice_app(game: Journey, profiles: Profiles) -> App {
    let mut app = App::new();
    app.init_resource::<Assets<AudioSource>>()
        .insert_resource(profiles)
        .insert_resource(game)
        .init_resource::<Menu>()
        .add_plugins(crate::voice::Voices);
    app.world_mut().resource_mut::<Menu>().open(Page::Playing);
    app
}
fn playing(app: &mut App) -> Vec<crate::voice::Line> {
    let w = app.world_mut();
    w.query::<&crate::voice::Line>().iter(w).copied().collect()
}
#[test]
fn gate_keeps_hug_until_next_speaker() {
    let (mut game, profiles) = fixture(Gate);
    let run = game.story.take();
    game.tick -= 90;
    let mut app = voice_app(game, profiles);
    app.update();
    let hug = playing(&mut app);
    assert_eq!(hug.len(), 1);
    {
        let mut game = app.world_mut().resource_mut::<Journey>();
        game.tick += 90;
        game.story = run;
    }
    app.update();
    assert_eq!(playing(&mut app), hug);
    for _ in 0..580 {
        app.world_mut().resource_mut::<Journey>().story_tick();
    }
    app.update();
    assert_eq!(playing(&mut app), [crate::voice::Line::WoodGate]);
}

#[test]
fn no_skipped_dialogue_as_gameplay_hint() {
    use crate::voice::Line;
    for (scene, line) in [(Gate, Line::WoodGate), (Luna, Line::ClimbUp)] {
        let (game, mut profiles) = fixture(scene);
        profiles.islands[0].gate = true;
        profiles.islands[0].luna = true;
        let mut app = voice_app(game, profiles);
        app.update();
        app.world_mut()
            .resource_scope(|w, profiles: Mut<Profiles>| {
                assert!(w.resource_mut::<Journey>().skip_story(&profiles))
            });
        app.update();
        assert!(!playing(&mut app).contains(&line), "{scene:?}");
    }
}
#[test]
fn late_speech_enable_keeps_caption_and_waits_for_next_speaker() {
    let (mut game, mut profiles) = fixture(Luna);
    game.tick += 1569;
    profiles.preferences[0].speech = false;
    let mut app = voice_app(game, profiles);
    app.update();
    app.world_mut().resource_mut::<Profiles>().preferences[0].speech = true;
    app.update();
    assert!(app.world().resource::<Journey>().caption(true).is_some());
    assert!(playing(&mut app).is_empty());
    app.world_mut().resource_mut::<Journey>().tick += 1;
    app.update();
    assert_eq!(playing(&mut app), [crate::voice::Line::Professor]);
}

#[test]
fn emergency_return_disposes_the_stage_and_unfinished_reveals() {
    for (scene, _, mark) in SCENES.into_iter().skip(1) {
        let (mut game, profiles) = fixture(scene);
        let before = profiles.islands[0];
        for _ in 0..=mark {
            game.story_tick();
        }
        game.return_to_garden();
        assert!(!game.on_stage() && game.story.is_none());
        let p = &game.passage;
        assert_eq!(
            (p.luna, p.home, p.gate, p.bear),
            (before.luna, before.home, before.gate, before.bear)
        );
    }
}

#[test]
fn every_scene_respects_independent_speech_and_text_and_replays_its_cues() {
    for (scene, length, _) in SCENES {
        let (mut original, mut saved) = fixture(scene);
        while original.story.is_some() {
            original.story_tick();
        }
        saved.remember_garden(
            original.magic.hearts,
            original.lumies.saved,
            &original.passage,
        );
        let chapter = saved.chapter(scene).unwrap();
        for (speech, text) in [(true, true), (false, true), (true, false), (false, false)] {
            let (game, mut profiles) = fixture(scene);
            profiles.preferences[0].speech = speech;
            profiles.preferences[0].text = text;
            profiles.preferences[0].tips = false;
            let mut app = voice_app(game, profiles);
            let mut reader = chapter.open();
            for at in 0..length {
                let game = app.world().resource::<Journey>();
                assert_eq!(game.elapsed_in(scene), Some(at));
                if let Some(cue) = scene.cue(at).filter(|c| c.at == at) {
                    let caption = game.caption(text);
                    assert_eq!(caption, reader.caption(text));
                    assert_eq!(reader.camera(), game.story_camera());
                    assert_eq!(caption.is_some(), text);
                    if let Some(words) = caption {
                        assert!(words.contains(cue.line.text()));
                    }
                    app.update();
                    assert_eq!(
                        playing(&mut app),
                        speech.then_some(cue.line).as_slice(),
                        "{scene:?} {at}"
                    );
                }
                app.world_mut().resource_mut::<Journey>().story_tick();
                assert_eq!(reader.advance(), at + 1 < length);
            }
            assert_eq!(
                outcome(app.world().resource::<Journey>()),
                outcome(&original)
            );
        }
    }
}
