//! A library owns only render children. Gameplay anchors and the two rigs survive travel.
use super::*;
use crate::{
    Menu,
    location::Place,
    portal::{ARCH, BACK},
};

const ISLAND: usize = 4;
const PARK: usize = 7;
const WOOD: usize = 8;
pub(super) fn managed(id: usize) -> bool {
    matches!(id, ISLAND | WOOD | PARK)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum State {
    #[default]
    Unloaded,
    Loading,
    Ready,
    Active,
    Suspended,
    Failed,
}
use self::State::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Demand {
    Off,
    Warm,
    Show,
}
use Demand::*;

fn demand(id: usize, game: &Journey, title: bool) -> Demand {
    use Place::*;
    let place = game.location().place;
    match id {
        ISLAND if title || matches!(place, Island | Glade) => Show, // Blossom shared by both ends.
        ISLAND
            if game.passage.start().is_some()
                || (place == Garden
                    && game.lumies.portal_ready()
                    && game.player.feet.distance(ARCH) < 6.) =>
        {
            Warm
        }
        WOOD if place == Glade => Show,
        WOOD if place == Island && (game.climb.next().is_none() || game.passing().is_some()) => {
            Warm
        }
        PARK if matches!(place, Room | Home | Garden) => Show,
        PARK if title => Warm,
        PARK if place == Tunnel || (place == Island && game.player.feet.distance(BACK) < 2.9) => {
            Warm
        }
        PARK | WOOD | ISLAND => Off,
        _ => Show,
    }
}

#[derive(Default)]
pub(super) struct Library {
    state: State,
    handle: Option<Handle<Gltf>>,
    pub(super) nodes: HashMap<String, GltfNode>,
    pub(super) paints: HashMap<AssetId<GltfMaterial>, Paint>,
}
#[derive(Resource, Default)]
pub(crate) struct Stock(pub(super) [Library; FILES.len()]);

/// A blocked exit leaves the player at the source. Never save a fallback over
/// an island checkpoint if the title's island failed to load.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Access {
    pub island_blocked: bool,
    pub glade_blocked: bool,
    pub garden_blocked: bool,
    pub failed: bool,
    pub hold: bool,
}
impl Stock {
    fn plan(&self, game: &Journey, title: bool) -> [Demand; FILES.len()] {
        let mut plan = std::array::from_fn(|id| demand(id, game, title));
        // Continue can start at LAND, beyond the apple's preload radius.
        // Keep a complete fallback until the island is known to be usable.
        if game.passage.island() && self.access().island_blocked {
            plan[PARK] = Warm;
        }
        plan
    }

    fn access(&self) -> Access {
        let blocked = |i: usize| !matches!(self.0[i].state, Active | Ready | Suspended);
        Access {
            island_blocked: blocked(ISLAND),
            glade_blocked: blocked(WOOD),
            garden_blocked: blocked(PARK),
            hold: false,
            failed: self.0.iter().any(|lib| lib.state == Failed),
        }
    }
}

#[derive(Component)]
pub(crate) struct Owned(pub(super) usize);

