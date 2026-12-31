# Leonie architecture decisions

The four rounds approved these 100 decisions for the migration from `37d765e`. They describe the target. For current delivery status see Beads epic `Leonie-k87`. ARCH numbers preserve the question order of this review. Older game-design Q numbers belong to a separate series.

[Programme and risks](programme.md) · [Target architecture](overview.md) · [Baseline protocol](baseline.md)

The delivery column identifies the main evidence owners. Cross-cutting decisions also apply at each [milestone review](programme.md#acceptance). Inspect any referenced task with `bd show <id>`. Record later changes as superseding decisions so the original rationale remains traceable.

## Round 1 — Strategic direction

| ID | Approved decision | Delivery in Beads |
| --- | --- | --- |
| ARCH-001 | Design for all six kingdoms and the complete campaign. Keep every migration playable. | Leonie-k87.2.1, Leonie-k87.8.3, Leonie-k87.12.3 |
| ARCH-002 | Pause major campaign expansion through the foundations described in ARCH-100. | Leonie-k87.2.1, Leonie-k87.8.3 |
| ARCH-003 | Target stable 60 FPS on an 8 GB base Apple M1 at 1280 × 800 internal pixels. Scale up on faster Macs. | Leonie-k87.2.1, Leonie-k87.2.3, Leonie-k87.10.1, Leonie-k87.10.4, Leonie-k87.10.5 |
| ARCH-004 | Author repeated world, item, ability and dialogue definitions as data. Rust owns behavior. | Leonie-k87.6.2, Leonie-k87.8.1 |
| ARCH-005 | Keep the family game private and offline, with local saves and no accounts, telemetry, runtime network or external services. | Leonie-k87.2.1, Leonie-k87.4.5, Leonie-k87.11.2, Leonie-k87.11.3, Leonie-k87.11.4 |
| ARCH-006 | Establish actor identity and input ownership now so a second player can take over Ina later. | Leonie-k87.6.3 |
| ARCH-007 | Automate quality checks, performance comparisons, migration tests, dependency review and architectural records. | Leonie-k87.2.4, Leonie-k87.5.4, Leonie-k87.11.1, Leonie-k87.12.3 |
| ARCH-008 | Use German for players and English for engineering documentation and code comments. | Leonie-k87.3.7, Leonie-k87.9.2, Leonie-k87.12.1 |

## Round 2 — Architecture and boundaries

| ID | Approved decision | Delivery in Beads |
| --- | --- | --- |
| ARCH-009 | Keep a single Rust package with encapsulated modules and Bevy plugins. Require evidence before adding crates. | Leonie-k87.5.1, Leonie-k87.12.2 |
| ARCH-010 | Move state out of Journey incrementally into player, companion, world, progression, ability, story, inventory and session owners. | Leonie-k87.5.1 |
| ARCH-011 | Publish typed events for completed actions. Read durable conditions from state and resolve core gameplay synchronously. | Leonie-k87.3.6, Leonie-k87.5.3, Leonie-k87.8.2 |
| ARCH-012 | Run a seeded, input-driven 100 Hz simulation without graphics, window, audio or devices. Reproduce traces on the same supported build and platform. | Leonie-k87.5.1, Leonie-k87.5.2, Leonie-k87.5.4 |
| ARCH-013 | Support unloaded, loading, ready, active and suspended locations. Retain visible neighbors and release distant areas. | Leonie-k87.7.1, Leonie-k87.7.3 |
| ARCH-014 | Use typed stable location identities and explicit transitions. Keep spatial queries for physical subregions. | Leonie-k87.7.1, Leonie-k87.7.3 |
| ARCH-015 | Use typed RON for gameplay, GLB for models and placement, Rust for behavior, WESL for shaders and versioned JSON for saves. | Leonie-k87.7.2, Leonie-k87.8.1 |
| ARCH-016 | Export static geometry, collision proxies, spawn points, interactions and camera anchors from scripted Blender scenes. Rust owns dynamic rules. | Leonie-k87.7.2, Leonie-k87.7.4 |
| ARCH-017 | Provide a reusable timeline for actors, cameras, audio, dialogue, effects, progression, pause, skip and replay. Permit specialized Rust actions. | Leonie-k87.9.1, Leonie-k87.9.2, Leonie-k87.9.3 |
| ARCH-018 | Resolve available actions, priorities, prerequisites and targets once for execution, hints and every input device. | Leonie-k87.3.5, Leonie-k87.6.1, Leonie-k87.6.2 |
| ARCH-019 | Prove reusable magic on the Heartstone before extending it with the Emerald and subsequent elemental stones. | Leonie-k87.8.2, Leonie-k87.8.3 |
| ARCH-020 | Feed independent character controllers from interchangeable human or AI intent. Preserve solo behavior. | Leonie-k87.6.3 |
| ARCH-021 | Separate global settings and per-profile progress and preferences. Migrate original files intact and keep three rotating known-good backups. | Leonie-k87.3.2, Leonie-k87.3.3, Leonie-k87.3.4, Leonie-k87.4.1, Leonie-k87.4.2, Leonie-k87.4.3 |
| ARCH-022 | Allow one writer per profile. Coalesce immutable snapshots off the simulation thread, acknowledge success, retry failures and drain on shutdown. | Leonie-k87.3.2, Leonie-k87.3.3, Leonie-k87.4.2 |
| ARCH-023 | Weiter resumes safely. Von Anfang an replays scenes while preserving furthest achievements and creations. Permanent deletion is separate. | Leonie-k87.3.7, Leonie-k87.4.3, Leonie-k87.4.4, Leonie-k87.9.4 |
| ARCH-024 | Exclude private media, dev data and telemetry. Clean abandoned drafts, isolate tests and check the final package automatically. | Leonie-k87.3.1, Leonie-k87.4.5, Leonie-k87.9.2, Leonie-k87.10.2, Leonie-k87.11.1, Leonie-k87.11.2, Leonie-k87.11.3, Leonie-k87.11.4 |
| ARCH-025 | At the M1 target aim for ≤13 ms typical workload, ≤16.67 ms P95, ≤25 ms P99, ≤2 GB memory, ≤5 s to interactive title and ≤3 s per location change. | Leonie-k87.2.3, Leonie-k87.10.1, Leonie-k87.10.3, Leonie-k87.10.4, Leonie-k87.10.5 |
| ARCH-026 | Offer Comfortable, High and Maximum with automatic first selection. Scale rendering costs while preserving core cues and art direction. | Leonie-k87.7.3, Leonie-k87.10.4 |
| ARCH-027 | Cover major features through unit, headless scenario, rendered integration and performance checks. Test confirmed bugs where practical. | Leonie-k87.12.3 |
| ARCH-028 | Use GitHub Actions for non-private automated checks. Run sensitive, graphical and hardware-specific verification locally. | Leonie-k87.5.4, Leonie-k87.11.1 |
| ARCH-029 | Ship incremental, independently playable milestones with tests and documentation throughout. ARCH-094 refines the sequence. | All milestone reviews |
| ARCH-030 | Protect movement, timing, controls, assists, characters, voices, music, camera, activities and pacing. Review deliberate changes separately. | Leonie-k87.2.1, Leonie-k87.2.2, Leonie-k87.9.1, Leonie-k87.9.3, Leonie-k87.12.3 |

## Round 3 — Technical contracts

| ID | Approved decision | Delivery in Beads |
| --- | --- | --- |
| ARCH-031 | Keep domain rules independent of I/O and presentation. Simulation coordinates rules, presentation and infrastructure consume them, application composes all. | Leonie-k87.5.1, Leonie-k87.5.3, Leonie-k87.12.2 |
| ARCH-032 | Group by feature with small public interfaces, local tests and shared infrastructure. Add modules as consumers migrate. | Leonie-k87.5.1, Leonie-k87.12.2 |
| ARCH-033 | Represent independent actors and objects as entities, shared state as resources, rules as pure Rust and snapshots as serializable values. | Leonie-k87.5.1, Leonie-k87.6.3, Leonie-k87.7.1 |
| ARCH-034 | Order fixed-tick dependencies explicitly from inputs through movement, interactions, companions and progression to events and save capture. Parallelize independent work. | Leonie-k87.4.2, Leonie-k87.5.1, Leonie-k87.5.2, Leonie-k87.5.3 |
| ARCH-035 | Freeze simulation and presentation clocks during pause. Real time serves menus, diagnostics and loading. Title animation has its own context. | Leonie-k87.3.6, Leonie-k87.5.2 |
| ARCH-036 | Keep mutable internals private and expose operations that enforce invariants. Avoid mechanical accessor layers. | Leonie-k87.5.1, Leonie-k87.5.3, Leonie-k87.6.1, Leonie-k87.12.2 |
| ARCH-037 | Assign permanent typed IDs to locations, objects, rewards, abilities, lines and sequences. Validate uniqueness and map retired IDs explicitly. | Leonie-k87.4.1, Leonie-k87.7.1, Leonie-k87.7.2, Leonie-k87.8.1 |
| ARCH-038 | Organize shared, home, Heart Tree and kingdom content as self-contained packages referencing validated runtime assets. | Leonie-k87.8.1 |
| ARCH-039 | Fail checks on duplicate, missing, dangling, invalid, unreachable mandatory or unsupported content. Identify file and ID and recover safely at runtime. | Leonie-k87.8.1, Leonie-k87.8.4 |
| ARCH-040 | Export versioned Blender manifests with IDs, transforms, proxies, anchors, material categories, triangle counts and texture sizes. Cross-check GLBs and end Rust-source scraping. | Leonie-k87.7.2, Leonie-k87.7.4 |
| ARCH-041 | Precompute deterministic texture, geometry, material and navigation work where profiling warrants it. Document reproducibility. | Leonie-k87.7.4, Leonie-k87.10.3 |
| ARCH-042 | Allow development-only reload of selected validated content and tuning. Keep the last valid state on errors. Exclude watchers from releases. | Leonie-k87.8.4 |
| ARCH-043 | Defer a custom editor until recurring production friction justifies it. Use Blender, validation and inspection tools first. | Leonie-k87.8.1, Leonie-k87.8.4 |
| ARCH-044 | Compose abilities from activation, targeting, shape, effects, reactions and progression with typed Rust extensions for exceptions. | Leonie-k87.8.2, Leonie-k87.8.3 |
| ARCH-045 | Represent reusable object capabilities and reactions with typed components. Keep unique story behavior explicit. | Leonie-k87.8.2, Leonie-k87.8.3 |
| ARCH-046 | Use a finite typed timeline with synchronized parallel actions, actual cue durations and explicit control restoration. Avoid general scripting. | Leonie-k87.9.1, Leonie-k87.9.2, Leonie-k87.9.3 |
| ARCH-047 | Permit deliberate skips after completion with identical outcomes. Storybook replays leave saves unchanged. Interrupted sequences restart safely. | Leonie-k87.4.4, Leonie-k87.9.4 |
| ARCH-048 | Future co-op shares the camera and Leonie’s campaign. Ina supports join, leave, AI return, gentle reunion and generous separation limits. | Leonie-k87.6.3 |
| ARCH-049 | Assign each logical action one identity across bindings, pictograms, mouse and accessibility. Support remaps, conflict detection, defaults and automatic switching. | Leonie-k87.3.5, Leonie-k87.6.1, Leonie-k87.6.2 |
| ARCH-050 | Declare campaign, creative, preference, checkpoint, session and frame lifetimes per feature across pause, restart, switch, exit and replay. | Leonie-k87.4.1, Leonie-k87.4.2, Leonie-k87.4.4, Leonie-k87.7.1, Leonie-k87.9.4 |
| ARCH-051 | Keep forward migrations and historical fixtures for every adopted schema. Preserve originals and refuse writes over future versions. | Leonie-k87.3.4, Leonie-k87.4.1, Leonie-k87.4.3 |
| ARCH-052 | Validate primary then compatible backups newest first. Preserve damage and explain recovery in German. An adult decides before discarding progress. | Leonie-k87.3.2, Leonie-k87.3.4, Leonie-k87.4.3 |
| ARCH-053 | Separate profile management from play. Require informed adult confirmation and a recoverable, time-limited local archive for deletion. | Leonie-k87.2.2, Leonie-k87.4.3, Leonie-k87.12.3 |
| ARCH-054 | Default to disposable test data. Before loading, reject resolved paths overlapping family data. Restrict persistent fixtures to designated development roots. | Leonie-k87.3.1, Leonie-k87.4.5, Leonie-k87.8.4 |
| ARCH-055 | Benchmark title, bedroom, tent, apartment, garden, playground, building, awakening, portal, Heart Tree, clearing and stress with controlled paths, settings and seeds. | Leonie-k87.2.3, Leonie-k87.10.1, Leonie-k87.10.5 |
| ARCH-056 | After measuring variance, warn and investigate repeated regressions at +5/+10% median and P95, +5/+15% memory, +10/+20% startup, loading and triangles. Check absolute limits separately. | Leonie-k87.2.3, Leonie-k87.10.1 |
| ARCH-057 | Budget visible and shadow geometry, draws, textures, materials, skinned meshes, transparency, lights, particles and audio per location and quality tier. | Leonie-k87.2.3, Leonie-k87.7.2, Leonie-k87.10.2, Leonie-k87.10.3 |
| ARCH-058 | Profile inactive updates, residency, shadow geometry, LOD, repeated material and mesh writes, allocations, shaders and dynamic resolution in that initial order. | Leonie-k87.7.3, Leonie-k87.10.3, Leonie-k87.10.4 |
| ARCH-059 | Gate diagnostics behind a development feature. Show timing, scene, simulation, input, progression, persistence, assets and narrative state. | Leonie-k87.8.4, Leonie-k87.10.2 |
| ARCH-060 | Preserve representative traces and approved scene images with fixed cameras, tolerant comparisons and human review. Exclude private originals. | Leonie-k87.2.2, Leonie-k87.5.4, Leonie-k87.12.3 |
| ARCH-061 | Prioritize behavioral coverage of saves, assists, abilities, transitions, prerequisites, disconnects, pause, replay and invalid content. | Leonie-k87.2.2, Leonie-k87.3.5, Leonie-k87.5.4 |
| ARCH-062 | Review files over 500 lines, functions over 75 lines, more than seven arguments or four nesting levels, broad mutation and repeated constants. Use judgment. | Leonie-k87.5.1, Leonie-k87.12.2 |
| ARCH-063 | Keep concise decision records with context, alternatives, consequences and reconsideration conditions. Track delivery and durable project memory in Beads. | Leonie-k87.12.1 |
| ARCH-064 | Require checks, regressions, save compatibility, documented budget exceptions, privacy, updated docs, a playable build and family testing of material changes. | Leonie-k87.12.3 |
| ARCH-065 | Require a real consumer, owner, verification strategy and immediate benefit or approved roadmap requirement for each abstraction. | Leonie-k87.5.1, Leonie-k87.8.3, Leonie-k87.12.2 |

## Round 4 — Production and release

| ID | Approved decision | Delivery in Beads |
| --- | --- | --- |
| ARCH-066 | Preserve 37d765e as the playable, visual, synthetic-save, route and performance reference, including known defects and manual gaps. | Leonie-k87.2.1, Leonie-k87.2.2, Leonie-k87.2.3 |
| ARCH-067 | Address failed writes, competing writers, future formats, test isolation, mouse stomp, pause and documentation defects before major restructuring. | Leonie-k87.3.1, Leonie-k87.3.2, Leonie-k87.3.3, Leonie-k87.3.4, Leonie-k87.3.5, Leonie-k87.3.6, Leonie-k87.3.7 |
| ARCH-068 | Migrate features end to end using existing gameplay, starting reusable magic with the Heartstone. | Leonie-k87.4.1, Leonie-k87.5.1, Leonie-k87.5.3, Leonie-k87.6.1, Leonie-k87.7.2, Leonie-k87.8.2, Leonie-k87.9.1 |
| ARCH-069 | Track each temporary adapter in Beads with its consumers and explicit removal condition. | Leonie-k87.7.4, Leonie-k87.12.2 |
| ARCH-070 | Run one central architectural migration at a time. Parallelize independent checks or docs within the two to three external-drive checkout limit. | Leonie-k87.2.4 |
| ARCH-071 | Adopt documented just recipes over Cargo and validators, including worktree-local variants. | Leonie-k87.2.4, Leonie-k87.11.1 |
| ARCH-072 | Isolate interactive, development, playtest, benchmark and packaging outputs. Control disk use and preserve the playable build. | Leonie-k87.2.4, Leonie-k87.11.3 |
| ARCH-073 | Pin and review Rust, production tools, Python environments and model revisions. Upgrade Bevy with compatible Avian separately where practical. | Leonie-k87.2.4, Leonie-k87.11.1, Leonie-k87.11.2 |
| ARCH-074 | Version approved runtime assets and production scripts. Exclude experiments and caches. Measure growth before considering LFS and preserve history. | Leonie-k87.11.2 |
| ARCH-075 | Use one focused branch, isolated worktree and review per increment. Require explicit permission for Git commits, pushes and PRs. | Leonie-k87.2.4 |
| ARCH-076 | Deliver a standalone Finder-launchable application containing prepared runtime assets. Keep the Cargo launcher for development. | Leonie-k87.11.3, Leonie-k87.11.5 |
| ARCH-077 | Support Apple Silicon M1 and newer first. Isolate platform code and defer other platforms. | Leonie-k87.2.1, Leonie-k87.11.3 |
| ARCH-078 | Support local family builds and optional Developer ID signing and notarization with credentials outside Git. | Leonie-k87.11.5 |
| ARCH-079 | Separate stable and test bundle IDs, writable roots, preferences, profiles and diagnostics. | Leonie-k87.11.3, Leonie-k87.11.4, Leonie-k87.11.5 |
| ARCH-080 | Install manually, retain the previous app and pre-migration copy, verify save compatibility and rehearse coordinated rollback. | Leonie-k87.11.5 |
| ARCH-081 | Package Stimmenstudio independently. Keep microphone access and take approval there and share a version-independent family recording location. | Leonie-k87.4.5, Leonie-k87.9.2, Leonie-k87.11.4 |
| ARCH-082 | Allowlist all bundled and embedded resources. Fail packaging on unexpected or missing files and exclude sources, drafts and private media. | Leonie-k87.11.3, Leonie-k87.11.4, Leonie-k87.11.5 |
| ARCH-083 | Record origins and rights for all distributable assets and dependencies by file or production group, including generation tooling. | Leonie-k87.11.2 |
| ARCH-084 | Review advisories, licenses and dependency trees. Baseline exceptions with justification and investigate new findings before release. | Leonie-k87.11.1, Leonie-k87.11.5 |
| ARCH-085 | Rotate minimal local technical logs. Exclude identifiers, raw saves, input streams and media. Permit deliberate adult export only. | Leonie-k87.4.5 |
| ARCH-086 | Provide reproducible fast, standard, extended and release suites. Report what ran and what remains unverified. | Leonie-k87.2.4, Leonie-k87.5.4, Leonie-k87.11.1, Leonie-k87.11.5, Leonie-k87.12.3 |
| ARCH-087 | Split the playtest driver into reusable operations, fixtures, assertions and per-feature scenarios. Retain rendered UI checks. | Leonie-k87.5.4 |
| ARCH-088 | Record hardware, OS, revision, build, resolutions, preset, scenario, warm-up, sample count, percentiles, misses, memory and baseline delta. Separate simulated time, throughput and pacing. | Leonie-k87.2.3, Leonie-k87.10.1, Leonie-k87.10.5 |
| ARCH-089 | Require actual base M1 evidence for compliance. Keep missing evidence visible without blocking unrelated work. | Leonie-k87.2.3, Leonie-k87.10.1, Leonie-k87.10.5 |
| ARCH-090 | Observe short family playtests for visible milestones. Record discovery, independence, recognition, joy, frustration, camera and resume without personal recordings. | Leonie-k87.2.2, Leonie-k87.9.3, Leonie-k87.12.3 |
| ARCH-091 | Build a private local Zensical site with German illustrated player help and English engineering, production, quality, decision and release guides. Check links strictly. | Leonie-k87.3.7, Leonie-k87.12.1 |
| ARCH-092 | Keep Mermaid diagrams near their contracts for composition, scheduling, travel, input, abilities, story, storage, production, assets and packaging. | Leonie-k87.12.1 |
| ARCH-093 | Reconcile existing Beads against evidence. Retain manual and active work and link overlapping tasks without duplicating them. | Leonie-k87.12.3 |
| ARCH-094 | Use one modernization epic spanning R0 baseline through R10 documentation and acceptance, with concrete dependencies, risks, checks and criteria. | Leonie-k87.12.3 |
| ARCH-095 | Preserve ARCH-001 through ARCH-100 across Beads and the repository. Keep earlier design Q identifiers independent. | Leonie-k87.12.1, Leonie-k87.12.3 |
| ARCH-096 | Mirror concise engineering rules in AGENTS.md and CLAUDE.md and link the maintained guides. | Leonie-k87.2.4, Leonie-k87.12.1, Leonie-k87.12.2 |
| ARCH-097 | Once implementation is authorized, handle routine engineering within the approved milestone. Escalate scope conflicts, consequential gameplay changes, irreversible actions and family decisions. Stop for milestone acceptance. | Leonie-k87.12.3 |
| ARCH-098 | Report delivery, architecture, compatibility, checks, performance, privacy, docs, risks, family verification and Beads status per milestone. | Leonie-k87.12.3 |
| ARCH-099 | Independently review high-impact storage, concurrency, scheduling, unloading, packaging, recording and architecture changes. Verify resulting fixes. | Leonie-k87.12.3 |
| ARCH-100 | Require R0–R6 acceptance before campaign expansion, with Emerald first. Require R7 for major new sequences. Continue R8 after budgets, allow independent R9 work and consolidate in R10. | Leonie-k87.8.3, Leonie-k87.9.4, Leonie-k87.12.3 |

## Superseding decisions

| ID | Decision | Replaces | Delivery in Beads |
| --- | --- | --- | --- |
| ARCH-101 | Publish the source, a signed download and a German project page under a noncommercial license. The game itself stays offline, without accounts or telemetry. Public texts present Leonie as a game character. Decided by the owner on 2026-12-31. | The private distribution in ARCH-005 and the private site in ARCH-091 | Leonie-a0m |
