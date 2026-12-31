# Implementation programme

Beads epic **Leonie-k87** owns delivery. This guide describes the approved sequence and how to review a milestone. Use Beads for current status, claims, blockers and exceptions. Design approval alone does not authorize implementation, Git publication or a release.

[Decision register](decisions.md) · [Architecture and migration](overview.md) · [Reference protocol](baseline.md)

## Finding the next increment

```sh
bd show Leonie-k87
bd ready --label modernization --exclude-type epic --limit 0
bd list --parent Leonie-k87.2 --limit 0
bd show Leonie-k87.2.1
bd dep cycles
```

Begin with the playable reference and isolated builds. The release-input inventory can run independently. Use a separate task branch and worktree per increment. Restrict changes to central state, storage and world ownership to one migration at a time. Related issues preserve prior work and its acceptance history. A blocking edge means the prerequisite must finish before the dependent can start.

The approved rounds are captured in Leonie-k87.13 through Leonie-k87.16. Use the ARCH series when citing them. Earlier Q numbers refer to game design. These decisions establish direction, while the implementation and review tasks remain separate.

## Milestones

| Stage | Epic | Review | Accepted outcome |
| --- | --- | --- | --- |
| R0 | Leonie-k87.2 | Leonie-k87.2.5 | Preserve the playable reference and reconcile scope |
| R1 | Leonie-k87.3 | Leonie-k87.3.8 | Protect progress and correct confirmed regressions |
| R2 | Leonie-k87.4 | Leonie-k87.4.6 | Introduce durable profiles and privacy boundaries |
| R3 | Leonie-k87.5 | Leonie-k87.5.5 | Separate simulation state, clocks and event delivery |
| R4 | Leonie-k87.6 | Leonie-k87.6.4 | Unify interactions, controls and actor ownership |
| R5 | Leonie-k87.7 | Leonie-k87.7.5 | Own locations, transitions and asset lifetimes |
| R6 | Leonie-k87.8 | Leonie-k87.8.5 | Prove reusable content and magic with the Heartstone |
| R7 | Leonie-k87.9 | Leonie-k87.9.5 | Migrate narrative, voices and audio |
| R8 | Leonie-k87.10 | Leonie-k87.10.6 | Measure and optimize rendering on Apple Silicon |
| R9 | Leonie-k87.11 | Leonie-k87.11.6 | Package two offline channels and verify release integrity |
| R10 | Leonie-k87.12 | Leonie-k87.12.4 | Validate the documentation and accept the migration |

```mermaid
flowchart LR
  R0 --> R1 --> R2 --> R3 --> R4 --> R5 --> R6
  R6 --> Emerald
  R6 --> R7 --> Stories
  R0 --> Benchmarks
  Benchmarks --> R8
  R5 --> R8
  R2 --> R9
  R7 --> R10
  R8 --> R10
  R9 --> R10
```

Arrows summarize delivery, with each precise prerequisite encoded on the task. After R0, the private documentation site and benchmark harness can advance alongside the core sequence. R8 diagnostics use the migrated spatial contracts. Establish budgets before running optimizations alongside new content. R9 inventory starts immediately, CI follows isolated builds and channel packaging follows R2. R10 integrates release evidence and the final documentation.

Acceptance of R6 releases the architecture prerequisite on **Leonie-h4x.4**. Its original gameplay prerequisites still apply. The test-only growth fixture in R6 does not add Emerald gameplay. Complete R7 before further major narrative sequences, including **Leonie-e54.14**. The first R8 review may record an explicit hardware exception. **Leonie-k87.10.5** remains open until an actual base M1 run, and the M1 claim stays unverified. Keep the R8 epic open for outstanding evidence even when its review allows unrelated work to proceed.

## Scope of the existing backlog

