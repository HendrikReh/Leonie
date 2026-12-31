# Leonie profile storage and privacy

## R4 control settings

The directory stays `Profiles-v2`. Global records and players with default controls use V2 with the original field set. A changed keyboard or pad mapping adds `data.Player.preferences.bindings` and makes just that player's current record V3. V3 stores fixed-length arrays of named physical inputs. Their action order is frozen by `KEYS` and `BUTTONS` in [bindings.rs](../src/bindings.rs). Changing the order or the serialized names requires migration. Invalid lengths, unknown controls, duplicate assignments and mismatched versions fail validation. Sparse V1 imports use the defaults.

Returning both maps to defaults writes a V2 primary again. Backups and archives can contain both versions. Continue to use R4 after any remap. A pre-R4 client refuses a V3 primary and can block writes when a V3 backup remains. For rollback keep a separate pre-R4 copy with its matching binary. Do not copy individual older records over current progress. Test previews use a fresh directory.

## Ownership and lifetimes

The game keeps the existing two visible slots. Permanent IDs `p01` and `p02` identify Leonie and Test. The separate `global` record contains the selected ID. Each record has an independently validated schema version, owner ID and revision. The game loads V1 once from the existing folder. In-memory gameplay still uses the two slots, while storage receives immutable records keyed by ID.

| Lifetime | Contents | Pause, restart and relaunch |
| --- | --- | --- |
| Global | Selected profile ID | A switch saves the new selection and clears queued input. |
| Profile preferences | Jump aids, input device, bindings, tips, speech, text, camera sensitivity and inversion, music and sound levels | Keep per ID through pause, restart, replay, switch and exit. |
| Campaign | Highest milestone, garden hearts, rescues, dust, bloom, Luna, homes, gate and bear | Merge achievements monotonically. Repeated scenes can set the same flags without granting a second reward. |
| Checkpoint | Bedroom, stone, awakened garden or Heart Tree | Continue starts safely. The clearing resumes at the tree. The active replay never moves the permanent return point. |
| Creative | Brick arrangement, picture stars, indoor toy positions except Ina, sand cakes and treasure state | Carry into restart and replay. Deliberate edits persist even in replay. |
| Session | Replay flag, travel, live scenes, rides, held objects, owl visit, rounds and temporary stars | Pause holds the session. Restart, returning to the title, switching and exiting discard transient scene progress. |
| Frame | Camera smoothing, interpolation, input edges, render entities and audio playback | Never serialized. Pause holds world presentation. |
| Family | Approved recordings | Shared across profiles. Profile management never deletes recordings. |

## Publication and writing

R2 takes the R1 lock before reading. The existing `settings.json` and `settings.bak` remain untouched. Import builds a complete `Profiles-v2.pending` tree of three validated records. A single rename publishes `Profiles-v2`. A restart can reuse matching staged records. A separate marker protects against silently reimporting V1 if the published directory disappears. Conflicting staging data requires inspection. V1 and V2 do not synchronize after import. Keep the previous app and originals together for rollback. Never alternate clients on a live profile.

Each owner has a separate lock outside its replaceable directory and a dedicated worker. Saving publishes the latest snapshot without waiting for disk. An in-flight revision can acknowledge only itself. Later changes coalesce in one pending slot. A failure leaves the newest version pending for a retry after two real seconds. Shutdown joins the workers and makes a final attempt. Changes can still be lost on persistent failure or a forced exit before acknowledgement. Startup, manual maintenance and shutdown may block. The test driver waits explicitly when checking saved bytes.

## Recovery and maintenance

The three owner directories are `p01`, `p02` and `global`. Each has a `current.json` and up to three prior generations. Rotation chooses the slot using the last committed revision. Before replacement the worker checks the primary and backups against the bytes that it owns, writes and syncs a unique sibling, reads it back and renames it. Retrying an interrupted replacement reuses the same backup slot. Approval requires matching V2 or V3 owner, version, record shape including nested keys and a successful typed round trip. V1 alone accepts missing historical fields.

A missing or damaged published primary selects the newest compatible backup by revision for read-only preview. Unknown versions and access failures block writes. A warning about one player record leaves the other independently writable. A second game process is read-only for the entire session. The separate German administration command requires the game to be closed. Recovery preserves damaged bytes before installing the preview. If no compatible copy exists, preserve the originals and inspect them outside the game.

Deletion and archive restoration require an explicit typed confirmation naming the profile. A validated incoming directory includes the operation receipt. The old directory moves to a dated archive and the incoming directory takes its place. Startup finishes a confirmed operation interrupted between these renames. A confirmed restoration over an unreadable JSON document or missing primary quarantines the old directory. An inaccessible or unsupported version still blocks the operation. Neither reset nor profile management erases the original V1 files or shared voices.

The retention period is 30 days from confirmation using the local system clock. Expired generations stop appearing in the restore menu even if cleanup failed. Opening the profile retires recognized expired files and abandoned preparation copies. Damaged originals, quarantined files, unsupported versions and unknown files are preserved for adults to inspect. This is recoverable profile management. It does not securely erase old data. Interruption tests cover loss of the process, without a guarantee against hardware failure, a stalled filesystem or power loss.

## Privacy and verification

Approved line files are shared at `Leonie/Stimmen` under the user's Application Support directory. Studio can still preview approved V1 takes. A removal marker prevents an old recording from unexpectedly returning after replacement. Studio deletes only regular files matching its own UUID draft convention after a one-minute grace period. The game reads exact approved filenames for Leonie's lines. It validates PCM format, sample count, size and signal. Test launches bypass personal recordings altogether.

The application keeps at most 64 allowlisted event codes in `technical.log`. There are no free-text fields. Export rebuilds counts from the allowlist and uses exclusive creation, so a contaminated log cannot inject a path, identifier, input or save into the output. Developer build and playtest console output stays separate from the adult export. No upload or microphone access is needed to play.

Run `just verify-local` for standard checks. `just test-profiles` builds both modes, launches the test title with a synthetic V1, then invokes the actual German administration and export commands on the migrated copy. `just test-paths` exercises path refusal. `just test-studio` builds Studio separately and uses a synthetic waveform in an exclusive temporary directory. For a family preview, run `just preview-r2`. Each preview has a new synthetic Test profile. See the [milestone report](r2.md) for what was run.
