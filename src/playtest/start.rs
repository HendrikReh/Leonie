use super::*;

pub(super) fn run(
    r: &mut Run,
    game: &mut Journey,
    menu: &mut Menu,
    pointer: &mut MouseDriver,
    times: &str,
    shoot: &mut dyn FnMut(&str),
) {
    let now = game.tick.saturating_sub(1000) as f32 * 0.01;
    let times: Vec<&str> = times.split(',').collect();
    match r.step.checked_sub(times.len()) {
        None => {
            if now < times[r.step].parse().unwrap() {
                return;
            }
            shoot(&format!("title-{}", times[r.step]));
        }
        Some(0) => {
            // All five rows, the last one selected
            let slot = pointer.profiles.active;
            pointer.profiles.progress[slot] = crate::settings::Progress::Awake;
            menu.cursor = 4;
            r.wait = 30;
        }
        Some(1) => {
            shoot("title-rows");
            r.wait = 10;
        }
        Some(2) => {
            menu.open(Page::Options);
            r.wait = 40;
        }
        Some(3) => {
            shoot("title-settings");
            r.wait = 10;
        }
        Some(4) => {
            menu.open(Page::Playing);
            *game = Journey::default();
            r.wait = 12;
        }
        Some(5) => {
            shoot("title-start");
            r.wait = 60;
        }
        _ => {
            assert!(!game.awake() && !game.at_tree());
            shoot("title-room");
            r.finished = true;
            println!("Title passed");
        }
    }
    r.step += 1;
}
