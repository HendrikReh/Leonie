//! The flat around the bedroom. art/wohnung builds the models, this file decides
//! what the camera sees of them and moves everything that lives there.
use super::*;
use crate::home::{
    BACK, Door, EAST, FRONT, HALL, KITCHEN, PARENTS, PIECES, Spring, WALLS, WEST, parents,
};
use bevy::shape::{Aabb3d, RayCast3d};

/// Parts of the house that come and go with the point of view
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Section {
    Bedroom,
    /// The whole flat
    Wing,
    /// The painted view behind the windows of the bedroom
    Backdrop,
    /// Walls that continue the bedroom towards the camera of the title
    Annex,
    /// Cover and floor of the bedroom while it stands empty
    Lid,
    Plate,
    /// Floor of the parents' room, seen from there and from the hall
    Quarters,
    /// Everything low in it. It only has to be there once the door opens.
    Bedding,
    /// Cover of the parents' room, seen from the living room and the kitchen
    Cover,
    /// Front and roof, seen from the garden
    Facade,
    /// Something upright at `at` that spans `size` on the floor. It sinks when it
    /// comes between the camera and Leonie.
    Upright(Vec2, Vec2),
    /// The same in a room behind a door, only drawn once that opens
    Stored(Vec2, Vec2),
    /// Hangs from the ceiling
    Hanging(Vec2),
}
use Section::*;

/// Share of an upright part that has not sunk into its skirting
#[derive(Component)]
pub(crate) struct Fold(f32);
#[derive(Component)]
pub(crate) struct Leaf(Door);

/// Who looks at whom
pub(crate) struct Sight {
    feet: Vec3,
    eye: Vec3,
    outside: bool,
    flat: bool,
    away: bool,
    /// Can anyone look into the rooms behind the kitchen?
    ajar: bool,
    /// And into the parents' room?
    called: bool,
}
impl Sight {
    fn new(game: &Journey, eye: Vec3) -> Self {
        Self {
            feet: game.feet,
            eye,
            outside: game.outside(),
            flat: game.in_home(),
            away: game.at_tree() || game.in_tunnel() || game.passage.glade,
            ajar: game.feet.z > KITCHEN - 0.2 && !parents(game.feet.xz())
                || game.home.amount(Door::Pantry) > 0.
                || game.home.amount(Door::Entry) > 0.,
            called: parents(game.feet.xz()) || game.home.amount(Door::Parents) > 0.,
        }
    }
    /// Does this upright part stand between the camera and Leonie?
    fn blocked(&self, at: Vec2, size: Vec2) -> bool {
        let (p, q) = (self.feet.xz() - at, self.eye.xz() - at);
        let (p, q, half) = if size.x > size.y {
            (p, q, size.x * 0.5)
        } else {
            (p.yx(), q.yx(), size.y * 0.5)
        };
        p.y * q.y < 0. && {
            let along = p.x + (q.x - p.x) * p.y / (p.y - q.y);
            // The view of the flat is steep, the one of the bedroom flat.
            along.abs() < half + if self.flat { 1.2 } else { 3. }
        }
    }
    /// Does this deep piece hide her while she stands close behind it?
    fn hidden_behind(&self, at: Vec2, size: Vec2) -> bool {
        let p = self.feet.xz() - at;
        let gap = -size.y * 0.5 - p.y;
        size.x > 0.3
            && self.eye.z > at.y
            && p.x.abs() < size.x * 0.5 + 0.35
            && (-0.3..1.8).contains(&gap)
    }
    /// Would a lamp here hang in front of Leonie or close to the camera?
    fn covered(&self, lamp: Vec2) -> bool {
        let way = self.feet.xz() - self.eye.xz();
        let to = lamp - self.eye.xz();
        let share = to.dot(way) / way.length_squared().max(0.01);
        (-0.2..0.88).contains(&share) && (to - way * share).length() < 2.3
    }
    fn shows(&self, section: Section) -> bool {
        let Self { feet, eye, .. } = *self;
        // From the garden the house is closed. Once the camera has to stand
        // inside, front and roof make room.
        let closed = self.outside && eye.z < FRONT - 0.95;
        let lounge = self.flat && feet.x < EAST;
        !self.away
            && match section {
                Bedroom => !self.outside && !lounge,
                Backdrop => !self.outside && !self.flat,
                Wing => self.outside || self.flat || feet.z >= 1.6 || eye.z <= HALL,
                Annex => self.shows(Backdrop) && !self.shows(Wing),
                Lid | Cover => lounge && eye.x < EAST + 0.3,
                Quarters => self.flat && !self.shows(Cover),
                Bedding => self.called && self.shows(Quarters),
                Plate => (lounge || self.outside && !closed) && !self.shows(Lid),
                Facade => closed,
                Upright(at, size) if parents(at - 0.1) => {
                    // From the hall it would fill the foreground.
                    let inside = lounge || parents(feet.xz());
                    self.shows(Quarters) && inside && !self.blocked(at, size)
                }
                Upright(at, size) => {
                    // The rooms behind the kitchen would fill the foreground.
                    let near = at.y > KITCHEN - 0.2
                        && self.flat
                        && feet.z < KITCHEN
                        && eye.z > KITCHEN - 1.5;
                    // So would the hall while Leonie is still in her bedroom.
                    let hall = at.y > HALL + 0.3
                        && !self.flat
                        && !self.outside
                        && feet.z < HALL
                        && eye.z > HALL;
                    // Nothing of the house may stand in the picture of the garden.
                    let front = self.outside && !closed;
                    !near && !hall && !front && !self.blocked(at, size)
                }
                Stored(at, size) => {
                    let open = if parents(at) {
                        self.called && !self.hidden_behind(at, size)
                    } else {
                        self.ajar
                    };
                    open && self.shows(Upright(at, size))
                }
                Hanging(at) if parents(at) => self.shows(Bedding) && !self.covered(at),
                Hanging(at) => {
                    // Only the view of the flat passes under the lamps.
                    !self.flat || !self.covered(at)
                }
            }
    }
}