fn failed<A: Asset>(server: &AssetServer, handle: &Handle<A>) -> bool {
    server.load_state(handle).is_failed()
        || server.recursive_dependency_load_state(handle).is_failed()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn manage(
    mut commands: Commands,
    mut game: ResMut<Journey>,
    menu: Res<Menu>,
    mut stock: ResMut<Stock>,
    files: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    shapes: Res<Assets<GltfMesh>>,
    server: Res<AssetServer>,
    roots: Query<(Entity, &Owned, &ChildOf)>,
) {
    let plan = stock.plan(&game, menu.at_title());
    for (id, lib) in stock.0.iter_mut().enumerate() {
        let want = plan[id];
        if want == Off {
            if lib.state != Unloaded {
                for (root, owner, parent) in &roots {
                    if owner.0 == id {
                        commands.entity(root).despawn();
                        commands.entity(parent.parent()).remove::<Furnished>();
                    }
                }
                *lib = default();
            }
            continue;
        }
        if lib.state == Unloaded {
            lib.handle = Some(server.load(FILES[id]));
            lib.state = Loading;
        }
        if lib.state == Loading {
            let handle = lib.handle.as_ref().unwrap();
            if failed(&server, handle) {
                lib.state = Failed;
                continue;
            }
            let Some(file) = files
                .get(handle)
                .filter(|_| server.is_loaded_with_dependencies(handle))
            else {
                continue;
            };
            for (name, node) in &file.named_nodes {
                if let Some(node) = nodes.get(node) {
                    lib.nodes.insert(name.to_string(), node.clone());
                }
            }
            for (name, material) in &file.named_materials {
                if let Some(handle) = material
                    .path()
                    .and_then(|path| server.get_handle(format!("{path}/std")))
                {
                    lib.paints.insert(material.id(), (name.to_string(), handle));
                }
            }
            let essential: &[&str] = match id {
                ISLAND => &[
                    "Inselboden",
                    "Inselherzbaum",
                    "Torkranz",
                    "Torblatt1",
                    "Torblatt2",
                    "Torkelch",
                ],
                PARK => &[
                    crate::playground::MODEL_GROUND,
                    crate::playground::MODEL_TOWER,
                    crate::playground::MODEL_FRAME,
                ],
                WOOD => &["Lichtungsboden", "Moosrücken", "Torbett"],
                _ => &[],
            };
            let complete = essential.iter().all(|&name| {
                lib.nodes
                    .get(name)
                    .and_then(|n| n.mesh.as_ref())
                    .and_then(|m| shapes.get(m))
                    .is_some_and(|mesh| {
                        !mesh.primitives.is_empty()
                            && mesh.primitives.iter().all(|p| {
                                p.material
                                    .as_ref()
                                    .is_some_and(|m| lib.paints.contains_key(&m.id()))
                            })
                    })
            });
            if !complete {
                error!("Missing essential scenery in {}", FILES[id]);
                *lib = Library {
                    state: Failed,
                    ..default()
                };
                continue;
            }
            lib.state = Ready;
        }
        lib.state = match (lib.state, want) {
            (Ready | Suspended, Show) => Active,
            (Active, Warm) => Suspended,
            (other, _) => other,
        };
    }
    game.access = stock.access();
}

// FixedUpdate may have crossed a threshold since manage ran. Hide and reveal
// on the same frame as the camera switch, before visibility propagation.
pub(super) fn reveal(
    game: Res<Journey>,
    menu: Res<Menu>,
    mut roots: Query<(&Owned, &mut Visibility)>,
) {
    for (owner, mut vis) in &mut roots {
        vis.set_if_neq(if demand(owner.0, &game, menu.at_title()) == Show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Keep the apartment and garden as one continuous vista. The island's upper
/// branches give us time to restore all three scenes before the return apple.
#[derive(Component)]
#[require(Visibility, Transform)]
pub(crate) struct LocalScene(pub &'static str);

fn away_from_home(game: &Journey) -> bool {
    game.passage.glade() || (game.passage.island() && game.climb.on_the_way())
}
pub(super) fn local_scenes(
    mut commands: Commands,
    mut game: ResMut<Journey>,
    menu: Res<Menu>,
    (server, stock): (Res<AssetServer>, Res<Stock>),
    mut actions: ResMut<crate::Actions>,
    anchors: Query<(Entity, &LocalScene, Option<&Children>)>,
    roots: Query<(&WorldAssetRoot, Option<&Children>)>,
) {
    let away = !menu.at_title() && away_from_home(&game);
    for (entity, scene, children) in &anchors {
        let root =
            children.and_then(|list| list.iter().find_map(|e| roots.get(e).ok().map(|r| (e, r))));
        match (away, root) {
            (true, Some((e, _))) => {
                commands.entity(e).despawn();
            }
            (false, None) => {
                commands.spawn((
                    ChildOf(entity),
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(scene.0))),
                ));
                game.access.garden_blocked = true;
            }
            (false, Some((_, (asset, descendants)))) => {
                game.access.failed |= failed(&server, &asset.0);
                game.access.garden_blocked |=
                    descendants.is_none() || !server.is_loaded_with_dependencies(&asset.0);
            }
            _ => game.access.garden_blocked = true,
        }
    }
    guard_entry(&mut game, &stock, menu.at_title());
    if game.access.hold {
        *actions = default();
    }
}

fn guard_entry(game: &mut Journey, stock: &Stock, title: bool) {
    if title {
        return;
    }
    if stock.0[ISLAND].state == Failed && game.passage.island() && !game.access.garden_blocked {
        game.return_to_garden();
        game.passage.returned = false;
    }
    game.access.hold = match game.location().place {
        Place::Room | Place::Home | Place::Garden => game.access.garden_blocked,
        Place::Island | Place::Tunnel => game.access.island_blocked,
        Place::Glade => game.access.glade_blocked || game.access.island_blocked,
    };
}

#[cfg(feature = "playtest")]
#[derive(Default)]
pub(crate) struct Probe {
    step: usize,
    ticks: usize,
    settled: usize,
    baseline: [Option<[usize; 6]>; 7],
}

#[cfg(feature = "playtest")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn probe(
    mut game: ResMut<Journey>,
    mut menu: ResMut<Menu>,
    stock: Res<Stock>,
    mut test: Local<Probe>,
    entities: Query<Entity>,
    roots: Query<(&Owned, &InheritedVisibility, Option<&Children>, &ChildOf)>,
    props: Query<(&Prop, &InheritedVisibility)>,
    gltfs: Res<Assets<Gltf>>,
    meshes: Res<Assets<Mesh>>,
    paints: Res<Assets<crate::world::Scenery>>,
    standard: Res<Assets<StandardMaterial>>,
    mut exit: MessageWriter<AppExit>,
) {
    use crate::{
        controls::Page,
        location::Route,
        portal::{ARRIVE, FLY},
    };
    test.ticks += 1;
    assert!(test.ticks < 1200, "residency stage timed out {}", test.step);
    assert!(!game.access.failed);
    if stock.0.iter().any(|lib| lib.state == Loading) {
        test.settled = 0;
        return;
    }
    test.settled += 1;
    if test.step == 0 {
        if test.settled < 60 {
            return;
        }
        menu.open(Page::Playing);
        *game = Journey::checkpoint(true);
        game.tick = 3000;
        game.lumies.saved = 7;
        game.passage.gate = true;
        game.passage.bloomed = true;
        game.passage.luna = true;
        game.passage.home = true;
        // Otherwise the bear wakes up as soon as she stands in the clearing, and his
        // scene holds her there while the test sends her back through the blossom.
        game.passage.bear = true;
        game.return_to_garden();
    } else {
        let phase = (test.step - 1) % 7;
        let cycle = (test.step - 1) / 7 + 1;
        if test.settled < 16 || (matches!(phase, 0 | 5) && game.access.garden_blocked) {
            return;
        }
        let mut visible = [0; FILES.len()];
        let mut floors = [false; FILES.len()];
        for (owner, vis, children, parent) in &roots {
            let name = props.get(parent.parent()).unwrap().0.0;
            assert!(children.is_some(), "empty prop {name}");
            if matches!(name, "Inselboden" | "Lichtungsboden" | "Spielwiese") {
                floors[owner.0] = vis.get();
            }
            assert_ne!(stock.0[owner.0].state, Unloaded);
            if vis.get() {
                assert_eq!(demand(owner.0, &game, false), Show);
                visible[owner.0] += 1;
            }
        }
        assert_eq!(floors[PARK], matches!(phase, 0 | 6));
        assert_eq!(floors[ISLAND], matches!(phase, 2 | 4 | 5));
        assert_eq!(floors[WOOD], phase == 3);
        assert!(
            props
                .iter()
                .any(|(p, v)| p.0 == "Picknick" && v.get() == matches!(phase, 0 | 6))
        );
        let counts = [
            entities.iter().count(),
            roots.iter().count(),
            gltfs.len(),
            meshes.len(),
            standard.len(),
            paints.len(),
        ];
        println!(
            "RESIDENCY {cycle} {phase} {:?} counts={counts:?} visible={visible:?} states={:?}",
            game.location(),
            [ISLAND, PARK, WOOD].map(|i| stock.0[i].state)
        );
        if cycle == 2 {
            test.baseline[phase] = Some(counts);
        }
        if cycle > 2 {
            let base = test.baseline[phase].unwrap();
            assert!(counts[0] <= base[0] + 32);
            assert_eq!(counts[1..], base[1..]);
        }
        match phase {
            0 => {
                assert!(visible[PARK] > 0 && !game.access.island_blocked);
                game.passage.route = Route::Portal(game.tick - FLY);
                game.travel_step(FLY, Vec2::ZERO);
            }
            1 => {
                assert!(game.in_tunnel());
                game.travel_step(ARRIVE, Vec2::ZERO);
            }
            2 => {
                assert!(visible[ISLAND] > 0);
                game.stage_glade(crate::glade::CENTER);
            }
            3 => {
                assert!(visible[WOOD] > 0);
                game.stage_way(false, 79);
            }
            4 => {
                assert!(game.passage.island());
                game.clearing = default();
                game.travel_step(ARRIVE, Vec2::ZERO);
                game.player.feet = BACK;
                game.player.previous = BACK;
            }
            5 => {
                assert!(!game.access.garden_blocked);
                game.return_to_garden();
                game.player.feet = crate::garden::at(-7., 0.01, -1.);
                game.player.previous = game.player.feet;
            }
            _ => {
                assert_eq!(stock.0[ISLAND].state, Unloaded);
                if cycle == 10 {
                    exit.write(AppExit::Success);
                    return;
                }
                game.return_to_garden();
            }
        }
    }
    test.step += 1;
    test.settled = 0;
    test.ticks = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jumps_keep_the_same_scenes_as_the_last_landing() {
        let mut game = Journey::checkpoint(true);
        game.passage.route = crate::location::Route::Island;
        for i in [0, 1, crate::climb::TOP] {
            game.arrive(i);
            let wood = demand(WOOD, &game, false);
            assert!(away_from_home(&game));
            game.climb.on = None;
            assert!(away_from_home(&game));
            assert_eq!(demand(WOOD, &game, false), wood);
        }
        game.return_to_garden();
        assert!(!away_from_home(&game));
    }

    #[test]
    fn restart_waits_and_failed_resume_preserves_the_checkpoint() {
        let mut game = Journey::default();
        let mut stock = Stock::default();
        stock.0[ISLAND].state = Failed;
        game.access = stock.access();
        guard_entry(&mut game, &stock, false);
        assert!(game.access.hold);
        game.passage.route = crate::location::Route::Island;
        game.player.feet = crate::portal::LAND;
        assert_eq!(stock.plan(&game, false)[PARK], Warm);
        guard_entry(&mut game, &stock, false);
        assert!(game.access.hold && game.passage.island());
        stock.0[PARK].state = Ready;
        game.access = stock.access();
        guard_entry(&mut game, &stock, false);
        assert!(!game.access.hold && !game.passage.returned && !game.passage.island());
        assert_eq!(game.location().place, Place::Garden);
    }

    #[test]
    fn blocked_return_cannot_start_a_hug() {
        let mut game = Journey::checkpoint(true);
        game.travel_step(crate::portal::ARRIVE, Vec2::ZERO);
        game.player.feet = BACK;
        game.heart.companion = BACK + Vec3::X * 0.55;
        game.access.garden_blocked = true;
        assert!(game.interaction().is_none());
        game.access.garden_blocked = false;
        assert_eq!(
            game.interaction(),
            Some(crate::movement::Interaction::BackGarden)
        );
    }
    #[test]
    fn failed_island_stays_at_the_arch_and_retry_can_enter() {
        let mut stock = Stock::default();
        let mut game = Journey::checkpoint(true);
        game.lumies.saved = 7;
        game.player.feet = ARCH + Vec3::Z * 0.23;
        stock.0[ISLAND].state = Failed;
        game.access = stock.access();
        game.try_portal(Vec2::NEG_Y);
        assert!(game.access.failed && game.travel_time().is_none());
        stock.0[ISLAND].state = Ready;
        game.access = stock.access();
        game.try_portal(Vec2::NEG_Y);
        assert_eq!(game.travel_time(), Some(0));
    }
}