| Existing work | How the programme uses it |
| --- | --- |
| Leonie-24l.5, Leonie-e54.2 | Keep long-term checkpoint and collection requirements. R1 and R2 own failure prevention and migration of current data. |
| Leonie-24l.3, .6 and Leonie-d9o.9 | Keep remapping, menu acceptance and future co-op in their original issues. R4 integrates actions and tests AI handoff. |
| Leonie-24l.7, .8, .10, .14 and .15 | Reuse voice, app, benchmark, automation and debug-tool specifications. Their wider dependencies do not delay baseline collection. |
| Leonie-1od.2, .23, .17 and .46 | Keep physical input, family observations and blank capture investigations distinct from automated route results. |
| Leonie-fbk and Leonie-e54.15.5 | Preserve play and listening feedback and the outstanding artwork for Fips. |
| Leonie-3f1 and Leonie-9hf | The crawling fixes landed in 0933edc. The three release crawl tests passed against 37d765e. Retain the den as a visual reference. |

## Risk register

| Risk | Early signal | Mitigation and recovery | Evidence owner |
| --- | --- | --- | --- |
| Reference contains private data or invalid frames | Unexpected files or uniform screenshots | Quarantine the capture, regenerate with synthetic profiles and reject blank frames | Leonie-k87.2.2 |
| Lost progress | Reopen disagrees with last acknowledged snapshot | Fail writes in fixtures, retry idle changes, preserve originals and stop writing on incompatible versions | Leonie-k87.3.2, Leonie-k87.4.3 |
| Competing writes or stale rollback | Another process replaces a newer checkpoint | Lock shared V1 storage then individual profiles. Restore a verified compatible copy with its matching app | Leonie-k87.3.3, Leonie-k87.11.5 |
| Simulation drift | Tick outcomes or pause snapshots diverge | Compare seeded traces. Restore prior system order and keep the last matching controller | Leonie-k87.5.1, Leonie-k87.5.2 |
| Device-specific action loss | Action exists on only one input path | Compare intents and prompts on both sides of awakening. Retain previous bindings until parity | Leonie-k87.6.1 |
| Unloaded shared scenery | Empty return view, rising mesh or entity counts | Retain visible neighbors and re-enter the last ready area on failure | Leonie-k87.7.3 |
| Content or identity drift | Missing anchor, dangling ID, repeated reward | Reject invalid packages and retain the last validated version and migration mappings | Leonie-k87.8.1, Leonie-k87.8.4 |
| Dialogue or scene drift | Repeated lines, clipped takes, different final state | Compare full, interrupted and skipped playback. Keep original approved audio and restore prior scene owner | Leonie-k87.9.2, Leonie-k87.9.4 |
| Visual or performance regression | Reference differences or repeated threshold breach | Revert individual optimization, profile again and record any accepted tradeoff | Leonie-k87.10.3 |
| Unexpected package contents | Unknown file or embedded source, shared Test path | Reject the candidate, review manifest and retain the previous family build | Leonie-k87.11.3, Leonie-k87.11.4 |
| Migration debt or false completion | Stale adapters, unverifiable tool or missing hardware result | Link an owner, evidence and removal condition. Report untested behavior explicitly | Leonie-k87.12.2, Leonie-k87.12.3 |

## Acceptance

Use the stage review task as the decision point. Check the exact candidate and identify its playable fallback. Attach a short report covering delivered scope, architecture and adapter changes, save and behavior compatibility, tests run and omitted, measured performance, privacy, updated docs, open risks, family feedback and linked follow-ups. Include the revision, build options, evidence location and owner for each exception. Require independent review for significant storage, concurrency, scheduling, loading, packaging, private recording and architecture changes. Recheck resulting fixes.

For visible changes, run a short family session covering discovery, independence, recognition, enjoyment, frustration, camera and resume. Record observations only. Keep real device checks distinct from injected inputs. Stop for milestone acceptance before closing the review. If the candidate fails, keep the previous playable build, preserve family data, record a reproducer and retest the corrected increment. No exception permits silent progress loss or disclosure of private material.
