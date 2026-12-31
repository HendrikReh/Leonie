# Story playback

[Milestone evidence](r7.md) · [Simulation](simulation.md) · [Content](content.md) · [Profiles](profiles.md)

## One director per journey

[The timeline](../src/timeline.rs) holds the active scene, its start tick and the selected line’s playback end. The fixed step owns time at 100 Hz. Scene age starts at zero. At the end tick the director applies the final transition and returns control. The camera, animated rigs, effects and captions can read the same age without advancing it. Pausing and opening settings freeze both the fixed clock and interpolation.

| Scene | Ticks | Action and result | How to restart an interrupted first viewing |
| --- | ---: | --- | --- |
| Awakening | 4650 | Paired animation. Ina leaves the held and placed toy slots, becomes the sole awake companion and releases a wave. | Continue in the garden and touch the stone. |
| Luna | 2500 | Leonie walks around the trunk. Luna calls at 2175. The meeting becomes permanent on exit. | Return to the tree and send another wave. |
| MoveIn | 640 | At 430 Fips moves into the house. | With Fips, reach the resting place after meeting Luna. |
| Gate | 960 | The nest hug continues through tick 129. Release at 130, reveal at 150 and title at 580. | Climb back to the nest and hug Ina. |
| Bear | 1060 | Leaves part at 350. Leonie and Ina see the sleeping bear. | Continue at the tree, cross the gate and approach the hill. |

Each plan pairs motion and camera functions with a finite list of timed actions and an explicit finish. Keep obstacle avoidance, hand placement, gaze and bespoke rig animation in the corresponding scene module. Add a new scene by defining its entry guard, plan, cue windows, completion evidence and canonical replay stage. Exercise each path through [the scenario tests](../src/scenario/story.rs). The owl visit, flight, gate crossing and free play retain their separate behavior.

## German speech

[Line](../src/voice.rs) binds a stable ID to the speaker, German wording and embedded audio. The [content book](content.md) supplies the display text. A cue has a start, a reading window and a hard limit at the next speaker or scene end. Some captions intentionally outlast the sound. Luna’s dialogue keeps the previous text across short gaps. Narration and the paired animation use plain captions.

The bundled length is the final Vorbis sample position divided by the sample rate and rounded up to whole ticks. A valid local mono 24 kHz, 16-bit WAV uses the actual sample count. Only approved Leonie lines qualify. An approved recording may extend the caption into available silence. If it would overlap another speaker, the bundled recording gets the same time check. When neither fits, for example after enabling speech late, the caption still works. A missing embedded file fails compilation. An unavailable length at runtime prevents playback of that clip. No microphone or remote service is involved.

Speech, text and tips are independent preferences. The [mixer](../src/sound.rs) continues to apply music and effects levels and lower both while a voice plays. Pause holds sinks. Returning to the title stops dialogue. Entry at the gate preserves the initiating hug line. Completion suppresses duplicate directions even when skipping. Effects drop queued and active sounds on a time jump, including a resume frame with no fixed tick.

## Persistence and replay

[Capture](../src/movement/schedule.rs) saves awards and safe checkpoints throughout play. The [passage projection](../src/portal.rs) withholds an unfinished house, gate or bear reveal until control returns. A forced garden return discards the unfinished reveal too. An interrupted first viewing restarts from the relevant trigger. A save contains no timeline cursor or recording. Existing R6 flags remain authoritative because a saved early reveal cannot be distinguished from an ordinary finish.

The pause menu offers **Szene überspringen** only on a completed chapter for the active profile. Continue stays first. Confirmation checks the profile again and requires the world to be available. The skip runs the remaining fixed story steps with neutral input, including companion updates, without polling audio or writing intermediate saves. It reaches the same tick, pose, flags and rewards as ordinary viewing.

[Storybook](../src/storybook.rs) provides a read-only entry for future readers. Obtain a chapter through `Profiles::chapter`, then call `open` to create a detached stage. Sample `camera` and `caption`, advance once per tick while playing and stop when `advance` returns false. `skip` finishes the stage. Reopening constructs a new one. It has no reference to the live journey or save writer. No illustrated book, menu for selecting chapters or new family narration is included.
