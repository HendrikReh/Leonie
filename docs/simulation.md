# Simulation and adapters

The game uses one package. The Movement plugin owns the fixed gameplay schedule. Gameplay rules accept a tick of actions, jump aids, a time step and a collision sweep. They can run without a renderer or a device. The Avian adapter owns the capsule and collision query. Scene decisions and interactions remain synchronous so they can consume a tick before walking. Jump priority stays ground or grace, air, then buffer. Grace ends after 15 ticks and the landing buffer after 18, both inclusive.

## State owners

| Owner | Lifetime and boundary |
| --- | --- |
| Player in Journey | Position and preceding pose, facing, gait, contacts, jump deadlines, bounce and ride. Velocity and ride internals are private to movement. Leap and stop reset related state together. |
| Journey | Session coordinator. Keeps the story tick, abilities, carried objects, goals, companion and world state. Crossing feature boundaries still belongs here. Restart replaces this aggregate. |
| Actions and Orders | Device adapter collects edges and held values. Each fixed step consumes pending edges once. Held values continue across catch-up ticks. |
| Profiles | Supplies aids and receives completed progress. R4 retains the writers and versions custom bindings separately. See [profiles](profiles.md). |

The [actor and input guide](controls.md) describes the two actor identities, solo ownership and the controller handoff fixture.

## Order and migration

FixedUpdate orders input, synchronous movement and interactions, companion updates and building, progression, then save capture. The title performance shares the action phase with a mutually exclusive page guard. FixedPostUpdate runs observers, then brick collider synchronization before Avian. A fixed tick finishes before the next tick can consume more input.

The player is a nested owner so replacing a journey also resets locomotion. Existing features that position a player for a ride, teleport, story scene or fixture still write the pose directly. Rendering reads the pose through the same owner. Revisit these adapters with their feature migrations. Collider registration remains in the room and building plugins. The scenario runner uses a small static collision fixture.

## Reference

The text fixtures in `tests/fixtures/r3` came from the movement and companion systems at `43eb385`, using synthetic seed 731. Each line records one tick. Columns are tick, player XYZ and companion XYZ in millimetres, vertical speed in mm/s, grounded, awakening and listening ages (`-` when absent), live dust mask, saved location flag, saved dust mask, bloom, Luna, home, gate, bear and checkpoint. The final flags and checkpoint refer to the in-memory save projection. Each flag is zero or one. Recheck changes against the accepted build before replacing any fixture.

R7 preserves the original reference files. On the final 39 ticks of the clearing trace, R2 had already saved the bear reveal. During the first encounter the comparison now checks the live reveal against the reference and separately requires the saved bit to stay clear. [Story scenarios](../src/scenario/story.rs) check completion and restart beyond that short trace. All other fields retain their original meaning.

## Time

The Clocks plugin sets the fixed rate to 100 Hz. Before the fixed loop it applies the menu's pause decision to virtual time, discarding the delta of the opening frame. After the loop it samples one Frame. Camera smoothing uses its delta. World rendering and effects use its fractional tick. Pause and pause settings keep the previous fraction with zero delta, including the first frame back. Menus, loading, mixing and diagnostics can still use real time. Title and title settings run a separate journey and interpolate the title performance. Hidden story actors use zero fractional advance there.

The seeded test runs at simulated display rates of 30, 60 and 120 Hz and repeats 60 Hz. It injects a pause, settings visit and resume halfway through the first second, compares game and companion state and verifies real time advances. This checks ordering and interpolation independently of machine speed.

## Completed actions

The flight is the first vertical slice. The synchronous progression rule checks the flight position at each tick, reserves an unowned dust bit and emits DustCollected with its tick, index and running total. Stars pass 102 ticks apart and adjacent pickup spheres are disjoint. The save adapter consumes the message in the same fixed tick. Inside the tunnel only dust can change garden progress. Outside it the usual comparison protects all transitions. Audio and effects read independently during FixedPostUpdate. A render frame can include several ticks. The audio queue retains cues and the effect keeps a burst for up to 90 ticks. Loading an existing mask never synthesizes a pickup.

Menu feedback reads page, cursor, selected profile and option values. Wording and translation changes are silent. Other sound comparisons still use the previous-tick snapshot until their individual features migrate.

## Running scenarios

`just test-scenarios` runs the headless driver and the duplicate reward and edge checks. It uses MinimalPlugins, transforms, the asset infrastructure required by Avian, and static loft and floor colliders. There is no render pipeline, window, audio backend, device polling or profile directory. The audio observer builds cues in memory. A test reader drains them once per frame, after every pending tick. The standard `just verify-local` suite also runs these tests.

The driver in [scenario.rs](../src/scenario.rs) installs the production clock and movement plugins. It sends scripted actions in FixedFirst and reads state, the progress projection and event consumers in FixedLast. Seed 731 controls the opening stick sequence. The garden, flight and clearing have fixed fixtures and tick scripts. Flight steering follows a synthetic path independently of the live pose. A trace failure includes route, rate, seed, tick and the observed sample. An additional test injects a jump into the live latch before a frame with no ticks and then advances four ticks at once. A duplicate reward reports the route, tick and star index. Determinism is scoped to the same build and platform.

The [rendered driver](../src/playtest.rs) remains behind the `playtest` feature. Its [input helpers](../src/playtest/input.rs), [fixtures](../src/playtest/fixtures.rs), [assertions](../src/playtest/assertions.rs) and [capture helpers](../src/playtest/capture.rs) support separate routes under `src/playtest/`. For a controller flight use `LEONIE_OFFSCREEN=1 LEONIE_SIZE=640x400 LEONIE_PAD_TEST=1 LEONIE_PORTAL_TEST=1 just playtest-local`. Other switches remain in the [developer guide](../README.md#entwicklung-auf-dem-mac). Each run gets a new synthetic profile. Keep the graphical checks separate from the headless suite.
