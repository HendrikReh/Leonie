use super::*;

/// Free views for art review: LEONIE_VIEWS="name@eye@focus@place;…" with three
/// numbers each. The place is room, home, asleep, garden, tunnel, bare or island.
/// "bau" shows a town of all parts, "sofa" one in the flat and "truhe" the open
/// chest with Leonie beside it.
/// With the place "walk" the camera of the game looks at Leonie. Then the two
/// points are her feet and yaw, tilt and a glass door (1 is open).
#[allow(clippy::too_many_arguments)]
pub(crate) fn gallery(
    profiles: Res<Profiles>,
    mut commands: Commands,
    mut game: ResMut<Journey>,
    mut frame: Local<usize>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    target: Option<Res<CaptureTarget>>,
    mut exit: MessageWriter<AppExit>,
    pending: Query<(), With<Screenshot>>,
    mut ui: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
    surfaces: Query<&bevy::gltf::GltfMaterialName>,
    time: Res<Time<Real>>,
    mut menu: ResMut<Menu>,
) {
    // More frames per view turn the gallery into a measurement of the load.
    let hold: usize = std::env::var("LEONIE_HOLD").map_or(40, |v| v.parse().unwrap());
    let views = std::env::var("LEONIE_VIEWS").unwrap();
    let views: Vec<Vec<&str>> = views.split(';').map(|v| v.split('@').collect()).collect();
    let ready = ["Haut", "Flor", "Strick", "cloth"]
        .iter()
        .all(|key| surfaces.iter().any(|n| n.0.starts_with(key)));
    if *frame < 40 || ready {
        *frame += 1;
    }
    assert!(ready || time.elapsed_secs() < 60., "Models did not load");
    let words = std::env::var_os("LEONIE_WORDS").is_some();
    for mut visibility in &mut ui {
        if !words {
            *visibility = Visibility::Hidden;
        }
    }
    let age = frame.saturating_sub(120);
    let Some(view) = views.get(age / hold) else {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    commands.insert_resource(GlobalVolume::new(bevy::audio::Volume::SILENT));
    // The flight lasts a fixed number of ticks, not a fixed number of
    // rendered frames. On a busy host the camera can outlive the tunnel.
    let timing = windowed_timing();
    let flight = timing && view.get(3) == Some(&"tunnel");
    let offset = age % hold;
    let capture_at = if flight { 108 } else { hold - 12 };
    if timing {
        if age == 0 {
            menu.open(Page::Playing);
        }
        let warmup = if flight { 24 } else { 60 };
        if (warmup..capture_at.saturating_sub(4)).contains(&offset) && (!flight || game.in_tunnel())
        {
            println!("R0_FRAME {} {}", view[0], time.delta().as_nanos());
        }
    }
    let point = |s: &str| {
        let v: Vec<f32> = s.split(',').map(|n| n.trim().parse().unwrap()).collect();
        vec3(v[0], v[1], v[2])
    };
    if age.is_multiple_of(hold) {
        let place = view.get(3).copied().unwrap_or("room");
        *game = Journey::checkpoint(!matches!(place, "room" | "asleep"));
        match place {
            "room" => *game = Journey::default(),
            "home" => {
                *game = Journey::default();
                game.player.feet = vec3(-9.57, 0.01, 1.66);
            }
            "walk" => {
                let look = point(view[2]);
                game.player.feet = point(view[1]);
                game.turn_view(look.x, look.y);
                // 1 is the glass front, the others follow the order of the doors.
                if look.z > 0. {
                    game.home.toggle(crate::home::Door::ALL[look.z as usize]);
                }
                menu.open(Page::Playing);
            }
            "bau" | "truhe" | "sofa" => {
                use crate::bricks::Kind::*;
                *game = Journey::default();
                game.player.feet = vec3(2.6, 0.01, 3.3);
                game.player.yaw = 2.6;
                game.bricks.town(&[
                    (Pillar, 0, 2, 0),
                    (Arch, 1, 2, 0),
                    (Pillar, 5, 2, 0),
                    (Cube, 0, 2, 0),
                    (Roof, 2, 2, 0),
                    (Cube, 5, 2, 0),
                    (Flag, 0, 2, 0),
                    (Pillar, -4, 3, 0),
                    (Pillar, -1, 3, 0),
                    (Arch, -4, 3, 0),
                    (Roof, -3, 3, 0),
                    (Cube, -1, 5, 0),
                    (Cube, 1, 5, 0),
                    (Beam, -1, 5, 0),
                    (Cube, 4, 5, 0),
                    (Cube, 5, 5, 0),
                    (Roof, 4, 5, 0),
                    (Beam, 1, 7, 0),
                    (Beam, -5, 6, 0),
                    (Beam, -5, 6, 0),
                    (Cube, -3, 6, 0),
                    (Beam, 7, 3, 1),
                    (Roof, 7, 4, 1),
                ]);
                if place == "sofa" {
                    // In the flat: on the floor, on the sofa and a friend on top
                    game.bricks.town(&[
                        (Pillar, -32, 6, 0),
                        (Pillar, -29, 6, 0),
                        (Arch, -32, 6, 0),
                        (Roof, -31, 6, 0),
                        (Cube, -27, 6, 0),
                        (Cube, -26, 6, 0),
                        (Beam, -27, 6, 0),
                        (Cube, -24, 1, 0),
                        (Cube, -24, 1, 1),
                    ]);
                    game.player.feet = vec3(-9.9, 0.01, 3.5);
                    game.player.yaw = 3.4;
                    game.friends.placed[Toy::Bunny as usize] =
                        game.bricks.seat(vec2(-10.6, 2.6), 0.);
                }
                if place == "truhe" {
                    game.bricks
                        .town(&[(Cube, 0, 2, 0), (Cube, 0, 2, 0), (Roof, 3, 2, 0)]);
                    game.bricks.stars = 0b10110;
                    game.player.feet = vec3(5.72, 0.01, 3.12);
                    game.player.yaw = 1.2;
                    menu.open(Page::Playing);
                }
            }
            "asleep" => {}
            owl if owl.starts_with("eule/") => {
                // "eule/0.3,0.01,-2.6/300/120" is Leonie at this point, 120 ticks
                // after a heart wave in the 300th tick of her visit.
                let parts: Vec<&str> = owl.split('/').collect();
                let ticks = |i: usize| parts[i].parse().unwrap();
                game.stage_owl(point(parts[1]), ticks(2), ticks(3));
                // The clock rests, so that every picture shows its own tick.
                menu.open(if words { Page::Playing } else { Page::Pause });
            }
            den if den.starts_with("den") => {
                // "den/-3.85,-3.1,3.14" is Leonie crawling there with this turn,
                // and "den-witch/…" the same in her witch clothes. A number at
                // the end is the friend on her back, "b" and a number a brick.
                *game = Journey::checkpoint(den.starts_with("den-witch"));
                let (den, friend) = den.split_once('#').unwrap_or((den, ""));
                if let Ok(i) = friend.parse::<usize>() {
                    game.friends.held = Some(Toy::ALL[i]);
                }
                game.bricks.carried = friend.strip_prefix('b').and_then(|i| i.parse().ok());
                let at = point(den.split_once('/').map_or("-3.85,-3.1,3.14", |d| d.1));
                game.player.feet = vec3(at.x, 0.01, at.y);
                game.player.yaw = at.z;
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            "bare" | "island" => {
                game.passage.route = crate::location::Route::Island;
                game.passage.bloomed = place == "island";
                game.player.feet = crate::portal::LAND;
            }
            // The garden after Luna has moved to the Heart Tree
            "luna-fort" => game.passage.luna = true,
            scene if scene.starts_with("luna") => {
                // "luna-700" is the scene at the trunk after so many ticks, "luna"
                // the time after it with Leonie beside her.
                game.passage.route = crate::location::Route::Island;
                game.passage.bloomed = true;
                game.lumies.saved = 7;
                game.player.feet = crate::portal::CENTER + vec3(0.3, 0.01, 1.2);
                game.heart.companion = game.player.feet + vec3(0.9, 0.59, 0.);
                if let Some((_, ticks)) = scene.split_once('-') {
                    game.stage_meeting(ticks.parse().unwrap());
                } else {
                    game.passage.luna = true;
                    game.player.feet = crate::luna::HOME + vec3(1.1, 0.01, 1.2);
                }
                menu.open(Page::Playing);
            }
            // "haus-300" is the scene with Fips's house after so many ticks,
            // "tor-300" the one with the bud. "wach" is the time after both, with
            // the Lumies as a number behind it and then a place on the grass or a
            // blossom: "wach-7-5", "wach-1-2,-3".
            scene if scene.starts_with("haus-") || scene.starts_with("tor-") => {
                game.passage.route = crate::location::Route::Island;
                game.passage.bloomed = true;
                game.passage.luna = true;
                game.lumies.saved = 7;
                let (which, ticks) = scene.split_once('-').unwrap();
                let ticks = ticks.parse().unwrap();
                if which == "haus" {
                    game.stage_house(ticks);
                } else {
                    game.passage.home = true;
                    game.stage_gate(ticks);
                }
                menu.open(Page::Playing);
            }
            place if place.starts_with("wach-") => {
                let place = &place[5..];
                let saved = &place[..1];
                game.passage.route = crate::location::Route::Island;
                game.passage.bloomed = true;
                game.passage.luna = true;
                game.passage.home = true;
                game.passage.gate = true;
                game.lumies.saved = saved.parse().unwrap();
                game.player.feet = match place[2..].parse::<usize>() {
                    Ok(i) => crate::climb::perch(i).at + Vec3::Y * 0.02,
                    Err(_) => {
                        let (x, z) = place[2..].split_once(',').unwrap();
                        let flat = vec3(x.parse().unwrap(), 0.01, z.parse().unwrap());
                        crate::portal::CENTER + flat
                    }
                };
                game.heart.companion = game.player.feet + vec3(0.9, 0.59, 0.);
                if view[1] == "-" {
                    menu.open(Page::Playing);
                    if view[2] != "-" {
                        let look = point(view[2]);
                        game.turn_view(look.x, look.y);
                    }
                }
            }
            // The clearing behind the gate: "licht/0,3.5,1" is a place on the
            // grass and how much has happened (0 nothing, 1 the bear is known, 2 all
            // flowers are awake), "baer-300" the scene at the hill after so many
            // ticks, "hin-60" and "her-60" the ways through the blossoms.
            place
                if ["licht/", "baer-", "hin-", "her-"]
                    .iter()
                    .any(|p| place.starts_with(p)) =>
            {
                game.passage.bloomed = true;
                game.passage.luna = true;
                game.passage.home = true;
                game.passage.gate = true;
                game.lumies.saved = 7;
                if let Some(at) = place.strip_prefix("licht/") {
                    let at = point(at);
                    game.passage.bear = at.z > 0.;
                    let feet = crate::glade::CENTER + vec3(at.x, 0.01, at.y);
                    game.stage_glade(feet);
                    if at.z > 1. {
                        game.stage_flowers();
                    }
                } else if let Some(ticks) = place.strip_prefix("baer-") {
                    game.stage_hill(ticks.parse().unwrap());
                } else {
                    let (way, ticks) = place.split_once('-').unwrap();
                    game.stage_way(way == "hin", ticks.parse().unwrap());
                }
                if view[1] == "-" {
                    menu.open(Page::Playing);
                    if view[2] != "-" {
                        let look = point(view[2]);
                        game.turn_view(look.x, look.y);
                    }
                }
            }
            step if step.starts_with("klettern") => {
                // "klettern-5" is the resting place, counted from 0 at the bottom,
                // "klettern-gras/2,-3" a place on the grass around it. The third
                // field may turn the view: "1.5,0.2,0".
                game.passage.route = crate::location::Route::Island;
                game.passage.bloomed = true;
                game.passage.luna = true;
                let (_, at) = step.split_once('-').unwrap();
                game.player.feet = match at.parse::<usize>() {
                    Ok(i) => crate::climb::perch(i).at + Vec3::Y * 0.02,
                    Err(_) => {
                        let (x, z) = at.trim_start_matches("gras/").split_once(',').unwrap();
                        let flat = vec3(x.parse().unwrap(), 0.01, z.parse().unwrap());
                        crate::portal::CENTER + flat
                    }
                };
                if view[1] == "-" {
                    menu.open(Page::Playing);
                    if view[2] != "-" {
                        let look = point(view[2]);
                        game.turn_view(look.x, look.y);
                    }
                }
            }
            bath if ["wanne", "kette", "sitz", "hand", "regen"]
                .iter()
                .any(|b| bath.starts_with(b)) =>
            {
                // So many ticks in the foam, after a pull at the chain, on the seat, at
                // the basin or below the shower. The guest toilet is 0, the
                // bathroom 1, the kitchen 2.
                use crate::wash::{LOOS, Stay, TRAY};
                let (what, ticks) = bath.split_once('-').unwrap();
                let ticks = ticks.parse::<u64>().unwrap();
                let i = what.chars().last().and_then(|c| c.to_digit(10));
                let i = i.unwrap_or(0) as usize;
                match &what[..4] {
                    "wann" => {
                        game.stage_bath();
                        let seat = game.ina_in_foam().unwrap();
                        game.heart.companion = vec3(seat.x, crate::bath::SEAT + 0.58, seat.y);
                    }
                    "kett" => {
                        game.player.feet = vec3(LOOS[i].x, 0.01, LOOS[i].y + 0.85);
                        game.heart.companion = game.player.feet + vec3(0.8, 0.57, 0.3);
                        game.flush(i);
                    }
                    "sitz" => game.stage_stay(Stay::Loo(i)),
                    "hand" => game.stage_stay(Stay::Basin(i)),
                    _ => {
                        game.player.feet = vec3(TRAY.x - 0.08, 0.01, TRAY.y + 0.05);
                        game.heart.companion = game.player.feet + vec3(-0.95, 0.57, 0.1);
                        game.turn_shower();
                    }
                }
                game.tick += ticks;
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            "tunnel" => {
                game.passage.route = crate::location::Route::Portal(game.tick.saturating_sub(1));
            }
            round if round.starts_with("runde") => {
                // "runde-garden-hide-ina-0-900": who is looked for, where, ticks
                use crate::games::Sport;
                let words: Vec<_> = round.split('-').collect();
                game.player.feet = match words[1] {
                    "room" => vec3(0.6, 0.01, 1.4),
                    "home" => vec3(-9.6, 0.01, 1.7),
                    "tree" => crate::garden::at(0.4, 0.01, -2.4),
                    "play" => crate::garden::at(14.4, 0.01, -1.6),
                    "hall" => vec3(-3.6, 0.01, 6.),
                    "kitchen" => vec3(-9.7, 0.01, 6.2),
                    "pantry" => vec3(-9.6, 0.01, 14.),
                    "entry" => vec3(-13.5, 0.01, 16.5),
                    "parents" => vec3(-1.9, 0.01, 10.2),
                    "bath" => vec3(1.3, 0.01, 6.9),
                    "guest" => vec3(-10., 0.01, 18.4),
                    _ => crate::garden::at(-1.6, 0.01, 3.4),
                };
                game.heart.companion = game.player.feet + vec3(0.7, 0.57, 0.);
                game.lumies.saved = 1;
                let sport = match words[2] {
                    "tag" => Some(Sport::Tag),
                    "hide" => Some(Sport::Hide),
                    _ => None,
                };
                if let Some(sport) = sport {
                    let place = words[4].parse().unwrap();
                    game.stage_round(sport, words[3] == "ina", place, words[5].parse().unwrap());
                    println!(
                        "Staged at {} with Ina at {}",
                        game.player.feet, game.heart.companion
                    );
                } else if words[2] == "hug" {
                    game.lumies.saved = 0;
                    game.interact(Interaction::Hug);
                    game.tick += words[3].parse::<u64>().unwrap();
                } else {
                    game.games.choice = [None, Some(Sport::Hide), Some(Sport::Tag)]
                        [words[3].parse::<usize>().unwrap()];
                }
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            toy if toy.starts_with("spiel") => {
                // "spiel-schaukel-300" is a toy after so many ticks.
                use crate::playground::{Play::*, SAND, TOWER, pivot};
                let mut words = toy.split('-').skip(1);
                let name = words.next().unwrap_or("");
                let ticks = words.next().map_or(0, |n| n.parse().unwrap());
                let deck = TOWER.with_y(crate::playground::DECK + 0.01);
                let (feet, toy) = match name {
                    "schaukel" => (pivot(0).with_y(0.01), Some(Swing(0))),
                    "leiter" => (TOWER + vec3(-0.6, 0.01, 1.42), Some(Ladder { up: true })),
                    "netz" => (TOWER + vec3(0.6, 0.01, 2.1), Some(Net { up: true })),
                    "hangeln" => (deck + vec3(0.9, 0., -0.45), Some(Rails { home: false })),
                    "stange" => (deck + vec3(0.9, 0., 0.5), Some(Pole)),
                    "rutsche" => (deck - Vec3::X * 0.9, Some(Chute)),
                    "backen" | "graben" | "schmuck" => (
                        SAND + vec3(0.2, 0.11, -0.35),
                        Some(match name {
                            "backen" => Bake,
                            "graben" => Dig,
                            _ => Adorn,
                        }),
                    ),
                    "sand" => (SAND + vec3(0.2, 0.11, -0.35), None),
                    "turm" => (deck, None),
                    _ => (crate::garden::at(13., 0.01, 0.), None),
                };
                game.player.feet = feet;
                if !name.is_empty() {
                    game.playground.sand.town();
                }
                if words.next() == Some("traum") {
                    // Before Ina wakes up she is carried along.
                    let sand = std::mem::take(&mut game.playground.sand);
                    *game = Journey::default();
                    game.player.feet = feet;
                    game.playground.sand = sand;
                    game.friends.held = Some(Toy::Ina);
                }
                if name == "backen" {
                    game.playground.sand.tool = 3;
                }
                if let Some(toy) = toy {
                    game.heart.companion = feet + vec3(0.9, 0.58, 0.);
                    game.stage(
                        toy,
                        ticks,
                        Vec2::ZERO.with_y(if name == "schaukel" { -1. } else { 0. }),
                    );
                }
                if view[1] == "-" {
                    menu.open(Page::Playing);
                }
            }
            _ => game.player.feet = crate::garden::at(-0.4, 0.01, 3.),
        }
        if place == "tunnel" {
            game.tick += crate::portal::FLY + if flight { 0 } else { 240 };
        }
        game.player.previous = game.player.feet;
        if game.play_ride().is_none()
            && !game.in_round()
            && game.meeting().is_none()
            && game.listening().is_none()
            && game.passing().is_none()
        {
            game.heart.companion = game.player.feet + vec3(0.92, 0.59, 0.04);
        }
    }
    if view.get(3) != Some(&"walk") && view[1] != "-" {
        **camera = Transform::from_translation(point(view[1])).looking_at(point(view[2]), Vec3::Y);
    }
    if *frame > 120 && offset == capture_at {
        if flight {
            assert!(game.in_tunnel(), "Timed portal view outlasted the flight");
            println!("R0_TUNNEL_CAPTURE {}", game.travel_time().unwrap());
        }
        let output = profiles.directory();
        capture(
            &mut commands,
            format!("{output}/{}.png", view[0]),
            4,
            target.as_ref().map(|t| t.0.clone()),
        );
    }
}
