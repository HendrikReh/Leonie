use super::*;
use crate::actions::Action;

pub(super) fn run(
    r: &mut Run,
    menu: &Menu,
    pointer: &mut MouseDriver,
    shoot: &mut dyn FnMut(&str),
) {
    match r.step {
        0 => pointer.click(Click::Row(1)),
        1 => {
            assert_eq!(menu.page, Page::Options);
            let prefs = pointer.profiles.prefs();
            let change = if prefs.device != Device::Mouse {
                Some(2)
            } else if prefs.tips {
                Some(3)
            } else if !prefs.speech {
                Some(4)
            } else if prefs.text {
                Some(5)
            } else if prefs.speed_percent() != 125 {
                Some(6)
            } else if !prefs.invert_y {
                Some(7)
            } else if prefs.music != Loudness::Loud {
                Some(8)
            } else if prefs.sounds != Loudness::Quiet {
                Some(9)
            } else {
                None
            };
            if let Some(row) = change {
                pointer.click(Click::Row(row));
                r.wait = 6;
                return;
            }
        }
        2 => shoot("settings"),
        3 => pointer.click(Click::Row(11)),
        4 => {
            pointer.click(Click::Row(0));
            r.wait = 42;
        }
        5 => {
            assert_eq!(menu.page, Page::Playing);
            let prefs = pointer.profiles.prefs();
            assert!(!prefs.tips && prefs.speech && !prefs.text);
            assert!(prefs.invert_y && prefs.speed_percent() == 125);
            assert!(prefs.music == Loudness::Loud && prefs.sounds == Loudness::Quiet);
            shoot("no-tips");
        }
        6 => pointer.click(Click::Do(Action::Pause)),
        7 => {
            assert_eq!(menu.page, Page::Pause);
            pointer.click(Click::Row(1));
        }
        8 => {
            let prefs = pointer.profiles.prefs();
            if !prefs.tips || prefs.speech {
                pointer.click(Click::Row(if !prefs.tips { 3 } else { 4 }));
                r.wait = 6;
                return;
            }
            pointer.click(Click::Row(5));
        }
        9 => pointer.click(Click::Row(11)),
        10 => pointer.click(Click::Row(0)),
        _ => {
            let prefs = pointer.profiles.prefs();
            assert!(prefs.tips && !prefs.speech && prefs.text);
            assert_eq!(menu.page, Page::Playing);
        }
    }
    r.step += 1;
    r.wait = r.wait.max(7);
}
