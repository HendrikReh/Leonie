use super::*;

pub(super) fn run(stage: Stage) {
    let Stage {
        r,
        game,
        shoot,
        mut input,
        device,
        ..
    } = stage;
    use crate::{enchantment::DOOR, garden::POND};
    use GamepadButton::*;
    use KeyCode::*;
    use fixtures::travel;
    let feet = game.player.feet;
    let mut next = true;
    match r.step {
        150 => {
            travel(game, crate::garden::at(-3.13, 0., -0.64));
            r.wait = 48;
        }
        151 => {
            shoot("birdhouse");
            travel(game, crate::garden::at(-4.37, 0., -1.96));
            r.wait = 35;
        }
        152 => {
            assert_eq!(game.garden_hint(), Some(crate::voice::Line::BubbleWave));
            shoot("bubble");
        }
        153 => {
            input.press(KeyF, West);
            r.wait = 44;
        }
        154 => {
            assert!(game.lumies.portal_ready());
            assert_eq!(game.magic.hearts, 0);
            shoot("flight");
            r.wait = 57;
        }
        155 => {
            shoot("fips");
            r.wait = 119;
        }
        156 => {
            travel(game, POND + Vec3::Z * 0.68);
            r.wait = 188;
        }
        157 => {
            assert_eq!(game.garden_hint(), Some(crate::voice::Line::PondGlide));
            input.press(Space, South);
            r.holding = Some(Space);
            r.wait = 66;
        }
        158 => {
            assert!(game.lumies.has(crate::lumies::Lumie::Blubbi));
            r.holding = None;
            shoot("blubbi");
            r.wait = 165;
        }
        159 => {
            travel(game, DOOR + vec3(-0.49, 0., 1.24));
            r.wait = 42;
        }
        160 => {
            assert_eq!(game.interaction(), Some(Interaction::Investigate));
            input.press(KeyE, North);
            r.wait = 136;
        }
        161 => {
            assert!(game.lumies.has(crate::lumies::Lumie::Knoepfchen));
            shoot("knoepfchen");
            r.wait = 146;
        }
        162 => {
            assert_eq!(game.garden_reaction(), Some(crate::voice::Line::Trio));
            shoot("trio");
            r.wait = 141;
        }
        163 => {
            *game = input.pointer.profiles.resume();
            assert!(game.lumies.portal_ready());
            assert_eq!(game.lumies.saved, 7);
            assert_eq!(game.magic.hearts.count_ones(), 2);
            assert!(game.garden_reaction().is_none());
            r.wait = 60;
        }
        164 => {
            shoot("reunion");
            r.wait = 20;
        }
        165 => {
            travel(game, crate::garden::GATE);
            r.wait = 24;
        }
        166 => {
            assert_eq!(game.interaction(), Some(Interaction::Return));
            input.press(KeyE, North);
            r.wait = 26;
        }
        167 => {
            assert!(!game.outside());
            travel(game, crate::movement::EXIT + Vec3::Z * 0.9);
            r.wait = 24;
        }
        168 => {
            assert_eq!(game.interaction(), Some(Interaction::Leave));
            input.press(KeyE, North);
            r.wait = 48;
        }
        169 => {
            assert!(game.enchanted());
            assert_eq!(game.lumies.saved, 7);
            shoot("return");
            r.wait = 20;
        }
        // They fly along in their own ways while she runs across the lawn.
        170 => {
            travel(game, crate::garden::at(-3.6, 0., 4.9));
            r.wait = 60;
            r.browsed = 0;
        }
        171 if r.browsed < 96 => {
            use crate::lumies::Lumie::{Blubbi, Knoepfchen};
            input.press(KeyD, DPadRight);
            r.browsed += 1;
            for who in [Blubbi, Knoepfchen] {
                let off = game.lumie_position(who, 1.).distance(feet);
                assert!(off < 4.6, "{who:?} lost her: {off}");
            }
            if r.browsed.is_multiple_of(24) {
                shoot(&format!("lauf-{}", r.browsed / 24));
            }
            next = false;
        }
        171 => r.wait = 20,
        172 => {
            println!(
                "Lumies 3/3, portal after Fips, both optional rescues and resume passed ({device})"
            );
            r.finished = true;
            return;
        }
        _ => unreachable!(),
    }
    if next {
        r.advance(game);
    }
}
