# Interaction decisions

The fixed step, voice hints and on-screen controls share `Journey::available`. It resolves context before device labels. Tips can hide explanations without removing mouse buttons. Story scenes and travel suppress ordinary interactions. The primary target uses `Interaction` and the existing round restrictions. A chosen game, a door or carried brick can take priority over a nearby toy. A reachable toy wins over a nearby chest. In the sand only the toy at the marker wins over digging. When several toys are reachable the spoken hint stays “Kuscheltier wechseln”.

The secondary control can put down a friend, set a brick, tidy the chest or cast. The cycle buttons turn a carried part, browse chest items, change the sand tool, choose a friend or select a game. Cycling can change the target before confirmation in the same tick. The stomp rule is shared by the fixed step, controller back-button handling and mouse bar.

The headless device checks in [parity.rs](../src/scenario/parity.rs) feed keyboard, gamepad and mouse button adapters through input collection and the production fixed schedule. They cover play before and after awakening with tips on and off. The rendered routes remain separate.

## Bindings and recovery

The [binding table](../src/bindings.rs) maps each action to the same physical control for the input adapter, the editor, keyboard tips and controller pictures. Press and hold travel together. The eight gameplay buttons on the controller can be swapped, including Options and R3. R3 uses a text badge. Keyboard movement and action keys can use A–Z, Space or F5. Menu navigation, Escape, arrow alternatives, stick axes, the D-pad and mouse gestures remain fixed. The game has no controller wheel or journal yet. Leonie-24l.3 owns those future bindings.

The editor is a subpage of settings, including during pause. It offers cancellation first for a conflict or reset. No partial change is saved. The reset affects one device for one profile. See [profile compatibility](profiles.md) before switching builds. Automatic mode follows input activity. An explicit device governs gameplay while all devices can navigate menus. Losing the active pad during play pauses, clears the action latch and jump queue and falls back to keyboard. Reconnecting preserves the chosen device and map. Resuming requires a menu action.

## Character control

[Actor](../src/intent.rs) identifies Leonie and Ina independently of their render rigs. Input collection excludes a pad assigned to Ina from Leonie's controls. The fixed latch consumes each actor's pending input once per tick. Unassigned Ina follows the original AI. A tagged gamepad can steer awake Ina in the [handoff fixture](../src/scenario/handoff.rs). Solo play never sets that tag. Before awakening she remains a toy.

Leonie keeps the camera and campaign. Ina's movement uses screen-relative steering, her existing step speed and terrain constraints. The free-steering target stays within four metres of Leonie. Beyond 4.5 metres automatic following takes priority. The existing recovery rule brings Ina directly back for gaps over ten metres. Scripted positions, rides and rounds retain control. Removing the assigned controller clears input and returns Ina to the AI. Her buttons never pause, trigger campaign actions or steer the camera. Joining from the game, shared camera framing for two players and further companion actions remain in Leonie-d9o.9 and Leonie-d9o.4.

Run `just test-scenarios` for the headless checks, `just test-remap` for the offscreen German swap flow and `just test-stomp` for the twelve rendered playground cases. The scripts use synthetic input. Leonie-1od.2 owns hands-on USB and Bluetooth checks.
