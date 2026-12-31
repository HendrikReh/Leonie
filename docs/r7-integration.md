# R7 together with the new rooms

**Accepted by the family on 2026-12-31.** Beads **Leonie-q8q** owns this integration. It joins the accepted [R7 candidate](r7.md) with the four commits that reached `master` after the common base.

| Side | Revision |
| --- | --- |
| Common base | `a237b03` |
| Rooms, bathroom, washing and riddles | `f1484f7`, `afe1ca3`, `2cba35e`, `a8e5d21` on `master` |
| R3–R7 | Uncommitted tree of the checkout `r7-story`, verified against its `source.sha256` with 174 entries before the merge |
| Result | Checkout `zusammen` on the branch `zusammen`, started at `a8e5d21` |

The checkouts `r7-story` and `r6-content` stay untouched as fallbacks, and so does `master`.

## How the sides fit together

- **Player state.** Tub, basins, toilets and shower use `Journey::player` and return early from the fixed step like every other ride.
- **Choices.** `Journey::available` offers *Tub*, *Sit*, *Flush*, *Hands* and *Shower*. While Leonie is in the tub, on a toilet or at a basin she can neither stomp nor put a friend down. Keyboard, mouse and controller share one test for it. Circle pauses there, even in the middle of her hop, where `master` ignored it.
- **Floor plan.** The three rooms live in [home.json](../art/spatial/layout/home.json) with 24 walls, 34 pieces and seven doors. Blender and Rust read the same numbers. A test keeps the tub, both toilets and the step at the places where the code uses them.
- **Geometry baseline.** `tests/fixtures/r5/geometry.json` changed only in the walls and pieces of the flat. All other 658 coordinates are the ones reviewed in R5.
- **Render time.** Foam, water and the closer camera take the shared [frame clock](../src/clock.rs).
- **Test driver.** The route through the flat, the rounds with riddles and the gallery views moved into the modules under [src/playtest](../src/playtest). The building corner starts at step 500.
- **Saves.** The format did not change. A file written by `a8e5d21` with toys and bricks in the new rooms is part of the tests. A profile with its own key bindings is saved as version 3, which builds before R4 cannot read.

## Verification on 2026-12-31

All runs used the priority Mac mini M4 Pro, disposable profiles and the offscreen renderer. Raw logs, pictures and checksums stay in the ignored folder `target/reports/zusammen`.

- `just verify-local` passes with 325 Rust tests. No test of either side was lost. Two R7 tests were replaced by the wider versions from `master`. `just test-profiles` and `just test-paths` pass.
- 29 routes ran. The flat, hide and seek in the whole house and hide and seek in the garden each ran with controller, mouse and keyboard. The others cover the room rounds, the awakening, the opening, the Heart Tree, building, the playground, the owl, stomping, the portal, the Lumies, the garden magic, gliding, toys, the slide, the camera, remapping and loading.
- In the flat, 22 of 28 pictures match `master` with at most a tiny difference. The rest differ in the flight of the butterfly and in the stomp hint, which R7 adds. The riddle pictures compared at 1280 × 800 match too.
- An independent reading found no lost behaviour. Its one functional finding, Circle in the middle of a hop, is fixed and tested.

The loading route failed at first. The accepted R7 build fails at the same place, and the reports of R6 and R7 do not mention this route. The staged test let the bear wake up in the clearing, and his scene then held Leonie there. The driver now starts with the bear already known, and all ten cycles pass with stable counts. The other 28 routes ran before this change, which touches only the test driver in `src/props/residency.rs`.

The family then played the build with a real controller and their own save for about half an hour and accepted it. The save was backed up before and stayed readable as version 2.

**Not covered.** The routes use simulated devices, and no separate listening review of the mix took place. Titles and counters still overlap in very small windows, see Leonie-mzv. Performance and the base M1 stay open as described in [R7](r7.md).
