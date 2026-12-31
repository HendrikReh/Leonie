use super::*;
use crate::{movement::Interaction, settings::Aids};

const DT: f32 = 0.01;

fn arrived() -> Journey {
    let mut j = Journey::checkpoint(true);
    j.passage.route = crate::location::Route::Island;
    j.passage.bloomed = true;
    j.passage.luna = true;
    put(&mut j, crate::portal::LAND);
    j
}
fn put(j: &mut Journey, p: Vec3) {
    j.player.feet = p;
    j.player.previous = p;
    j.heart.companion = p + vec3(0.88, 0.58, 0.08);
}
/// The order of movement::simulate and companion, without the menus
fn tick(j: &mut Journey, stick: Vec2, jump: bool, hold: bool) {
    let dir = j.steer(stick, Vec2::ZERO, false, DT);
    j.player.previous = j.player.feet;
    j.tick += 1;
    if j.climb.lifted() {
        j.drift_back();
    } else {
        j.heart.glide = hold;
        let press = jump.then_some(j.tick);
        j.walk_island(dir, press, Aids::default(), DT);
    }
    j.follow();
    assert!(
        j.player.feet.is_finite() && j.player.feet.y > -0.01,
        "{}",
        j.player.feet
    );
}
/// Stick on the screen that leads to a point of the island
fn towards(j: &Journey, to: Vec3) -> Vec2 {
    let way = (to - j.player.feet).xz().clamp_length_max(1.);
    let turned = Quat::from_rotation_y(-j.look.bearing()) * vec3(way.x, 0., way.y);
    turned.xz()
}
fn stand_on(j: &mut Journey, i: usize) {
    put(j, perch(i).at + Vec3::Y * 0.02);
    for _ in 0..80 {
        tick(j, Vec2::ZERO, false, false);
    }
    assert_eq!(j.climb.on, Some(i));
}
/// Jumps to a blossom, with a second jump and the hat if she may.
fn hop(j: &mut Journey, to: usize, tricks: bool) -> bool {
    let goal = perch(to).at;
    let mut second = tricks;
    for t in 0..400 {
        let way = towards(j, goal);
        let again = second && t > 20 && j.player.vertical_speed() < 0.4;
        second &= !again;
        tick(j, way, t == 0 || again, tricks);
        if j.climb.on == Some(to) {
            return true;
        }
        if t > 5 && (j.player.grounded || j.climb.lifted()) {
            return false;
        }
    }
    false
}
fn fall_from(j: &mut Journey, i: usize, away: Vec3) {
    stand_on(j, i);
    for _ in 0..700 {
        let way = towards(j, j.player.feet + away);
        tick(j, way, false, false);
        if j.climb.lifted() || j.climb.on.is_none() && j.player.grounded {
            return;
        }
    }
    panic!("Still up at {}", j.player.feet);
}
fn settle_down(j: &mut Journey) {
    for _ in 0..500 {
        tick(j, Vec2::ZERO, false, false);
        if j.player.grounded {
            return;
        }
    }
    panic!("Never landed");
}

#[test]
fn holding_right_and_jumping_leads_all_the_way_up() {
    let mut j = arrived();
    // Up onto the first blossom from the grass, then only to the right
    put(&mut j, perch(0).at.with_y(0.01) + vec3(-1.6, 0., 0.6));
    assert!(hop(&mut j, 0, false), "{}", j.player.feet);
    let mut second = false;
    let mut wait = 0;
    let mut ticks = 0;
    while j.climb.best < TOP {
        ticks += 1;
        assert!(
            ticks < 9000,
            "Stuck at {:?} {}",
            j.climb.last,
            j.player.feet
        );
        let stick = vec2(1., 0.);
        // Near the edge on the right she jumps, and once more at the top.
        let edge = j.climb.on.map_or(j.player.grounded, |i| {
            let p = perch(i);
            let right = Quat::from_rotation_y(j.look.bearing()) * Vec3::X;
            (j.player.feet - p.at).dot(right) > p.size * 0.35
        });
        wait = if j.player.grounded { wait + 1 } else { 0 };
        let jump = j.player.grounded && edge && wait > 8;
        // Only two places need the second jump and the hat.
        let tricks = matches!(j.climb.last, Some(3 | 7));
        let again = tricks && second && !j.player.grounded && j.player.vertical_speed() < 0.3;
        if jump {
            second = true;
        }
        if again {
            second = false;
        }
        tick(&mut j, stick, jump || again, tricks);
        assert_eq!(
            j.climb.falls, 0,
            "Fell at {:?} {}",
            j.climb.last, j.player.feet
        );
    }
    println!("Up in {:.1} s", ticks as f32 * DT);
}

