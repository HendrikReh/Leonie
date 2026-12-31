# Content and the Heartstone

The [shared Heartstone](../content/shared/heartstone.ron) and [garden](../content/home/garden.ron) form the first pair of schema 1 packages. Run `just check-content` from the checkout. Run `just verify-local` before shipping to check the rest of the game, including complete character rigs, audio decoding and replay compatibility. The package checks contribute to Leonie-24l.14.

## What an edit means

Rust owns the story transitions. RON supplies tuning and declares what the two packages require. `Book::parse` deserializes both files, resolves the named target, line and ability, validates the mandatory story chain, then publishes one immutable book. An unsupported embedded package stops the game before it opens a profile. Normal builds embed the files at compile time. Asset verification reads the local GLBs and Ogg headers during checks and development reloads. Changing the art itself still requires the regular asset workflow.

| Contract | Reason |
| --- | --- |
| The hero and Ina have named joints and ordered animation lists. The garden binds to Apfelholz. | The animation graph selects clips by index. A list containing the right names in the wrong order would play the wrong animation. |
| ReturnAt resolves through the Blender export and must have floor support and clearance. Camera changes stay within two metres of the exported vector. | Renaming a spawn or moving it inside a solid fails validation. |
| Fips unlocks the arch. Landing precedes bloom, Luna, moving in, the gate and the clearing. | The route checks the fixed mandatory transitions by ID, independently of array order. Optional discoveries and other Lumies stay optional. The landing, hug and return choreography remains in Rust. |
| BubbleWave holds German display text and refers to its existing voice. | Copy changes preserve the ID. Keep the recorded line and voice catalogue in sync for a release. Local previews change the display only. |

Content schema numbers never enter [profile records](profiles.md). The seven garden discoveries retain bit positions 0 through 6 in the order Flowers, Spring, Bubbles, Door, Hats, Roots and Picnic. Fips, Blubbi and Knoepfchen keep bits 0, 1 and 2. A new ID requires a typed definition, a validator and coverage. Never reuse a retired ID. Add an explicit old-to-current mapping and a migration fixture if one is retired. There are no retired content IDs in this slice.

## One wave

At 100 Hz, pressing emits a tap. Holding through tick 65 emits one charged wave. The charge sound starts 62 ticks before that second emission. A hug can also charge within its 160 ticks. A charged building blast uses a separate 1.9 m radius. The authored discovery cooldown is 290 ticks. The seven saved reward bits prevent repeat credit.

A pulse captures origin, start, mode and duration. Ring, materials, blossom movement, audio and target arrival use that cast. A full-radius wave travels for 155 ticks. Half radius schedules a hit at tick 77 by truncation. Padded targets never schedule beyond tick 155.

| Reaction | Boundary at tap / charge | Visibility and special behavior |
| --- | --- | --- |
| Fips bubble and garden wonders | Inclusive 3 m / 5.5 m | The tree, shed and hedge block sight. Fips wins a tie with the ranked wonder. |
| Heart Tree | Inclusive 3 m / 5.5 m | No sight check. The nest bud gets first refusal. A hug opens the gate. |
| Giant flowers | Strictly inside 3.4 m / 5.9 m | Includes 0.4 m padding. Each blossom reacts on arrival. |
| Mossback | Strictly inside 3 m / 5.5 m | Distance to the footprint. A sigh is independent of flower rewards. |

The owl, picnic, story sequences and progression writes remain explicit. This keeps local exceptions visible while common targeting and presentation share the same definitions.

## Local inspection

Run `just dev-content-local` to build the separate `content-dev` feature with a copy of the synthetic Test profile. It uses the restricted test roots, disables family voice lookup and does not run the graphical route driver. On a Mac keyboard the function keys may require Fn.

- **F8** prints the location, tick, goal, input device, scratch slot, save notice flag, progress, hint, camera, charge, active wave, model, asset availability and narrative state to the terminal.
- **F9** reads both files and checks them together. During a press or hug the request waits for release or completion. A failed edit reports its package and ID and leaves the last good book and game state in use. Resume reapplies that book. Existing pulses retain their timing.
- To try it, change the BubbleWave prompt and the camera height from 5.05 to 5.20. Reload, then temporarily change ReturnAt to Lost and reload again. The camera and text should keep the last valid values. Restore the files before building.

The regular executable has no reload keys or content watcher. Broader debug controls stay with Leonie-24l.15.

## Expansion decision

The [test-only growth fixture](../src/content/growth.rs) uses a typed reaction on Bevy entities. A flower can grow immediately, a vine needs one fragment and a bridge needs two and a full charge. Another component can sway repeatedly on its own or alongside permanent growth. The test checks reach, early use, rewards and repeat visits to the same objects.

This supports using the same activation boundary, pulse, shape and reaction rules for **Leonie-h4x.4** after R6 acceptance and its existing prerequisites. Use separate typed growth and traversal components, with stable object IDs and saved milestones for permanent changes. Fragment awards, kindness, teaching, actual traversal and persistence on return remain campaign work in Leonie-h4x.2–4. R6 adds no Emerald unlock, location or save field.
