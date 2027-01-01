//! The flat around the bedroom. art/wohnung builds the models, this file decides
//! what the camera sees of them and moves everything that lives there.
use super::*;
use crate::{
    bath::TUB,
    heart::ease,
    home::{
        BACK, BATH, BATH_END, BIG_BED, CLOSET, CLOSET_EAST, CLOSET_SOUTH, Door, EAST, FRONT, HALL,
        KITCHEN, PARENTS, PIECES, PORCH, SIDE, Spring, WALLS, WEST, bathroom, closet, parents,
    },
    wash::{BASINS, FLUSH, LOOS},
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
    /// The same in the bathroom, only while its door is open
    Tiles,
    /// Floor of the guest toilet
    Matting,
    /// Everything low in a room behind a door. It only has to be there once that opens.
    Low(Vec2),
    /// Cover of the parents' room, seen from the living room and the kitchen
    Cover,
    /// Cover of the bathroom, also seen from the parents' room and from the hall
    Awning,
    /// Cover of the guest toilet, seen from the entrance while its door is shut
    Shade,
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
    /// And into the parents' room, the bathroom and the guest toilet?
    called: [bool; 3],
}
impl Sight {
    fn new(game: &Journey, eye: Vec3) -> Self {
        Self {
            feet: game.player.feet,
            eye,
            outside: game.outside(),
            flat: game.in_home(),
            away: game.at_tree() || game.in_tunnel() || game.passage.glade(),
            ajar: game.player.feet.z > KITCHEN - 0.2 && !parents(game.player.feet.xz())
                || game.home.amount(Door::Pantry) > 0.
                || game.home.amount(Door::Entry) > 0.,
            called: [
                parents(game.player.feet.xz()) || game.home.amount(Door::Parents) > 0.,
                bathroom(game.player.feet.xz()) || game.home.amount(Door::Bath) > 0.,
                closet(game.player.feet.xz()) || game.home.amount(Door::Guest) > 0.,
            ],
        }
    }
    /// Can anyone look into the room behind a door in which this stands?
    fn opened(&self, at: Vec2) -> bool {
        if parents(at) {
            self.called[0]
        } else if bathroom(at) {
            self.called[1]
        } else if closet(at) {
            self.called[2]
        } else {
            self.ajar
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
    /// Would the cover of the room from `a` to `b` come between the camera and Leonie?
    fn veiled(&self, a: Vec2, b: Vec2) -> bool {
        (0..=24).any(|i| {
            let p = self.eye.lerp(self.feet + Vec3::Y * 0.6, i as f32 / 24.);
            let out = (a - p.xz()).max(p.xz() - b).max_element();
            p.y < 4.0 && out < 0.05 || i == 0 && out < 0.5
        })
    }
    fn shows(&self, section: Section) -> bool {
        let Self { feet, eye, .. } = *self;
        // From the garden the house is closed. Once the camera has to stand
        // inside, front and roof make room.
        let closed = self.outside && eye.z < FRONT - 0.95;
        let lounge = self.flat && feet.x < EAST;
        // The bathroom is only open towards the hall.
        let hall = self.flat && feet.x >= EAST && !parents(feet.xz());
        !self.away
            && match section {
                Bedroom => !self.outside && !lounge,
                Backdrop => !self.outside && !self.flat,
                Wing => self.outside || self.flat || feet.z >= 1.6 || eye.z <= HALL,
                Annex => self.shows(Backdrop) && !self.shows(Wing),
                Lid | Cover => lounge && eye.x < EAST + 0.3,
                Quarters => self.flat && !self.shows(Cover),
                Tiles => hall && !self.shows(Awning),
                Awning => {
                    let shut = if lounge {
                        self.shows(Cover)
                    } else {
                        !hall || !self.called[1]
                    };
                    self.flat && shut && !self.veiled(vec2(BATH, HALL), vec2(BATH_END, PARENTS))
                }
                // Seen from the pantry it would fill the foreground.
                Shade => {
                    let room = [vec2(SIDE, CLOSET), vec2(CLOSET_EAST, CLOSET_SOUTH)];
                    self.flat
                        && !self.called[2]
                        && feet.x < SIDE
                        && feet.z > KITCHEN
                        && !self.veiled(room[0], room[1])
                }
                Matting => !self.shows(Shade) && self.shows(Wing),
                Low(at) if parents(at) => self.opened(at) && self.shows(Quarters),
                Low(at) if bathroom(at) => self.opened(at) && hall,
                Low(at) => self.opened(at) && self.flat,
                Plate => (lounge || self.outside && !closed) && !self.shows(Lid),
                Facade => closed,
                Upright(at, size) if parents(at - 0.1) => {
                    // From the hall it would fill the foreground.
                    let inside = lounge || parents(feet.xz());
                    self.shows(Quarters) && inside && !self.blocked(at, size)
                }
                Upright(at, size) if bathroom(at) || closet(at) => {
                    // Nobody looks through the wall towards the camera, not even from
                    // the side.
                    let front = at.y >= CLOSET_SOUTH || bathroom(at) && at.y >= PARENTS;
                    let shut = front && eye.z > at.y;
                    self.shows(Low(at)) && !shut && !self.blocked(at, size)
                }
                // Beside the door of the guest toilet it would hide the open room.
                Upright(at, _)
                    if at.x == SIDE && at.y > PORCH && !closet(feet.xz()) && !self.shows(Shade) =>
                {
                    false
                }
                Upright(at, size) => {
                    // The rooms behind the kitchen would fill the foreground.
                    let near = at.y > KITCHEN - 0.2
                        && self.flat
                        && feet.z < KITCHEN
                        && eye.z > KITCHEN - 1.5;
                    // So would the hall while Leonie is still in her bedroom.
                    let hall = at.y > HALL + 0.1
                        && !self.flat
                        && !self.outside
                        && feet.z < HALL
                        && eye.z > HALL;
                    // Nothing of the house may stand in the picture of the garden.
                    let front = self.outside && !closed;
                    !near && !hall && !front && !self.blocked(at, size)
                }
                Stored(at, size) => {
                    // The narrow shelves of the pantry never hide her.
                    let own = parents(at) || bathroom(at) || closet(at);
                    self.opened(at)
                        && !(own && self.hidden_behind(at, size))
                        && self.shows(Upright(at, size))
                }
                Hanging(at) if parents(at) => self.shows(Low(at)) && !self.covered(at),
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
    let line = eye - (game.player.feet + Vec3::Y * 0.42);
    for (leaf, mut t, mut vis) in &mut doors {
        let d = leaf.0;
        let smooth = game.home.amount(d);
        let mut hidden = !sight.shows(if d == Door::Glass {
            Upright(PANES.0, PANES.1)
        } else {
            Upright(d.center(), d.span(0.1))
        });
        if d == Door::Glass {
            t.translation.x = d.center().x + d.width() * smooth;
        } else {
            // The model of every panel points to the right of its hinge.
            let quarters = match d {
                Door::Bedroom => smooth,
                Door::Bath | Door::Guest => 1. - smooth,
                _ => -smooth,
            };
            t.rotation = Quat::from_rotation_y(quarters * PI * 0.5);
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
        "wohnung.Tuer.Bath" => Door::Bath,
        "wohnung.Tuer.Guest" => Door::Guest,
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
        | "Waeschekorb" | "Frisiertisch" => Low(BIG_BED),
        "Badboden" => Tiles,
        "Beet" => Quarters,
        "Baddeckel" => Awning,
        "WCdeckel" => Shade,
        "WCboden" => Matting,
        "Wanne" | "Schaum" | "Ente" | "Dusche" | "Waschtisch" | "Handtuchregal" | "Badematte"
        | "BadWC" | "BadKasten" | "BadWasser" | "BadKette" | "Tritt" => Low(TUB),
        "Strahl" => Low([LOOS[0], TUB, BASINS[2].xz()][number?]),
        "Duschvorhang" => Stored(vec2(5.72, 5.78), vec2(0.84, 0.1)),
        "Wal" => wall(18),
        "Badspiegel" => wall(19),
        "WC" | "Spuelkasten" | "WCwasser" | "Kette" | "Gaestebecken" | "Rollenhocker"
        | "WCmatte" => Low(LOOS[0]),
        "WCbilder" => Stored(vec2(-10.85, CLOSET + 0.1), vec2(3.3, 0.2)),
        "WCspiegel" => wall(22),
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
            Upright(d.center(), d.span(0.2))
        }
        "Zu" => wall(12),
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
    // The bathroom and the guest toilet
    Foam,
    Duck,
    Chain(usize),
    Swirl(usize),
    /// The water of a tap
    Jet(usize),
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
        "Schaum" => Act::Foam,
        "Ente" => Act::Duck,
        "Kette" => Act::Chain(0),
        "BadKette" => Act::Chain(1),
        "WCwasser" => Act::Swirl(0),
        "BadWasser" => Act::Swirl(1),
        "Strahl.0" => Act::Jet(0),
        "Strahl.1" => Act::Jet(1),
        "Strahl.2" => Act::Jet(2),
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
    frame: Res<crate::clock::Frame>,
    mut things: Query<(&Living, &mut Transform)>,
) {
    if !matches!(
        game.location().place,
        crate::location::Place::Garden | crate::location::Place::Home
    ) {
        return;
    }
    let ahead = frame.fraction();
    let now = frame.seconds(game.tick);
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
            Act::Foam => {
                // It breathes a little and bulges when somebody falls into it.
                let wave = game.sway(ahead);
                let calm = 0.006 * (now * 1.1).sin();
                t.scale = vec3(1. + 0.012 * wave, 1. + calm + 0.07 * wave, 1.);
            }
            Act::Duck => {
                // It swims on the foam and makes room for everybody who sits there.
                let wave = game.sway(ahead);
                let mut at = home.xz() + 0.03 * vec2((now * 0.5).sin(), 0.5 * (now * 0.37).cos());
                for who in [game.player.feet, game.heart.companion] {
                    let away = at - who.xz();
                    let near = away.length().max(0.01);
                    at += away / near * (0.40 - near).max(0.);
                }
                let half = crate::bath::TUB_HALF - vec2(0.24, 0.24);
                let at = at.clamp(crate::bath::TUB - half, crate::bath::TUB + half);
                let bob = 0.008 * (now * 1.7).sin() + 0.07 * wave;
                t.translation = vec3(at.x, home.y + bob, at.y);
                t.rotation = Quat::from_rotation_y(0.22 * (now * 0.31).sin())
                    * Quat::from_rotation_z(0.06 * (now * 1.7).cos() + 0.28 * wave);
            }
            Act::Chain(loo) => {
                let (mut down, mut sway) = (0., 0.02 * (now * 1.1).sin());
                if let Some(u) = game.rush(loo, ahead) {
                    let s = u * FLUSH as f32 * 0.01;
                    down = ease(s, 0., 0.16) - ease(s, 0.30, 0.52);
                    let free = (s - 0.4).max(0.);
                    sway += 0.20 * (free * 7.5).sin() * (-free * 1.3).exp() * (1. - u);
                }
                t.translation = *home - Vec3::Y * 0.09 * down;
                t.rotation = Quat::from_rotation_z(sway);
            }
            Act::Swirl(loo) => {
                // The water runs away in a whirl, then the bowl fills again.
                let u = game.rush(loo, ahead).unwrap_or(0.);
                let away = ease(u, 0.10, 0.45) - ease(u, 0.58, 0.95);
                let turn = 0.25 * now + 5. * TAU * ease(u, 0.02, 0.85);
                t.translation = *home - Vec3::Y * 0.05 * away;
                t.scale = vec3(1. - 0.42 * away, 1. + 3. * away, 1. - 0.42 * away);
                t.rotation = Quat::from_rotation_y(-turn);
            }
            Act::Jet(basin) => {
                // It grows down from the tap and ripples while it runs.
                let run = game.jet(basin, ahead);
                let wide = run * (1. + 0.05 * (now * 23.).sin());
                t.scale = vec3(wide, run, wide);
                t.rotation = Quat::from_rotation_y(5. * now);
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

pub(super) fn build(k: &mut Kit) {
    k.commands.spawn((
        Name::new("Unsere Wohnung"),
        crate::props::LocalScene("wohnung/Wohnung.glb"),
        Wing,
    ));
    for (x0, z0, x1, z1) in [
        (WEST, FRONT, EAST, KITCHEN),
        (EAST, HALL, BATH_END, PARENTS),
        (WEST, KITCHEN, SIDE, PORCH),
        (SIDE, KITCHEN, EAST, CLOSET),
        (SIDE, CLOSET, CLOSET_EAST, CLOSET_SOUTH),
        (EAST, PARENTS, BATH, BACK),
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
        // The bathroom and the guest toilet
        (vec3(3.4, 3.3, 6.2), 46000., 6., 0xfff0dc),
        (vec3(-10.9, 3.3, 17.5), 34000., 5., 0xffe6d8),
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
        game.player.feet = feet;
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
        for i in [8, 10, 11, 13, 21, 22, 23] {
            assert!(!cook.shows(wall(i)), "{i}");
        }
        // The hall stays out of the view of the bedroom.
        let slide = sight(vec3(-1.9, 0.01, 2.6), vec3(-1.9, 6.6, 9.4));
        assert!(
            [5, 6, 17, 18, 19, 20]
                .iter()
                .all(|i| !slide.shows(wall(*i)))
        );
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
            game.player.feet = feet;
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
    fn bathroom_and_guest_toilet_open_only_with_their_doors() {
        let of = |id: &str| section(&format!("wohnung.{id}")).unwrap();
        let see = |feet: Vec3, door: Option<Door>| {
            let mut game = Journey::default();
            game.player.feet = feet;
            if let Some(door) = door {
                game.home.swing_open(door);
                (0..50).for_each(|_| game.home.step(feet.xz()));
            }
            Sight::new(&game, feet + vec3(0., 5.4, 4.1))
        };
        let (tiles, foam, cover) = (of("Badboden"), of("Schaum"), of("Baddeckel"));
        let (curtain, end) = (of("Duschvorhang"), of("Wand.19"));
        let hall = vec3(-0.8, 0.01, 6.);
        let s = see(hall, None);
        assert!(s.shows(cover) && !s.shows(tiles) && !s.shows(foam) && !s.shows(end));
        let s = see(hall, Some(Door::Bath));
        assert!([tiles, foam, curtain, end].iter().all(|x| s.shows(*x)));
        // Inside, only what stands between her and the camera makes room.
        let s = see(vec3(3.2, 0.01, 6.4), None);
        assert!(
            [tiles, foam, curtain, end, of("Wal")]
                .iter()
                .all(|x| s.shows(*x))
        );
        assert!(!s.shows(of("Wand.20")) && !s.shows(cover));
        assert!(!see(hall, Some(Door::Bath)).shows(of("Wand.20")));
        assert!(!see(vec3(5.7, 0.01, 5.2), None).shows(curtain));
        // The parents' room and the kitchen only see its cover.
        for feet in [vec3(-1., 0.01, 9.), vec3(-9.6, 0.01, 9.6)] {
            let s = see(feet, Some(Door::Bath));
            assert!(s.shows(cover) && !s.shows(tiles) && !s.shows(foam) && !s.shows(end));
        }
        let (bowl, wall) = (of("WC"), of("Wand.22"));
        let entry = vec3(-13.6, 0.01, 16.4);
        // No cover comes between her and a camera that was turned.
        let turned = |feet: Vec3, side: f32| {
            let mut game = Journey::default();
            game.player.feet = feet;
            Sight::new(&game, feet + vec3(side, 5.4, 2.9))
        };
        assert!(!turned(hall, 2.9).shows(cover) && turned(hall, 2.9).shows(tiles));
        assert!(turned(hall, -2.9).shows(cover));
        let (floor, lid) = (of("WCboden"), of("WCdeckel"));
        assert!(!turned(vec3(-13.6, 0.01, 16.4), 2.9).shows(lid));
        let s = see(entry, None);
        assert!(s.shows(lid) && !s.shows(bowl) && !s.shows(wall) && !s.shows(floor));
        let s = see(entry, Some(Door::Guest));
        assert!(!s.shows(lid) && s.shows(bowl) && s.shows(floor));
        assert!(!see(vec3(-9.6, 0.01, 14.), None).shows(lid));
        let s = see(vec3(-10.8, 0.01, 17.4), None);
        assert!(s.shows(bowl) && s.shows(wall) && s.shows(floor));
        assert!(!s.shows(of("Wand.23")) && !s.shows(lid));
        for feet in [crate::garden::at(0., 0.01, 2.), vec3(0., 0.01, 2.)] {
            for door in [Door::Bath, Door::Guest] {
                let s = see(feet, Some(door));
                assert!(
                    [tiles, foam, cover, end, bowl, wall]
                        .iter()
                        .all(|x| !s.shows(*x))
                );
            }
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
            ("Wanne", 25, 0.06),
            ("Duschvorhang", 26, 0.08),
            ("Waschtisch", 27, 0.06),
            ("Handtuchregal", 28, 0.06),
            ("WC", 29, 0.08),
            ("Gaestebecken", 30, 0.06),
            ("Rollenhocker", 31, 0.06),
            ("BadWC", 32, 0.08),
            ("Tritt", 33, 0.04),
            ("Kuechentritt", 34, 0.04),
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
            "Badboden",
            "Baddeckel",
            "WCdeckel",
            "WCboden",
            "Beet",
            "Schaum",
            "Ente",
            "Dusche",
            "Wal",
            "Badspiegel",
            "WCwasser",
            "Spuelkasten",
            "Badematte",
            "WCmatte",
            "Kette",
            "WCbilder",
            "WCspiegel",
            "BadKasten",
            "BadWasser",
            "BadKette",
            "Strahl.0",
            "Strahl.1",
            "Strahl.2",
        ] {
            bounds(id);
            assert!(
                section(&format!("wohnung.{id}")).is_some()
                    || act(&format!("wohnung.{id}")).is_some()
            );
        }
        // The water falls out of the taps.
        for (i, jet) in crate::wash::JETS.into_iter().enumerate() {
            let (lo, hi) = bounds(&format!("Strahl.{i}"));
            let top = vec3(lo.x.midpoint(hi.x), hi.y, lo.z.midpoint(hi.z));
            assert!(top.distance(jet) < 0.01, "{i}: {top}");
        }
        for d in ["Bedroom", "Pantry", "Entry", "Parents", "Bath", "Guest"] {
            let door = leaf(&format!("wohnung.Tuer.{d}")).unwrap();
            let (lo, hi) = bounds(&format!("Tuer.{d}"));
            // The hinge sits at the left end or at the one towards the camera.
            let hinge = door.center() + door.span(0.) * if door.sideways() { 0.5 } else { -0.5 };
            assert!((lo.x - hinge.x).abs() < 0.05 && hi.x - lo.x < 2.05, "{d}");
            assert!(((lo.z + hi.z) * 0.5 - hinge.y).abs() < 0.05, "{d}");
        }
    }
}
