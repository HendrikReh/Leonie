# Target architecture and migration

The game at `37d765e` runs one Rust package with Bevy plugins, Avian collision queries and a 100 Hz controller. The design below describes the approved destination. [Decision register](decisions.md) · [Programme and risk register](programme.md) · [Baseline](baseline.md)

## Ownership

```mermaid
flowchart TD
  App[Application composition] --> Sim[Bevy simulation]
  App --> View[Presentation]
  App --> IO[Infrastructure]
  Sim --> Rules[Domain rules]
  View --> Contracts[State views and typed occurrences]
  IO --> Contracts
  Sim --> Contracts
  Contracts --> Rules
```

Arrows show dependency direction. The application composes adapters, simulation and presentation. Game rules can use math types and pure functions. The simulation owns changes to authoritative state. Presentation reads snapshots and events. Persistence acknowledges immutable saves through a narrow interface. The application supplies inputs, data and acknowledgements to the simulation. Keep ownership private within feature modules and expose operations that preserve invariants.

## Transfer of responsibility

| Existing implementation | Destination and first transfer | Evidence before removing old path |
| --- | --- | --- |
| `src/settings.rs`, `movement::companion` | R1 protects shared V1 storage. R2 separates per-profile data, snapshots, writer and recovery from gameplay. | Two-process, future-version, failure, shutdown, migration and replay tests |
| `src/main.rs`, `movement::simulate`, `Journey` | R3 composes explicit sets. Move player motion first and migrate each remaining owner with its feature. Keep the existing jump math. | Seeded inputs produce the same tick outcomes and inclusive jump windows |
| `view.rs`, `world.rs`, `motes.rs`, `sound.rs` | R3 supplies pause-aware clocks and typed pickup and menu-change events. R8 measures rendering costs. | Pause holds transforms, each pickup sounds once and changing labels has no effect |
| `controls.rs`, `ui.rs`, `bricks.rs` | R4 owns logical actions, context and priorities. Devices supply intent. UI selects glyphs and localized hints. | Identical available actions, including early playground stomp and hints off |
| `actors.rs`, `heart.rs`, `games/` | R4 separates actor identity, character controller and AI or player intent. Campaign ownership stays with Leonie. | A test hands Ina back to AI without stuck input or duplicate saves |
| `portal.rs`, `glade.rs`, `sky::Place`, `room/` | R5 moves occupied location and travel into world ownership. Subregion queries stay spatial. | Both garden entrances, tunnel, island and clearing round trip and resume |
| `art/`, `home.rs`, `playground.rs` | R5 exports static spatial contracts from scripted Blender scenes. Rust retains moving collision behavior. | Compare generated IDs, dimensions, anchors and GLBs before retiring source readers |
| `enchantment.rs`, `lumies.rs`, `portal.rs`, `glade.rs`, visual effects | R6 uses one Heartstone definition for charge, range, arrival and reactions. Preserve special target padding and occlusion. | Target priority and boundary tests at 3 and 5.5 metres, including 155-tick effects |
| `heart.rs`, `luna.rs`, `homes.rs`, `gate.rs`, `glade.rs`, `voice.rs` | [R7](../narrative.md) uses one fixed timeline for five scenes. The original chapters own specialized motion and the mixer selects approved takes. | Compare full, interrupted, skipped and read-only outcomes |
| `playtest.rs` and launchers | R0 isolates builds. R3 extracts scenario drivers. R8 and R9 separate benchmarks and packaged applications. | Headless and rendered routes remain independently runnable. Launch offline outside the checkout. |

Each temporary adapter needs a Beads owner, consumers, removal condition and comparison evidence. Use one authoritative writer for each field throughout the transfer. Revert the affected feature when comparison fails. Preserve historical save readers.

## Tick, input and effects

```mermaid
flowchart LR
  Devices[Devices or seeded driver] --> Intent[Actor intent]
  AI[Ina AI] --> Intent
  Intent --> Actions[Resolve actions]
  Actions --> Ability[Abilities]
  Ability --> Motion[Motion and collisions]
  Motion --> Interact[World and companions]
  Interact --> Story[Story and progression]
  Story --> Publish[Publish state and events]
  Publish --> Save[Pending save snapshot]
  Publish --> Render[Interpolated image and audio]
```

Use the sequence as a dependency contract. Preserve established exceptions with a trace before changing order. Consume one-shot inputs once across multiple ticks per display frame. The fixed clock advances by 10 ms. Pausing holds both the simulation and its presentation fraction. Menus and loading use real time. The title has an explicit animated context. Use the existing jump grace of 15 ticks and input buffer of 18 ticks with independently persisted switches.

## Locations and production

```mermaid
flowchart LR
  Blender[Scripted Blender scene] --> Export[GLB and versioned manifest]
  RON[Typed RON definitions] --> Validate[Reference checks]
  Export --> Validate
  Validate --> Package[Approved package]
  Package --> Loading
  Unloaded --> Loading --> Ready --> Active
  Active --> Suspended --> Active
  Suspended --> Unloaded
  Loading -->|failure| Previous[Last safe location]
```

Retain the garden view through the apartment doors. Hold the source until the destination can be activated. Distinguish travel phase, occupied location and safe return point. During a clearing visit the safe resume point remains the Heart Tree. Keep identifiers stable across changes to German prose, asset paths and ordering.

## Save flow

```mermaid
flowchart LR
  Change[Pending revision] --> Snapshot[Immutable profile snapshot]
  Snapshot --> Writer[Single owner per profile]
  Writer --> Temp[Validate temporary file]
  Temp --> Replace[Rotate good generations and replace]
  Replace --> Ack[Acknowledge saved revision]
  Writer -->|failure| Retry[Warn and retry]
  Retry --> Snapshot
```

Only acknowledge the revision that reached storage. Preserve newer pending state through retries and shutdown. Load a supported primary or recover from compatible backups newest first. Protect unknown future versions even when an older backup exists. Never silently replace damaged or inaccessible data.

## Decision records

**ARCH-009, 010, 031–034 · Package and simulation.** Journey couples independent features. Keep the single package and extract owners as existing behaviors migrate. Separate crates were considered. Module visibility and schedule tests carry the initial enforcement cost. Revisit crate boundaries when a separate consumer or measured build problem justifies them.

**ARCH-015, 016, 037–046 · Authoring.** Today some Blender scripts interpret Rust source and some scene coordinates are duplicated. Scripted exports plus validated RON replace that coupling. A custom editor and open-ended scripting remain deferred. The pipeline takes on schema maintenance. Revisit after production experience with the Emerald.

**ARCH-021–024, 050–054 · Persistence.** One shared file permits stale writes across slots. Independent snapshots preserve ownership and recovery but require migration and acknowledgement tests. Retain the protected V1 path until the new storage passes fault injection. Revisit if save ownership or the offline model changes.

**ARCH-076–085 · Distribution.** Runtime models and shaders use external paths while some audio and art are embedded. A standalone allowlisted bundle must check both sources. Stable and Test identities add packaging work but protect family data. Keep Studio optional and separate. Revisit signing and distribution when moving beyond trusted family hardware.