#[test]
fn every_blossom_is_within_reach_and_two_need_the_hat() {
    for i in 0..TOP {
        let mut j = arrived();
        stand_on(&mut j, i);
        assert!(
            hop(&mut j, i + 1, true),
            "{i} with tricks: {}",
            j.player.feet
        );
        let mut j = arrived();
        stand_on(&mut j, i);
        // A plain jump without the second one is enough nearly everywhere.
        assert_eq!(hop(&mut j, i + 1, false), !matches!(i, 3 | 7), "step {i}");
    }
}

#[test]
fn a_grown_blossom_makes_every_gap_a_plain_jump() {
    for i in 0..TOP {
        let mut j = arrived();
        j.climb.grown[i] = Some(j.tick);
        j.tick += 100;
        let between = STEPS.len() + i;
        stand_on(&mut j, i);
        assert!(hop(&mut j, between, false), "onto {i}: {}", j.player.feet);
        assert!(hop(&mut j, i + 1, false), "from {i}: {}", j.player.feet);
    }
}

#[test]
fn falls_are_soft_and_bring_first_ina_and_then_a_blossom() {
    let mut j = arrived();
    for fall in 1..=5 {
        fall_from(&mut j, 2, Vec3::X * 2.);
        assert!(!j.climb.lifted() && j.player.feet.y < 0.02);
        assert_eq!(j.climb.falls, fall);
        assert_eq!(j.climb.shown().is_some(), fall >= 3, "fall {fall}");
        assert_eq!(j.climb.grown[2].is_some(), fall >= 5);
        // She starts again at the first blossom.
        assert_eq!(j.climb.next(), Some(0));
    }
    for _ in 0..300 {
        tick(&mut j, Vec2::ZERO, false, false);
    }
    assert!(j.heart.companion.distance(perch(0).at) < 1.1);
    // Known blossoms do not send Ina away, a new one does.
    stand_on(&mut j, 1);
    assert_eq!(j.climb.shown(), Some(2));
    stand_on(&mut j, 3);
    assert_eq!(j.climb.shown(), None);
    assert!(j.opened(STEPS.len() + 2) > 0.99);
    for _ in 0..300 {
        tick(&mut j, Vec2::ZERO, false, false);
    }
    assert!(j.heart.companion.distance(j.player.feet) < 1.9);
}

#[test]
fn a_fall_never_gets_fast() {
    let mut j = arrived();
    stand_on(&mut j, 4);
    let mut landing = 0.;
    for _ in 0..600 {
        let before = j.player.vertical_speed();
        let way = towards(&j, j.player.feet - Vec3::X * 2.);
        tick(&mut j, way, false, false);
        if j.player.grounded && j.climb.on.is_none() {
            landing = before;
            break;
        }
    }
    assert!((-2. ..-0.5).contains(&landing), "{landing}");
}

#[test]
fn above_the_resting_place_the_wind_carries_her_back_there() {
    for from in REST + 1..TOP {
        let mut j = arrived();
        fall_from(&mut j, from, Vec3::Z * 2.);
        assert!(j.climb.lifted(), "from {from}");
        assert_eq!(j.climb.falls, 1);
        let mut last = j.player.feet;
        let mut ticks = 0;
        while j.climb.lifted() {
            tick(&mut j, Vec2::X, true, false);
            assert!(
                j.player.feet.distance(last) < 0.15,
                "Jerk at {}",
                j.player.feet
            );
            // Around the crown and never through it
            let q = (j.player.feet - TREE).xz() / HALF;
            assert!(q.length() > 0.9, "{}", j.player.feet);
            last = j.player.feet;
            ticks += 1;
        }
        assert!(ticks < 420, "{ticks} from {from}");
        assert!(j.player.grounded && j.climb.on == Some(REST));
        assert_eq!(j.climb.falls, 1, "The wind forgets nothing");
    }
}

#[test]
fn a_missed_jump_from_the_resting_place_returns_but_the_way_down_is_free() {
    let mut j = arrived();
    let ahead = (perch(REST + 1).at - perch(REST).at).normalize() * 2.;
    fall_from(&mut j, REST, ahead);
    assert!(j.climb.lifted());
    settle_down(&mut j);
    assert_eq!(j.climb.on, Some(REST));
    // Backwards or straight out she comes down to the grass.
    for way in [Vec3::NEG_Z, Vec3::NEG_X] {
        fall_from(&mut j, REST, way * 2.);
        assert!(!j.climb.lifted() && j.player.feet.y < 0.02, "{way}");
        assert!(j.player.feet.distance(crate::portal::CENTER) < 5.87);
    }
    // And from the nest she may leave on every side.
    for a in 0..8 {
        let (sin, cos) = (a as f32 * PI / 4.).sin_cos();
        fall_from(&mut j, TOP, vec3(sin, 0., cos) * 2.);
        assert!(!j.climb.lifted() && j.player.feet.y < 0.02);
        assert_eq!(j.climb.falls, 0);
    }
}

