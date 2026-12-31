# Locations and Blender exports

[Travel](../src/location.rs) describes the current place and any crossing in progress. [Residency](../src/props/residency.rs) decides what the renderer needs. A loaded island on the title screen says nothing about a player's saved progress.

## One travel state

| Route | Current place | Transition |
| --- | --- | --- |
| Local | Room, Home or Garden, using the existing floor and door thresholds | Still |
| Portal | Garden before FLY, Tunnel until DESCEND, then Island | Approach, Flight, Descent |
| Island or Glade | Source through the first part of the blossom crossing, destination from the camera cut | Blossom while passing, otherwise Still |

A fixed tick updates the route. The camera, sky, ambience, visual effects and interaction logic read the same place. Physical queries still decide what the player can reach. The checkpoint format stays unchanged. The clearing resumes at the island landing. A return via the apple moves Continue back to the garden. Story rewards remain cumulative.

## What stays loaded

The local bedroom, apartment and garden form one continuous view. Keep all three scene roots through both entrances, flight and the island landing. Release them during the climb and clearing, using the last landing to cover jumps. Restore them on the ground or at the title. Gameplay anchors, physics, the player, Ina and the shared prop libraries survive.

The playground, island and clearing each own a model library. The playground is active locally and preloads for the return apple. The island preloads near the garden arch after Fips is available. Both ends of the blossom gate use island meshes, so the island library remains active in the clearing. The clearing preloads at the nest.

1. PreUpdate runs after input, which can replace the whole journey on restart. A requested library moves from Unloaded to Loading. Ready requires loaded dependencies and drawable essential meshes with materials. A warm library keeps its render children hidden.
2. Active allows the library to show. After the fixed steps, Update applies the current camera-side visibility before propagation. Suspended keeps hidden children ready for a nearby return. The garden's freestanding objects share a visibility parent. Animation systems skip distant work after hiding their roots.
3. When demand ends, despawn only owned render descendants. Release the handle, node index and paint cache together. A local world reload binds the newly added GLB extras again. Extended materials lose their cached references when their source disappears.
4. An unavailable exit leaves the player at the source. A restart waits for its local scene children. During a hold, simulation and checkpoint capture pause and gameplay edges are cleared. Menu controls remain available. A failed island Continue falls back only once the garden is ready and does not record an apple return. A failed library can retry after leaving its demand region and coming back. Missing installed content still needs repair.

## Authoring workflow

Edit the [layout files](../art/spatial/layout) or the [playground dimensions](../art/spatial/playground.py). The shared [definitions](../art/spatial/locations.py) derive proxies, camera offsets, navigation and interaction anchors. Positions are metres, Y up. Garden and playground positions are relative to the garden origin, clearing positions to the clearing centre. The island branch data and gate offset are relative to its tree. Node transforms and bounds retain their GLB local coordinates. Box dimensions are full extents, ellipsoids use radii, angles use radians except the climb table's degrees.

Rebuild the affected Blender model if its geometry changes. The authoring scripts write a normalized schema 1 JSON sidecar. Run `just export-spatial` to refresh all [sidecars](../art/spatial/generated) and [Rust constants](../src/generated) from the authored data and installed GLBs. Review both changes together. The game compiles the constants directly. Rust still owns motion, physics queries, timing, camera interpolation and checkpoint policy.

`just check-spatial` regenerates in memory, checks embedded node and gameplay IDs, bindings, transforms, bounds, materials, texture dimensions, triangle counts and required anchors, then compares both outputs. A stale output fails the check. The [R4 fixture](../tests/fixtures/r5/geometry.json) keeps an independent baseline for colliders, camera offsets and paths. Review intended gameplay changes before replacing a fixture. The parents' room, the bathroom and the guest toilet changed only the walls and pieces of the flat in it.

`just test-playground-export` runs Blender twice in disposable directories. It checks each export against the installed GLB, allowing 0.1 mm of procedural mesh bound variation, and compares the two normalized sidecars exactly. No installed model is replaced.

## Reproducing the travel checks

Run `just verify-local` for the deterministic checks. Run `just test-residency` for ten offscreen cycles with a disposable profile. The driver stages positions and advances the game between samples. Separate simulation tests walk the blossom crossings. The six counts in each RESIDENCY line are entities, managed roots, GLTF libraries, meshes, standard materials and extended scenery materials. The three states are island, playground and clearing. Counts describe Bevy's asset stores. Use a quiet machine for frame timing and process memory.

For controller coverage run the following commands separately.

```sh
LEONIE_HOME_TEST=1 LEONIE_PAD_TEST=1 LEONIE_OFFSCREEN=1 LEONIE_SCREENSHOTS=1 just playtest-local
LEONIE_PORTAL_TEST=1 LEONIE_PAD_TEST=1 LEONIE_OFFSCREEN=1 LEONIE_SCREENSHOTS=1 just playtest-local
```
