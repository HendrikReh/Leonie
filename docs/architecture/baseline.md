# R0 reference and measurement protocol

**Reference** `37d765e74d051beb55f33c22cf138358b5874f9b` · **Epic** Leonie-k87.2 · **Review** Leonie-k87.2.5

This is the collection protocol. The reference build, image set and measured reports are R0 deliverables. The initial review passed 215 Rust release tests, formatting, strict Clippy and both character GLB validators. Those checks establish no M1 performance result.

[Programme](programme.md) · [Approved targets](decisions.md) · [Existing route descriptions](../entwicklung.md#figuren-und-spieltests)

## Reproduction

Use an isolated checkout of the exact reference with Rust 1.100.1, the committed lockfile, Bevy 0.20.1 and Avian 0.8.0. Record OS, chip, memory, power mode, display, refresh rate, graphics settings, tool versions and working tree differences. Run in the checkout root. All test data must be synthetic. Never use either family slot or a personal WAV as a fixture.

```sh
git rev-parse HEAD
git status --short
rustc --version
export CARGO_TARGET_DIR="$PWD/target/reference"
cargo fmt --check
cargo test --release --locked
cargo clippy --release --locked --all-targets --all-features -- -D warnings
python3 art/leonie/validate.py
python3 art/ina/validate.py
cargo build --release --locked
shasum -a 256 "$CARGO_TARGET_DIR/release/leonie"
```

Archive the interactive executable with the matching prepared runtime assets, hashes and build metadata outside Git. Verify opening interaction, exit and resume with disposable data. Keep build and benchmark outputs separate. The checkout launcher sets its own target directory, so run the reference binary directly for this check.

```sh
scratch="$(mktemp -d "$PWD/target/r0.XXXXXXXX")" || exit 1
LEONIE_DATA_DIR="$scratch" "$CARGO_TARGET_DIR/release/leonie"
LEONIE_DATA_DIR="$scratch" "$CARGO_TARGET_DIR/release/leonie"
```

In an active macOS session, use fresh directories per route and variant. The following example renders the climbing route with injected input and simulated time.

```sh
scratch="$(mktemp -d "$PWD/target/r0.XXXXXXXX")" || exit 1
LEONIE_DATA_DIR="$scratch" LEONIE_OFFSCREEN=1 LEONIE_KLETTER_TEST=1 \
  CARGO_TARGET_DIR="$PWD/target/reference-playtest" \
  cargo run --release --locked --features playtest
```

Collect the standard opening, mouse, pad, den, building, apartment, playground, games, scene, magic, glide, Lumies, portal and climbing routes. Include both sides of Ina’s awakening, all four jump switch combinations, hints off and independent voice and text settings. Preserve camera paths, seeds, tick inputs and expected state where available. Record missing instrumentation explicitly. Identify real DualSense and Bluetooth tests independently.

Capture approved character appearances, wooden cat, den with bow, toys and bricks, hug, garden transformation, Luna, Heart Tree and bear. Reject blank frames. Compare stable views with tolerance and human review. Keep raw media and diagnostics local. Preserve V1 fixtures for both profiles, absent optional fields, completed checkpoints, creations and independent preferences. Keep separate recovery cases for interruption, unreadable data, future schema and competing writers.

## Measurement

Use repeatable paths for title, bedroom, tent, apartment, garden, playground, building, awakening, portal, Heart Tree, clearing and a defined stress scene. Record scene configuration and workload. Use identical revision settings, seed, camera path, display mode and preset across comparisons except for the change under evaluation.

As a starting procedure, collect three runs per condition after a recorded warm-up. Measure cold launch and transitions separately. For short sequences capture the entire sequence. Report sample counts, median, P95, P99, frames over 16.67 ms, peak memory, asset costs and between-run variation. Separate interactive frame intervals, CPU work, available GPU timings and offscreen wall-clock throughput. Never infer pacing from the manually advanced 60 Hz simulation. Mark unavailable counters explicitly.

| Base M1, 8 GB, internal 1280 × 800 | Initial target |
| --- | --- |
| Interactive cadence | Stable 60 FPS |
| Typical, P95 and P99 frame workload | ≤13, ≤16.67 and ≤25 ms |
| Peak memory | ≤2 GB |
| Startup to interactive title | ≤5 s |
| Location change | ≤3 s |

Record the memory metric and source consistently, plus visible and shadow triangles, draw calls, textures, materials, skinned meshes, transparent surfaces, lights, particles and resident audio. Set per-location budgets after measurement. Check absolute targets even if relative deltas look good. Apply ARCH-056 thresholds only after establishing repeatability. Track actual M1 evidence in Leonie-k87.10.5.

## Acceptance evidence

Attach the revision, build and asset hashes, local artifact locations, scenario results, known defects, fixture manifest, gaps and follow-up IDs to the relevant Beads tasks. R0 establishes the comparison point. Unresolved defects remain visible for R1 and physical checks remain open until observed.