#[test]
fn nothing_grows_before_luna_says_so_and_then_one_after_another() {
    let mut j = arrived();
    j.passage.bloomed = false;
    j.passage.luna = false;
    assert!(j.perches().is_empty());
    put(&mut j, crate::portal::CENTER);
    j.wave(false);
    assert!(j.passage.bloomed && j.perches().is_empty());
    j.tick += 400;
    assert!(j.perches().is_empty() && j.boughs() == 1.);
    j.luna.called = Some(j.tick);
    j.tick += 70;
    let some = j.perches().len();
    assert!((1..STEPS.len()).contains(&some), "{some}");
    j.tick += 300;
    assert_eq!(j.perches().len(), STEPS.len());
    // The start of the way is not under her feet or on the way home.
    for q in [crate::portal::LAND, crate::portal::BACK] {
        assert_eq!(j.island_height(q), 0.);
    }
    j.return_to_garden();
    assert_eq!(j.climb.best, 0);
}

#[test]
fn the_view_turns_calmly_and_returns_to_the_front() {
    let mut j = arrived();
    for turn in 0..=760 {
        // Once around on the grass and once at the height of the blossoms
        let a = turn as f32;
        let up = a > 380.;
        let before = j.look.bearing();
        put(&mut j, on_ring(a, if up { 2. } else { 0.01 }, 1.));
        j.climb.last = up.then_some(3);
        for _ in 0..6 {
            j.steer(Vec2::ZERO, Vec2::ZERO, false, DT);
        }
        let way = (j.look.bearing() - before).rem_euclid(2. * PI);
        assert!(way.min(2. * PI - way) < 0.17, "{a}: {way}");
        if up && turn > 460 {
            let camera = Quat::from_rotation_y(j.look.bearing()) * Vec3::Z;
            assert!(
                (j.player.feet - TREE).dot(camera) > 1.8,
                "Tree in the way at {a}"
            );
        }
    }
    stand_on(&mut j, TOP);
    assert!(j.look.bearing().abs() < 0.1 && j.look.close() > 0.99);
    put(&mut j, crate::portal::LAND);
    for _ in 0..200 {
        tick(&mut j, Vec2::ZERO, false, false);
    }
    assert!(j.look.bearing().abs() < 0.01 && j.look.close() < 0.01);
    let up = j.look.on_screen(Vec2::NEG_Y);
    assert!(up.distance(Vec2::NEG_Y) < 0.001);
}

#[test]
fn she_hugs_ina_on_a_blossom_and_stays_there() {
    for i in [REST, TOP] {
        let mut j = arrived();
        stand_on(&mut j, i);
        for _ in 0..200 {
            tick(&mut j, Vec2::ZERO, false, false);
        }
        assert_eq!(j.interaction(), Some(Interaction::Hug), "{i}");
        let bearing = j.look.bearing();
        j.interact(Interaction::Hug);
        assert_eq!(j.player.yaw, bearing);
        j.steer(Vec2::X, Vec2::X, false, DT);
        assert!((j.look.bearing() - bearing).abs() < 0.02);
    }
}

#[test]
fn the_first_blossom_catches_jumps_from_near_and_far() {
    let mut missed = vec![];
    for far in 12..=34 {
        for side in [-0.5, 0., 0.5] {
            let mut j = arrived();
            let far = far as f32 * 0.1;
            put(&mut j, perch(0).at.with_y(0.01) + vec3(-far, 0., side));
            // A full stick all the way, as children do it
            for t in 0..130 {
                tick(&mut j, Vec2::X, t == 0, false);
                if j.climb.on == Some(0) {
                    break;
                }
            }
            if j.climb.last != Some(0) {
                missed.push((far, side));
            }
        }
    }
    println!("Missed the first blossom from {missed:?}");
    assert!(missed.len() < 12, "{missed:?}");
}

