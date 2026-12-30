# R0 baseline results

**R0 accepted with the documented exceptions in Leonie-k87.2.5.** The reference is `37d765e74d051beb55f33c22cf138358b5874f9b`. The decision covers the playable reference, synthetic saves and visual evidence. **Performance remains unverified.** Other agent builds heavily loaded the Mac. All timing and memory readings are excluded from acceptance and regression comparisons.

[Reproduction guide](r0.md) · [Capture and timing runner](../tools/r0.py) · [Fixture directory](../tests/fixtures/v1)

## What changed

The R0 worktree separates five Cargo output directories, pins Rust, adds synthetic V1 regression tests and measures the existing Bevy playtest driver. Room inspection now runs without the title flight replacing its staged scene. Windowed timing is opt-in under the playtest feature. Normal gameplay, save schema, authored assets, audio and input mappings are unchanged. The Finder launcher on this branch changes only the build path. The default checkout retains its newer owl work and normal launcher.

The Git base identifies the original game. The test tools and fixes are local changes on `codex/r0-baseline`. The two executable hashes below identify the archived game and the current interactive candidate separately. To roll back a comparison, use the archived executable and its matching assets with fresh data as described in the guide. Never restore an older save over a family profile.

| Artifact | SHA-256 |
| --- | --- |
| Archived interactive arm64 release | `612ff0c373110286353f2303164ae7d41c2ce558e64d7508a09832def59fb05e` |
| Archive manifest, 361 files | `af639d2005297ab90afa8821b9e0d39f4cb55b7d2e8ac6fcded3876a42e158aa` |
| Original playtest used for the 20 routes | `da0a2fad15d8b9e60083243c52113a6015af66f73317980cafa492f73ca8c516` |
| Current interactive and packaging builds | `13b651e9dd33d42035cb0597faf060bfda3b434e1361a4e9430be0bc86377560` |
| Default-seed comparison driver | `a3bbdc5e0a1e15fd8ba6e1a1d2f2d25d5d93f8cfa1a1968df2c070c5ca160878` |
| Final timing driver with in-flight check | `2c469e4fb8bbb12db556a6ae9d63973c4b4bf6b6fd0e995ce8b047b62fc1a0a8` |

## Verification

- `just verify-local` passed formatting, release checking, 216 Rust tests, strict Clippy for all targets and features, both character GLB validators and five Python report tests. Cargo metadata resolved ten distinct paths across two worktrees. The packaging build used an independent copy-on-write release cache and produced the same hash as the current interactive binary. No distribution bundle was built.
- The archive passed two launches, a bedroom jump, pause-menu writes and two clean exits. Late jump changed from on to off and back to on. Early jump stayed on. The first attempts started input too early or failed to exit cleanly. The successful run is in `smoke7.log`.
- After the default-seed playtest, two direct launches of the interactive candidate passed without a rebuild. A fixed delay missed the settings write. Waiting for 450 graphics queue submissions before input let both runs complete. The scratch backup and current file confirm the changed jump preference. The interactive SHA-256 stayed unchanged.
- Both synthetic profiles survived the real reader and writer across all four jump switch combinations, including independent tips, speech and text settings, story checkpoints and creations. These are storage checks. There was no exhaustive device-by-assist gameplay matrix. The five recovery inputs are preserved for Leonie-k87.3.2 through .3.4. No protection for competing writers or unsupported versions is claimed.
- Every automated game launch used disposable data. No family save, personal recording or microphone input was used. The tracker and raw evidence stayed local. No production architecture, storage, concurrency or packaging policy changed. No independent review or family sign-off was performed.

## Offscreen behavior

The original 20-route suite had **18 successful exits and two assertion failures**. Visual review rejected one technically successful route. The current runner also exposes the separately tested `scene-pad` route. Both the original failures and the replacement evidence are retained.

| Coverage | Observed result |
| --- | --- |
| Opening, mouse, camera, slide | Full keyboard and injected pad opening passed. Simulated mouse clicks and dragging passed. Orbit, centering, inversion, sensitivity and two slide rides passed. |
| Title, gallery, room | Title and gallery completed. The first wooden-cat view clipped the head. All 18 original room images were rejected because the title flight changed the staged scene. Corrected framing and the isolated room driver passed visual inspection. Intermittent blank Metal readbacks remain tracked in Leonie-1od.46. |
| Toys, building, apartment, playground | Stacking, gate construction, cleanup, pushing, apartment traversal and six treasure kinds passed. |
| Magic, glide, Lumies, portal, climbing | All seven garden discoveries, three rescues, hover and landing, portal return, climb, gate and clearing checks passed. |
| Scene replay | Keyboard awakening passed. The following injected pad missed the wooden cat at step 22. Both devices passed this step on the full opening. A separate pad run from the solved stone passed awakening, pause at tick 3921, grip checks, reload and second hug. See Leonie-1vd. |
| Games, seed 3 | Apartment and garden passed. In the bedroom the second hide-and-seek role stayed in Count for 7,000 frames. The default-seed comparison passed both roles and hugs in 13.1 and 23.4 simulated seconds on the instrumented build. The evidence does not isolate a cause. See Leonie-6du and Leonie-fbk. |
| Variable-time follow-up hug | The initial windowed run persisted awakening but found Follow instead of Hug after the subsequent 35-frame wait. See Leonie-x3x. The ordinary driver still asserts the second hug. The final timing case ends at verified awakening reload. |