type Sections<'w, 's> = Query<
    'w,
    's,
    (
        &'static Section,
        &'static mut Visibility,
        &'static mut Transform,
        Option<&'static mut Fold>,
    ),
    (Without<Leaf>, Without<Camera3d>),
>;

pub(crate) fn animate(
    game: Res<Journey>,
    camera: Single<&Transform, With<Camera3d>>,
    mut sections: Sections,
    mut doors: Query<(&Leaf, &mut Transform, &mut Visibility), Without<Camera3d>>,
    mut last: Local<u64>,
) {
    let eye = camera.translation;
    let sight = Sight::new(&game, eye);
    let ticks = game.tick.abs_diff(*last);
    *last = game.tick;
    // Walls sink and rise in a quarter of a second, or at once after a leap.
    let step = if ticks > 60 { 1. } else { ticks as f32 * 0.04 };
    for (section, mut vis, mut t, fold) in &mut sections {
        let mut shown = sight.shows(*section);
        if let Some(mut fold) = fold {
            let to = if shown { 1. } else { 0. };
            if fold.0 != to {
                fold.0 = if shown {
                    (fold.0 + step).min(1.)
                } else {
                    (fold.0 - step).max(0.)
                };
                t.scale.y = crate::heart::ease(fold.0, 0., 1.).max(0.01);
            }
            shown = fold.0 > 0.;
        }
        vis.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let line = eye - (game.feet + Vec3::Y * 0.42);
    for (leaf, mut t, mut vis) in &mut doors {
        let d = leaf.0;
        let smooth = game.home.amount(d);
        let mut hidden = !sight.shows(if d == Door::Glass {
            Upright(PANES.0, PANES.1)
        } else {
            Upright(d.center(), vec2(d.width(), 0.1))
        });
        if d == Door::Glass {
            t.translation.x = d.center().x + d.width() * smooth;
        } else {
            let sign = if d == Door::Bedroom { 1. } else { -1. };
            t.rotation = Quat::from_rotation_y(sign * smooth * PI * 0.5);
            // Test the camera ray in hinge space as the panel turns.
            let inv = t.rotation.inverse();
            let local = RayCast3d::new(
                inv * (eye - t.translation),
                Dir3::new(inv * -line).unwrap_or(Dir3::NEG_Y),
                line.length(),
            );
            let panel = Aabb3d::new(vec3(1., 1.45, 0.), vec3(1.15, 1.45, 0.2));
            hidden |= local.aabb_intersection_at(&panel).is_some();
        }
        vis.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Give the named nodes of the flat and of the bedroom their place in the rules.
pub(crate) fn bind(
    mut commands: Commands,
    nodes: Query<(Entity, &bevy::gltf::GltfExtras, &Transform), Added<bevy::gltf::GltfExtras>>,
) {
    for (entity, extras, at) in &nodes {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&extras.value) else {
            continue;
        };
        let Some(id) = value["game_id"].as_str() else {
            continue;
        };
        let mut e = commands.entity(entity);
        if let Some(door) = leaf(id) {
            e.insert(Leaf(door));
        }
        if id.starts_with("wohnung.Sitz.") {
            e.insert(Part::Seat(Spring::Sofa));
        }
        if id == "wohnung.Matratze" {
            e.insert(Part::Seat(Spring::BigBed));
        }
        if id.starts_with("wohnung.Bettkissen.") {
            e.insert(Part::Plump(at.translation));
        }
        if let Some(act) = act(id) {
            e.insert(Living(act, at.translation));
        }
        if let Some(section) = section(id) {
            e.insert(section);
            if matches!(section, Upright(..) | Stored(..) | Hanging(_)) {
                e.insert(Fold(1.));
            }
        }
    }
}

fn leaf(id: &str) -> Option<Door> {
    Some(match id {
        "wohnung.Tuer.Bedroom" => Door::Bedroom,
        "wohnung.Tuer.Pantry" => Door::Pantry,
        "wohnung.Tuer.Entry" => Door::Entry,
        "wohnung.Tuer.Parents" => Door::Parents,
        "wohnung.Glas.0" => Door::Glass,
        _ => return None,
    })
}

/// The glass front with its curtains
const PANES: (Vec2, Vec2) = (vec2(-11.8, FRONT), vec2(8.4, 0.2));

fn section(id: &str) -> Option<Section> {
    match id {
        "zimmer.Ausblick" => return Some(Backdrop),
        "zimmer.Vorraum" => return Some(Annex),
        _ => {}
    }
    let id = id.strip_prefix("wohnung.")?;
    let (name, rest) = id.split_once('.').unwrap_or((id, ""));
    let number = rest.parse::<usize>().ok();
    let wall = |i: usize| {
        let (x, z, w, l) = WALLS[i];
        Upright(vec2(x, z), vec2(w, l))
    };
    Some(match name {
        "Deckel" => Lid,
        "Grundplatte" => Plate,
        "Elternboden" => Quarters,
        "Elternbett" | "Matratze" | "Bettkissen" | "Hausschuhe" | "Nachttische" | "Sessel"
        | "Waeschekorb" | "Frisiertisch" => Bedding,
        "Elterndeckel" => Cover,
        "Nachtsterne" => wall(number?),
        "Spiegel" => Stored(vec2(EAST + 0.15, 11.85), vec2(0.2, 1.3)),
        "Kleiderschrank" => Stored(vec2(0.13, 10.3), vec2(0.4, 2.1)),
        "Sternenvorhang" => Stored(vec2(0.5, 12.2), vec2(0.2, 1.5)),
        "Fassade" => Facade,
        "Wand" => wall(number?),
        "Pendel" | "Kuckuck" => wall(1),
        "Flurfalter" => wall(3),
        "Flurregal" => wall(4),
        "Baender" => Upright(Door::Bedroom.center(), vec2(2., 0.2)),
        "Fernseher" | "Film" => Upright(vec2(-15.53, 0.), vec2(0.3, 3.3)),
        "Regalwand" => Upright(vec2(-15.57, 6.42), vec2(0.4, 7.2)),
        "Kuechenzeile" => Upright(vec2(-8.14, 9.95), vec2(0.4, 4.9)),
        "Vorratsregal" => Stored(vec2(-8.08, 14.24), vec2(0.4, 2.6)),
        "Kisten" => Stored(vec2(-11.35, 14.94), vec2(0.8, 0.9)),
        "Garderobe" | "Jacken" => Stored(vec2(-15.58, 15.92), vec2(0.4, 1.8)),
        "Rahmen" => {
            let d = leaf(&format!("wohnung.Tuer.{rest}"))?;
            Upright(d.center(), vec2(d.width(), 0.2))
        }
        "Zu" => wall([5, 11, 12][number?]),
        "Glas" if number? > 0 => Upright(PANES.0, PANES.1),
        "Vorhang" | "Vorhangstange" | "Ampeln" => Upright(PANES.0, PANES.1),
        "Lampe" => Hanging(vec2([-12.95, -11.45][number?], 5.64)),
        "Reigen" => Hanging(vec2(-11.14, 0.35)),
        "Sternenlampe" => Hanging(vec2(-2.45, 10.9)),
        _ => return None,
    })
}

/// Things that move by themselves
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Pendulum,
    Cuckoo,
    /// Butterflies and rings above the coffee table
    Carousel,
    Lamp(f32),
    /// The lid dances on the soup.
    PotLid,
    // Actors of the film on the screen
    Sun,
    Cloud(f32),
    Hedgehog,
    Wing(f32),
}
/// An act and the place where it starts
#[derive(Component)]
pub(crate) struct Living(Act, Vec3);

fn act(id: &str) -> Option<Act> {
    Some(match id.strip_prefix("wohnung.")? {
        "Pendel" => Act::Pendulum,
        "Kuckuck" => Act::Cuckoo,
        "Reigen" => Act::Carousel,
        "Lampe.0" => Act::Lamp(0.),
        "Lampe.1" => Act::Lamp(1.7),
        "Sternenlampe" => Act::Lamp(0.8),
        "Topfdeckel" => Act::PotLid,
        "Film.Sonne" => Act::Sun,
        "Film.Wolke.0" => Act::Cloud(0.),
        "Film.Wolke.1" => Act::Cloud(2.6),
        "Film.Igel" => Act::Hedgehog,
        "Film.Fluegel.L" => Act::Wing(-1.),
        "Film.Fluegel.R" => Act::Wing(1.),
        _ => return None,
    })
}

/// Every pose is a function of the clock of the game, so a pause holds them all.
pub(crate) fn live(
    game: Res<Journey>,
    fixed: Res<Time<Fixed>>,
    mut things: Query<(&Living, &mut Transform)>,
) {
    if !game.in_home() && !game.outside() {
        return;
    }
    let now = (game.tick as f32 + fixed.overstep_fraction()) * 0.01;
    for (Living(act, home), mut t) in &mut things {
        match *act {
            Act::Pendulum => {
                t.rotation = Quat::from_rotation_x(0.26 * (now * PI).sin());
            }
            Act::Cuckoo => {
                // Three calls every twenty seconds
                let u = now.rem_euclid(20.);
                let out = if u < 3.6 {
                    (u / 1.2 * PI).sin().abs().powf(0.6)
                } else {
                    0.
                };
                t.translation = *home - Vec3::X * (0.19 * out - 0.06);
                t.rotation = Quat::from_rotation_z(0.30 * (u * TAU * 1.7).sin() * out);
            }
            Act::Carousel => {
                t.rotation = Quat::from_rotation_y(0.16 * now)
                    * Quat::from_rotation_z(0.012 * (now * 0.9).sin());
            }
            Act::Lamp(phase) => {
                t.rotation = Quat::from_rotation_z(0.018 * (now * 0.8 + phase).sin())
                    * Quat::from_rotation_x(0.014 * (now * 0.63 + phase * 2.).cos());
            }
            Act::PotLid => {
                // Two quick rattles, then the steam gathers again.
                let u = now.rem_euclid(2.8);
                let hop = (1. - u / 0.9).max(0.) * (u * 15.).sin().abs();
                t.translation = *home + Vec3::Y * 0.028 * hop;
                t.rotation = Quat::from_rotation_z(0.07 * hop * (now * 9.).sin())
                    * Quat::from_rotation_y(0.04 * now);
            }
            Act::Sun => t.rotation = Quat::from_rotation_x(0.22 * now),
            Act::Cloud(phase) => {
                t.translation = *home + Vec3::Z * 0.22 * (now * 0.21 + phase).sin();
            }
            Act::Hedgehog => {
                // It trots over the hill, looks up at the butterfly and turns back.
                let u = (now * 0.30).sin();
                let way = (now * 0.30).cos();
                let trot = way.abs().min(0.3) / 0.3;
                let along = 0.62 * u;
                t.translation = *home
                    + vec3(
                        0.,
                        0.045 * trot * (now * 6.5).sin().abs() + 0.05 * (along * 3.).cos(),
                        -along,
                    );
                // A flat figure mirrors by turning around its own height.
                t.scale.z = (way * 5.).clamp(-1., 1.);
                t.rotation = Quat::from_rotation_x(0.10 * trot * (now * 6.5).cos());
            }
            Act::Wing(side) => {
                let a = now * 0.62;
                let path = vec3(0., 0.17 * (a * 1.9).sin(), 0.55 * a.sin());
                t.translation = *home + path;
                let beat = 0.62 + 0.38 * (now * 8.5).sin();
                t.scale.z = beat;
                t.rotation = Quat::from_rotation_x(0.35 * (a * 1.3).cos() - 0.05 * side);
            }
        }
    }
}

pub(super) fn build(k: &mut Kit, server: &AssetServer) {
    k.commands.spawn((
        Name::new("Unsere Wohnung"),
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("wohnung/Wohnung.glb"))),
        Wing,
    ));
    for (x0, z0, x1, z1) in [
        (WEST, FRONT, EAST, KITCHEN),
        (EAST, HALL, 0.6, 7.5),
        (WEST, KITCHEN, -12.5, 17.2),
        (-12., KITCHEN, EAST, 15.7),
        (EAST, PARENTS, 0.6, BACK),
    ] {
        k.solid(
            vec3((x0 + x1) / 2., -0.16, (z0 + z1) / 2.),
            vec3(x1 - x0, 0.32, z1 - z0),
        );
    }
    for piece in PIECES {
        let (x, z) = piece.at.into();
        k.solid(
            vec3(x, piece.height / 2., z),
            vec3(piece.size.x, piece.height, piece.size.y),
        );
    }
    // A row of little stitched footprints leads from the slide towards the
    // opening, visible even when the foreground walls are cut away.
    k.parent = None;
    k.stuff = "filz";
    for i in 0..6 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = vec3(-1.9 + side * 0.14, 0.067, 2.56 + i as f32 * 0.34);
        k.oval(p, vec3(0.13, 0.019, 0.2), GOLD);
        for n in -1..=1 {
            k.oval(
                p + vec3(n as f32 * 0.06, 0., 0.135),
                vec3(0.053, 0.02, 0.066),
                GOLD,
            );
        }
    }
    for (at, power, range, color) in [
        (vec3(-12.95, 2.75, 5.64), 26000., 5.5, 0xffd9a8),
        (vec3(-11.45, 2.75, 5.64), 26000., 5.5, 0xffd9a8),
        (vec3(-7.98, 1.75, 2.86), 15000., 3.8, 0xffb878),
        (vec3(-10., 3.2, 9.9), 42000., 6., 0xffe6c8),
        (vec3(-3.5, 3.3, 6.2), 52000., 6.5, 0xffe2c0),
        (vec3(-14.3, 3.4, 14.8), 42000., 6., 0xffdfb8),
        (vec3(-10., 3.4, 14.2), 36000., 5.5, 0xffdfb8),
        // The parents' room: its ceiling and the two small lamps
        (vec3(-2.6, 3.4, 10.6), 46000., 6.5, 0xffe0c4),
        (vec3(-6.42, 1.25, 8.1), 9000., 2.8, 0xffc98a),
        (vec3(-3.38, 1.25, 8.1), 9000., 2.8, 0xffc98a),
    ] {
        k.commands.spawn((
            PointLight {
                intensity: power,
                range,
                radius: 0.6,
                color: colour(color),
                ..default()
            },
            Transform::from_translation(at),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sight(feet: Vec3, eye: Vec3) -> Sight {
        let mut game = Journey::default();
        game.feet = feet;
        Sight::new(&game, eye)
    }

    #[test]
    fn painted_view_never_stands_in_the_real_garden() {
        // Everywhere on the meadow, with the camera all around Leonie
        for x in -8..=8 {
            for z in -4..=7 {
                let feet = crate::garden::at(x as f32, 0.01, z as f32);
                for turn in 0..12 {
                    let a = turn as f32 * TAU / 12.;
                    let s = sight(feet, feet + vec3(6. * a.sin(), 4., 6. * a.cos()));
                    assert!(s.outside);
                    assert!(!s.shows(Backdrop) && !s.shows(Annex), "{feet} {turn}");
                    assert!(!s.shows(Bedroom));
                    // Either the house is closed or the camera stands inside.
                    assert_ne!(s.shows(Facade), s.shows(Plate));
                }
            }
        }
        // In the flat the glass front shows the garden itself.
        let lounge = sight(vec3(-11., 0.01, 0.), vec3(-11., 6.6, 6.4));
        assert!(!lounge.shows(Backdrop) && !lounge.shows(Annex) && lounge.shows(Wing));
        // The bedroom keeps its painted view.
        let bedroom = sight(vec3(0., 0.01, 0.), vec3(0., 5.5, 7.));
        assert!(bedroom.shows(Backdrop) && bedroom.shows(Annex) && !bedroom.shows(Wing));
    }

    #[test]
    fn walls_make_room_only_when_they_stand_in_the_way() {
        let wall = |i: usize| section(&format!("wohnung.Wand.{i}")).unwrap();
        let cook = sight(vec3(-10., 0.01, 9.5), vec3(-10., 7.2, 15.9));
        assert!(cook.shows(wall(0)) && cook.shows(wall(1)));
        // Partition to the pantry and the walls behind it
        for i in [8, 10, 11, 13] {
            assert!(!cook.shows(wall(i)), "{i}");
        }
        // The hall stays out of the view of the bedroom.
        let slide = sight(vec3(-1.9, 0.01, 2.6), vec3(-1.9, 6.6, 9.4));
        assert!(!slide.shows(wall(5)) && !slide.shows(wall(6)));
        // Shelves behind closed doors cost nothing until Leonie goes there.
        let shelf = section("wohnung.Vorratsregal").unwrap();
        assert!(!cook.shows(shelf));
        let pantry = sight(vec3(-10., 0.01, 14.2), vec3(-10., 7.2, 20.6));
        assert!(pantry.shows(shelf) && pantry.shows(wall(8)));
        let pane = section("wohnung.Glas.1").unwrap();
        assert!(cook.shows(pane));
        let terrace = sight(vec3(-10., 0.01, -6.), vec3(-10., 6.5, 2.));
        assert!(!terrace.shows(pane) && !terrace.shows(wall(0)) && !terrace.shows(wall(1)));
    }

    #[test]
    fn the_parents_room_is_covered_until_leonie_comes_near() {
        let of = |id: &str| section(&format!("wohnung.{id}")).unwrap();
        let (floor, bed, cover) = (of("Elternboden"), of("Matratze"), of("Elterndeckel"));
        let (closet, wall) = (of("Kleiderschrank"), of("Wand.16"));
        let see = |feet: Vec3, open: bool| {
            let mut game = Journey::default();
            game.feet = feet;
            if open {
                game.home = crate::home::Home::unlocked();
            }
            Sight::new(&game, feet + vec3(0., 5.4, 4.1))
        };
        // From the kitchen a cover lies on it, whether its door is open or not.
        for open in [false, true] {
            let s = see(vec3(-9.6, 0.01, 9.6), open);
            assert!(s.shows(cover));
            assert!([floor, bed, closet, wall].iter().all(|x| !s.shows(*x)));
        }
        // In the hall the bed is there as soon as the door opens. Nothing high
        // stands in front of the camera.
        let hall = vec3(-1.9, 0.01, 6.);
        let s = see(hall, false);
        assert!(!s.shows(cover) && s.shows(floor) && !s.shows(bed) && !s.shows(closet));
        let s = see(hall, true);
        assert!(s.shows(bed) && !s.shows(closet) && !s.shows(of("Wand.15")));
        // Inside everything stands except for the wall towards the camera.
        let s = see(vec3(-2.4, 0.01, 11.), false);
        assert!(s.shows(bed) && s.shows(closet) && s.shows(of("Wand.15")));
        assert!(!s.shows(cover) && !s.shows(wall));
        // Behind the wardrobe she would vanish, so it makes room like a wall.
        assert!(!see(vec3(0.02, 0.01, 8.62), true).shows(closet));
        assert!(see(vec3(-0.9, 0.01, 8.9), true).shows(closet));
        // Neither the garden nor Leonie's bedroom sees any of it.
        for feet in [crate::garden::at(0., 0.01, 2.), vec3(0., 0.01, 2.)] {
            let s = see(feet, true);
            assert!([floor, bed, closet, cover].iter().all(|x| !s.shows(*x)));
        }
    }

    #[test]
    fn model_of_the_flat_fits_the_floor_plan() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/wohnung/Wohnung.glb");
        let b = std::fs::read(path).unwrap();
        let length = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        let model: serde_json::Value = serde_json::from_slice(&b[20..20 + length]).unwrap();
        let nodes = model["nodes"].as_array().unwrap();
        let bounds = |id: &str| {
            let id = format!("wohnung.{id}");
            let node = nodes
                .iter()
                .find(|n| n["extras"]["game_id"] == id)
                .unwrap_or_else(|| panic!("missing {id}"));
            let v = |p: &serde_json::Value| {
                Vec3::from_array(serde_json::from_value(p.clone()).unwrap())
            };
            let at = node.get("translation").map_or(Vec3::ZERO, v);
            let mesh = &model["meshes"][node["mesh"].as_u64().unwrap() as usize];
            let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
            for part in mesh["primitives"].as_array().unwrap() {
                let i = part["attributes"]["POSITION"].as_u64().unwrap() as usize;
                lo = lo.min(v(&model["accessors"][i]["min"]) + at);
                hi = hi.max(v(&model["accessors"][i]["max"]) + at);
            }
            (lo, hi)
        };
        for (i, (x, z, w, l)) in WALLS.into_iter().enumerate() {
            let (lo, hi) = bounds(&format!("Sockel.{i}"));
            let mid = (lo + hi) * 0.5;
            assert!(mid.xz().distance(vec2(x, z)) < 0.01, "Sockel.{i}");
            assert!(((hi - lo).xz() - vec2(w, l)).max_element() < 0.12);
        }
        // Tops where Leonie stands or puts down a toy
        for id in ["Sitz.0", "Sitz.1", "Matratze"] {
            let top = crate::home::SEAT;
            assert!(
                (bounds(id).1.y - top).abs() < 0.03,
                "{id}: {}",
                bounds(id).1.y
            );
        }
        // Furniture stays inside the boxes that stop her.
        for (id, piece, slack) in [
            ("Sofa", 0, 0.12),
            ("Schreibtisch", 1, 0.06),
            ("Couchtisch", 3, 0.06),
            ("Sitzbank", 5, 0.06),
            ("Regalwand", 6, 0.12),
            ("Kuechenzeile", 7, 0.12),
            ("Kochinsel", 8, 0.08),
            ("Kisten", 9, 0.08),
            ("Vorratsregal", 10, 0.08),
            ("Garderobe", 11, 0.12),
            ("Elternbett", 18, 0.12),
            ("Matratze", 18, 0.12),
            ("Kleiderschrank", 21, 0.10),
            ("Frisiertisch", 22, 0.06),
            ("Sessel", 23, 0.06),
            ("Waeschekorb", 24, 0.08),
        ] {
            let p = &PIECES[piece];
            let (lo, hi) = bounds(id);
            assert!(
                (lo.xz() - (p.at - p.size * 0.5)).min_element() > -slack
                    && (hi.xz() - (p.at + p.size * 0.5)).max_element() < slack,
                "{id}: {lo} {hi}"
            );
        }
        // Everything the rules and the clock know by name exists.
        for id in [
            "Deckel",
            "Grundplatte",
            "Fassade",
            "Reigen",
            "Film.Igel",
            "Topfdeckel",
            "Elternboden",
            "Elterndeckel",
            "Nachtsterne.6",
            "Nachttische",
            "Hausschuhe",
            "Bettkissen.0",
            "Bettkissen.1",
            "Spiegel",
            "Sternenvorhang",
            "Sternenlampe",
        ] {
            bounds(id);
            assert!(
                section(&format!("wohnung.{id}")).is_some()
                    || act(&format!("wohnung.{id}")).is_some()
            );
        }
        for d in ["Bedroom", "Pantry", "Entry", "Parents"] {
            let door = leaf(&format!("wohnung.Tuer.{d}")).unwrap();
            let (lo, hi) = bounds(&format!("Tuer.{d}"));
            assert!((lo.x + 1. - door.center().x).abs() < 0.05 && hi.x - lo.x < 2.05);
        }
    }
}
