use super::*;

pub(super) fn prepare(r: &mut Run, game: &mut Journey, menu: &mut Menu, pointer: &mut MouseDriver) {
    pointer.profiles.progress = default();
    let magic = std::env::var_os("LEONIE_MAGIC_TEST").is_some();
    let rescue = std::env::var_os("LEONIE_LUMIES_TEST").is_some();
    let portal = std::env::var_os("LEONIE_PORTAL_TEST").is_some();
    let glide = std::env::var_os("LEONIE_GLIDE_TEST").is_some();
    if std::env::var_os("LEONIE_HOME_TEST").is_some() {
        menu.open(Page::Playing);
        *game = Journey::default();
        game.player.feet = vec3(-1.9, 0.01, 2.4);
        game.player.previous = game.player.feet;
        r.step = 300;
        r.wait = 60;
    } else if std::env::var_os("LEONIE_BAU_TEST").is_some() {
        let slot = pointer.profiles.active;
        pointer.profiles.preferences[slot].device = if r.pad {
            Device::Controller
        } else if std::env::var_os("LEONIE_MOUSE_TEST").is_some() {
            Device::Mouse
        } else {
            Device::Keyboard
        };
        menu.open(Page::Playing);
        *game = Journey::default();
        game.bricks.town(&[]);
        r.step = 500;
        r.wait = 30;
    } else if glide || portal || rescue || magic || std::env::var_os("LEONIE_TOYS_TEST").is_some() {
        menu.open(Page::Playing);
        let slot = pointer.profiles.active;
        pointer.profiles.preferences[slot].device =
            if std::env::var_os("LEONIE_MOUSE_TEST").is_some() {
                Device::Mouse
            } else if r.pad {
                Device::Controller
            } else {
                Device::Keyboard
            };
        r.step = if glide || magic || rescue || portal {
            *game = Journey::checkpoint(true);
            r.wait = 42;
            if glide {
                210
            } else if portal {
                180
            } else if rescue {
                150
            } else {
                120
            }
        } else {
            *game = Journey::default();
            100
        };
    } else if std::env::var_os("LEONIE_SCENE_TEST").is_some() {
        *game = Journey::checkpoint(false);
        menu.open(Page::Playing);
        r.step = 65;
        r.wait = 20;
    }
}
pub(super) fn travel(game: &mut Journey, destination: Vec3) {
    game.player.feet = destination + Vec3::Y * 0.01;
    game.player.previous = game.player.feet;
    game.heart.companion = game.player.feet + vec3(0.82, 0.58, 0.);
    game.player.yaw = 0.;
}
