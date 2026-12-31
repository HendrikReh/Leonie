# All paths belong to the checkout containing this file, including in linked worktrees.
set shell := ["/bin/zsh", "-eu", "-c"]
export BEVY_ASSET_ROOT := justfile_directory()
root := justfile_directory() / "target"

default:
    @just --list

# Print actual output roots without building anything.
paths:
    @printf '%s\n' "{{root}}/"{interactive,checks,playtest,benchmark,package}

# Compile the regular interactive release.
build:
    cargo build --release --locked --target-dir "{{root}}/interactive"

# Launch the regular executable with an isolated development profile.
run: build
    scratch="$(mktemp -d '{{root}}/interactive/run.XXXXXXXX')" && LEONIE_DATA_DIR="$scratch" "{{root}}/interactive/release/leonie"

# Check the standard build and formatting.
check-local:
    cargo fmt --check
    cargo check --release --locked --target-dir "{{root}}/checks"

# Run release tests in this checkout only.
test-local:
    cargo test --release --locked --target-dir "{{root}}/checks"

# Treat warnings as errors, including the playtest feature.
clippy-local:
    cargo clippy --release --locked --target-dir "{{root}}/checks" --all-targets --all-features -- -D warnings

alias check := check-local
alias test := test-local
alias clippy := clippy-local
alias build-local := build
alias run-local := run

# Validate the character contracts in the prepared GLBs.
validate-assets:
    python3 art/leonie/validate.py
    python3 art/ina/validate.py

# Run the standard checks without opening a game window.
verify: check-local test-local clippy-local validate-assets test-reports check-spatial

alias verify-local := verify

# Build the graphical driver without replacing the interactive binary.
build-playtest:
    cargo build --release --locked --features playtest --target-dir "{{root}}/playtest"

# Run a graphical route. Existing LEONIE_* route switches are supported.
playtest: build-playtest
    #!/bin/zsh
    set -eu
    LEONIE_DATA_DIR="$(mktemp -d '{{root}}/playtest/run.XXXXXXXX')"
    export LEONIE_DATA_DIR
    echo "Scratch profile and captures in $LEONIE_DATA_DIR"
    "{{root}}/playtest/release/leonie"

alias playtest-local := playtest

# Build the instrumented windowed driver in an independent output directory.
build-benchmark:
    cargo build --release --locked --features playtest --target-dir "{{root}}/benchmark"

# Capture the R0 windowed frame samples and process memory.
benchmark: build-benchmark
    python3 tools/r0.py measure

# Check statistics and capture rejection without starting the game.
test-reports:
    python3 -m unittest discover -s tools -p 'test_r0.py'

# Run the full offscreen suite or pass route names, e.g. just capture gallery room.
[positional-arguments]
capture *routes: build-playtest
    python3 tools/r0.py capture "$@"

# Print tracked source asset counts, bytes and GLB mesh statistics.
inventory:
    python3 tools/r0.py inventory

# Build the standalone app for this Mac and check its contents.
package:
    python3 tools/package.py

# Sign and notarize the app and write the ZIP for download. Uploads nothing to GitHub.
release:
    python3 tools/package.py --release

# Take the pictures and the film for the project page again.
pages: build-playtest
    python3 tools/pages.py

# Compile the regular executable for packaging. No bundle or signing step.
build-package:
    cargo build --release --locked --target-dir "{{root}}/package"

# Exercise startup rejection with a synthetic HOME and a disposable V1 file.
test-paths: build-playtest
    python3 tests/playtest_paths.py

# Bake and flatten a sand cake across two visits, three devices and both tip settings.
test-stomp:
    LEONIE_STOMP_TEST=1 LEONIE_OFFSCREEN=1 LEONIE_SCREENSHOTS=1 just playtest-local

# Start just before Ina wakes, with a new copy of the synthetic Test slot.
preview-r2: build
    #!/bin/zsh
    set -eu
    scratch="$(mktemp -d '{{root}}/interactive/preview.XXXXXXXX')"
    cp -f tests/fixtures/v1/recovery/writer-b.json "$scratch/settings.json"
    LEONIE_DATA_DIR="$scratch" "{{root}}/interactive/release/leonie"

# Exercise approved takes, draft cleanup and removal with synthetic audio only.
test-studio:
    /bin/zsh Stimmenstudio.command --build
    "target/Leonies Stimmenstudio.app/Contents/MacOS/Studio" --self-test

# Migrate a synthetic V1, check cancel and restore and inspect the adult export.
test-profiles: build build-playtest
    python3 tests/profile_admin.py

alias preview-r1 := preview-r2
alias preview-r6 := preview-r2
alias preview-r7 := preview-r2

# Check both content packages and their asset and behavior contracts.
check-content:
    cargo test --release --locked --target-dir "{{root}}/checks" -- content::

# F8 inspects the current game. F9 validates and replaces both files together.
dev-content-local:
    #!/bin/zsh
    set -eu
    cargo build --release --locked --features content-dev --target-dir "{{root}}/checks"
    mkdir -p "{{root}}/playtest"
    scratch="$(mktemp -d '{{root}}/playtest/content.XXXXXXXX')"
    cp -f tests/fixtures/v1/recovery/writer-b.json "$scratch/settings.json"
    LEONIE_DATA_DIR="$scratch" "{{root}}/checks/release/leonie"

# Compare the fixed game against the R2 reference without opening a window.
test-scenarios:
    cargo test --release --locked --target-dir "{{root}}/checks" scenario::

alias preview-r3 := preview-r2

alias preview-r4 := preview-r2

test-remap:
    LEONIE_OFFSCREEN=1 LEONIE_PAD_TEST=1 LEONIE_SCREENSHOTS=1 LEONIE_REMAP_TEST=1 just playtest-local

alias preview-r5 := preview-r2

check-spatial:
    python3 -B art/spatial/manifest.py
    python3 -B -m unittest discover -s art/spatial

export-spatial:
    python3 -B art/spatial/manifest.py --write

test-playground-export:
    #!/bin/zsh
    set -eu
    mkdir -p '{{root}}/reports'
    dir="$(mktemp -d '{{root}}/reports/playground.XXXXXXXX')"
    for pass in a b; do
        LEONIE_EXPORT_DIR="$dir/$pass" /Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --threads 3 --python-exit-code 1 --python art/spielplatz/build.py
        python3 -B art/spatial/manifest.py --pilot "$dir/$pass/Spielplatz.glb"
    done
    cmp "$dir/a/Spielplatz.json" "$dir/b/Spielplatz.json"

# Assert scene ownership, visibility and stable asset counts through ten returns.
test-residency:
    LEONIE_OFFSCREEN=1 LEONIE_SIZE=480x300 LEONIE_RESIDENCY_TEST=1 just playtest-local
