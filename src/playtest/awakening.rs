use super::*;

pub(super) fn run(stage: Stage) {
    let Stage {
        r,
        game,
        shoot,
        menu,
        mut input,
        ..
    } = stage;
    use GamepadButton::*;
    use KeyCode::*;
    let mouse = input.mouse;
    match r.step {
        65 => {
            shoot("heart");
            r.wait = 7;
        }
        66 => {
            input.press(KeyE, North);
            r.film_frame = 0;
            r.pause_at = None;
            r.wait = if std::env::var_os("LEONIE_FILM").is_some() {
                0
            } else {
                32
            };
        }
        67 => {
            if let Some(age) = game.scene() {
                if std::env::var_os("LEONIE_FILM").is_some() && age / 5 >= r.film_frame {
                    shoot(&format!("frame-{:04}", r.film_frame));
                    r.film_frame += 1;
                    return;
                }
                if !mouse && std::env::var_os("LEONIE_FILM").is_none() && age >= 3920 {
                    match r.pause_at {
                        None => {
                            input.press(Escape, Start);
                            r.pause_at = Some(age);
                            r.wait = 22;
                            return;
                        }
                        Some(t) if menu.page == Page::Pause => {
                            assert_eq!(t, age, "story clock advanced during pause");
                            println!("Pause held the hug at {age} ticks");
                            input.press(Escape, Start);
                            r.wait = 5;
                            return;
                        }
                        Some(t) => assert!(age > t, "failed to resume"),
                    }
                }
                let shots = [
                    (365, "glow"),
                    (840, "band"),
                    (1010, "bloom"),
                    (1400, "stir"),
                    (2010, "sneeze"),
                    (2450, "ina"),
                    (3200, "wish"),
                    (3970, "hugback"),
                ];
                if let Some(&(tick, name)) = shots.get(r.story_shot)
                    && age >= tick
                {
                    shoot(name);
                    r.story_shot += 1;
                }
                return;
            }
            assert!(game.awake() && game.friends.held.is_none());
            assert!(input.pointer.profiles.resume().awake());
            let mut restored = input.pointer.profiles.reload().resume();
            assert!(restored.awake());
            restored.start_scene();
            assert!(restored.scene().is_none() && restored.heart.release.is_none());
            // The benchmark ends with the persisted awakening. The regular
            // route continues through a separate magic pulse and another hug.
            if windowed_timing() && std::env::var_os("LEONIE_SCENE_TEST").is_some() {
                println!("R0_AWAKENING_COMPLETE");
                r.finished = true;
                return;
            }
            r.wait = 100;
        }
        68 => {
            input.press(KeyF, West);
            r.wait = 22;
        }
        69 => {
            assert!(
                game.heart
                    .pulse
                    .is_some_and(|wave| game.tick - wave.start < 140)
            );
            shoot("pulse");
            r.wait = 28;
        }
        70 => {
            if game.magic.acting(game.tick) {
                return;
            }
            input.press(KeyE, North);
            r.wait = 35;
        }
        71 => {
            assert_eq!(game.goal, Goal::Hug);
            shoot("another-hug");
            r.wait = 12;
        }
        72 => {
            println!(
                "Finished route using {}",
                if mouse {
                    "simulated mouse clicks"
                } else if r.pad {
                    "injected gamepad buttons"
                } else {
                    "injected keyboard buttons"
                }
            );
            if r.pad || mouse {
                r.samples.sort_by(f32::total_cmp);
                let n = r.samples.len();
                println!(
                    "{} frame samples, median {:.2} ms, p95 {:.2} ms",
                    n,
                    r.samples[n / 2],
                    r.samples[n * 95 / 100]
                );
                r.finished = true;
                return;
            }
            r.pad = true;
            menu.open(Page::Title);
            input.pointer.profiles.progress = default();
            r.story_shot = 0;
            r.browsed = 0;
            r.step = 0;
            r.wait = 35;
            return;
        }
        _ => unreachable!(),
    }
    r.advance(game);
}