#[test]
fn trunk_and_crown_never_stand_in_the_way_of_the_camera() {
    use crate::portal::CROWN;
    let trunk = (TREE + Vec3::Y * 2.5, vec3(0.9, 2.5, 0.9));
    let within = |p: Vec3, (center, half): (Vec3, Vec3)| {
        let d = (p - center).abs();
        d.cmplt(half).all()
    };
    let turned = |p: Vec3, j: &Journey| {
        let (focus, offset) = j.climb_camera(p);
        let (focus, arm) = j.orbit(p, focus, offset);
        (focus, focus + arm)
    };
    // From blossom to blossom, on them and in the air between
    for i in 0..TOP {
        let mut j = arrived();
        stand_on(&mut j, i);
        for part in 0..=10 {
            let u = part as f32 * 0.1;
            let (a, b) = (perch(i), perch(i + 1));
            let (s, t) = (&STEPS[i], &STEPS[i + 1]);
            let at = if i + 1 == TOP {
                a.at.lerp(b.at, u)
            } else {
                on_ring(
                    s.turn + (t.turn - s.turn) * u,
                    s.height + (t.height - s.height) * u + 1.2 * (PI * u).sin(),
                    1.,
                )
            };
            put(&mut j, at);
            for _ in 0..60 {
                j.steer(Vec2::ZERO, Vec2::ZERO, false, DT);
            }
            let eye = turned(at, &j).1;
            for n in 0..=60 {
                let p = eye.lerp(at + Vec3::Y * 0.9, n as f32 / 60.);
                assert!(!within(p, trunk) && !within(p, CROWN), "{i} {u}: {p}");
            }
        }
        // Looking around freely she may see the tree, but never from inside.
        for yaw in 0..24 {
            for tilt in [-0.4, 0., 0.5] {
                put(&mut j, perch(i).at);
                j.turn_view(yaw as f32 * PI / 12. - PI, tilt);
                let eye = turned(j.player.feet, &j).1;
                assert!(
                    !within(eye, trunk) && !within(eye, CROWN),
                    "{i} {yaw}: {eye}"
                );
            }
        }
    }
}

/// The same numbers in every run
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

#[test]
fn wild_buttons_never_leave_her_stuck_or_lost() {
    for seed in 0..60 {
        let mut dice = Dice(seed * 7919 + 1);
        let mut j = arrived();
        if seed % 2 == 0 {
            let start = (seed / 2) as usize % STEPS.len();
            stand_on(&mut j, start);
        }
        let (mut stick, mut hold, mut lifted) = (Vec2::ZERO, false, 0);
        for t in 0..6000 {
            if t % 35 == 0 {
                stick = Vec2::from_angle(dice.roll() * 2. * PI) * dice.roll();
                hold = dice.roll() < 0.4;
            }
            let jump = dice.roll() < 0.02;
            tick(&mut j, stick, jump, hold);
            lifted = if j.climb.lifted() { lifted + 1 } else { 0 };
            assert!(lifted < 500, "Seed {seed} never comes back");
            let far = (j.player.feet - crate::portal::CENTER).xz().length();
            assert!(
                far < 7.2 && j.player.feet.y < 10.,
                "Seed {seed} at {}",
                j.player.feet
            );
        }
        for _ in 0..900 {
            tick(&mut j, Vec2::ZERO, false, false);
        }
        assert!(j.player.grounded, "Seed {seed} hangs at {}", j.player.feet);
    }
}

#[test]
fn clumsy_climbers_reach_the_nest_as_well() {
    let mut times = vec![];
    let mut falls = 0;
    for seed in 0..100 {
        let mut dice = Dice(seed * 104729 + 3);
        let mut j = arrived();
        let (mut wait, mut wrong, mut again, mut lost) = (60, 0., 0, 0);
        for t in 0..60_000 {
            let Some(next) = j.climb.next() else {
                times.push(t as f32 * DT);
                break;
            };
            let way = perch(next).at - j.player.feet;
            // A full stick, up to 35 degrees beside the right way
            let stick = towards(&j, j.player.feet + way.normalize_or(Vec3::X) * 2.);
            let stick = Vec2::from_angle(wrong).rotate(stick);
            let walks = j.climb.on.is_some() || way.xz().length() < 2.2;
            let mut jump = false;
            if j.player.grounded {
                wait -= 1;
                if wait < 0 && walks {
                    // Too early or too late, and one time in four the second
                    // jump is forgotten.
                    jump = true;
                    wait = 30 + (dice.roll() * 60.) as i32;
                    wrong = (dice.roll() - 0.5) * 1.2;
                    again = if dice.roll() < 0.75 {
                        18 + (dice.roll() * 45.) as i32
                    } else {
                        0
                    };
                }
            } else if again > 0 {
                again -= 1;
                jump = again == 0;
            }
            let still = j.player.grounded && walks;
            let (before, last) = (j.climb.falls, j.climb.last.map_or(0, level));
            tick(
                &mut j,
                if still && !jump { Vec2::ZERO } else { stick },
                jump,
                true,
            );
            lost += usize::from(j.climb.falls > before);
            // Once at the resting place she never has to start all over again.
            let now = j.climb.last.map_or(0, level);
            assert!(last < REST || now >= REST, "Seed {seed}: {last} to {now}");
        }
        falls += lost;
    }
    times.sort_by(f32::total_cmp);
    println!(
        "{} of 100 reach the nest, in {:?} s, {falls} falls",
        times.len(),
        times.get(times.len() / 2)
    );
    println!("Slowest {:?}", times.last());
    assert_eq!(times.len(), 100);
}