Across the original suite and initial supplementary captures, 272 images were checked for required names, hashes and nonuniform pixels. Nine had low contrast, including one in the rejected room set. The 12 comparison images in `visual-review.json` exclude fades, the failed replay, the original room set and the cropped cat. The normalized mean absolute error across 15 repeated unchanged gallery setups ranged from 0.0000063 to 0.016604. Animated bear and portal views varied most. These observations are not a pass threshold.

The final driver also passed a fresh `just capture room gallery` check. All 34 images passed the contrast checks and visual inspection. Offscreen tests use a fixed clock for repeatable input. Their simulated intervals say nothing about device performance.

## Measurement readiness

**No performance baseline was accepted.** On 30 December 2026 other agents were compiling on the same M4 Pro throughout the session. The last measurement began with two active Rust compilers and a one-minute system load average of 31.38 on 14 logical CPUs. Changing contention prevents attributing the observed delays or memory behavior to Leonie. No gameplay or quality settings were changed in response.

The collection method was exercised on all 12 scenarios in three repetitions. The raw-log check verified window size, sample counts, median, P95, P99, intervals over 16.67 ms and process peak resident memory. All three awakening runs restored the saved checkpoint. A preliminary gallery outlasted the portal flight. The revised timing driver recorded only in-tunnel samples and captured at travel ticks 567, 565 and 566, inside the 385–1349 window. All 30 windowed gallery screenshots were reviewed.

The diagnostic report in `reports/intervals.md` is retained to audit the method only. Leonie-24l.10 owns a quiet-host repeat after other agent tasks finish. Confirm idle conditions before and during the run, use matching build and display settings, run the three repetitions and check variation before comparing against a target. Leonie-k87.10.5 owns a separate check on the 8 GB base M1. Neither task is closed by R0.

## Asset inventory and remaining checks

The 358 tracked runtime assets total 308,510,647 bytes. The 15 GLBs contain 7,311,669 source triangles across 383 meshes, 306 material entries, 32 image entries and four skins. The apartment, garden and bedroom contribute 1,428,874, 1,392,337 and 1,038,377 source triangles respectively. These counts do not account for instancing, visibility, level of detail or shadow passes.

| Format | Files | Bytes |
| --- | ---: | ---: |
| GLB | 15 | 284,852,124 |
| PNG | 23 | 9,066,342 |
| OGG | 316 | 14,549,200 |
| WESL | 4 | 42,981 |

| Gap | Follow-up |
| --- | --- |
| Cold launch to interactive title, location changes, repeatability on a quiet host, threshold comparisons | Leonie-k87.10.1 and Leonie-24l.10 |
| CPU and GPU workload, visible and shadow geometry, draws, resident textures, materials, skinned meshes, transparency, lights, particles and audio | Leonie-k87.10.2 |
| Base M1 with 8 GB at 1280 × 800, including the 60 FPS and memory targets | Leonie-k87.10.5 |
| Complete deterministic tick and input traces | Leonie-k87.5.4 |
| Physical DualSense and Bluetooth fallback, family navigation, enjoyment and listening checks | Leonie-1od.2, Leonie-1od.23, Leonie-fbk and Leonie-e54.15.5 |

## Local evidence map

The archive and evidence directories are siblings under `Leonie-Archiv` outside Git. Their absolute paths are recorded in the Beads review. The evidence manifest covers the copied reports, synthetic fixtures and source snapshot. Start with `reference-overview.jpg` and `visual-review.json` in the reports directory.

| Evidence | Location in reports |
| --- | --- |
| Verification, tools, fixture digests, worktree paths | `final-gates.log`, `environment.txt`, `fixtures.sha256`, `isolation.log` |
| Original suite, options, images, assertions and failures | `capture-54xgh9vd/` |
| Replacement gallery and visual comparison | `capture-_bo6oaxr/`, `gallery-mae.json` |
| Room repair, checkpoint pad replay | `room-check-dpemj9mq/`, `capture-ao0fxh1p/` |
| Final room and gallery check | `capture-17nvba2b/` and `candidate-check.jpg` |
| Default-seed comparison and direct launches | `seed0-resumed.log`, `ready-direct.log` |
| Preliminary windowed attempts, excluded | `measure-c41h9tpq/` and `measure-smlz4kum/` (first portal view reached the island) |
| Excluded diagnostics and host load | `measure-q3lsx6gh/`, `guard-host.log` |
| Source geometry and file sizes | `assets.json` |
