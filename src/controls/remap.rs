//! Gameplay remaps never change the menu buttons needed to undo them.
use super::{Buttons, Menu};
use crate::{
    Profiles,
    actions::Action,
    bindings::{BUTTONS, Bindings, KEYS, Key, Pad, index},
};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Layer {
    #[default]
    Pick,
    Keyboard,
    Movement,
    Pad,
}

#[derive(Clone, Copy, Default)]
enum State {
    #[default]
    Browse,
    Capture(Action),
    Confirm(Bindings, Option<Action>),
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Editor {
    layer: Layer,
    state: State,
    return_to: usize,
}

impl Editor {
    fn actions(self) -> &'static [Action] {
        match self.layer {
            Layer::Pick => &[],
            Layer::Keyboard => &KEYS[..8],
            Layer::Movement => &KEYS[8..],
            Layer::Pad => &BUTTONS,
        }
    }
    pub fn title(self) -> &'static str {
        match self.layer {
            Layer::Pick => "Tastenbelegung",
            Layer::Keyboard => "Tastatur",
            Layer::Movement => "Laufen",
            Layer::Pad => "Controller",
        }
    }
    pub fn capturing(self) -> bool {
        matches!(self.state, State::Capture(_))
    }
    pub fn hint(self) -> String {
        match self.state {
            State::Capture(a) if self.layer == Layer::Pad => format!(
                "{} · Taste drücken\nAbbrechen mit Share oder Esc",
                a.label()
            ),
            State::Capture(a) => {
                format!("{} · A–Z, Leertaste oder F5\nAbbrechen mit Esc", a.label())
            }
            State::Confirm(_, Some(other)) => format!("Belegt für „{}“. Tauschen?", other.label()),
            State::Confirm(_, None) => if self.layer == Layer::Pad {
                "Alle Controller-Tasten zurücksetzen?"
            } else {
                "Alle Tastaturtasten zurücksetzen?"
            }
            .into(),
            State::Browse if self.layer == Layer::Pick => "Die Menütasten bleiben gleich.".into(),
            State::Browse => "Wähle eine Aktion aus.".into(),
        }
    }
    pub fn icon(self, i: usize, map: Bindings) -> Option<Pad> {
        (matches!(self.state, State::Browse) && self.layer == Layer::Pad)
            .then(|| map.pad.get(i).copied())
            .flatten()
    }
    pub fn rows(self, map: Bindings) -> Vec<String> {
        match self.state {
            State::Capture(_) => vec!["Abbrechen".into()],
            State::Confirm(_, conflict) => vec![
                "Abbrechen".into(),
                if conflict.is_some() {
                    "Tauschen"
                } else {
                    "Zurücksetzen"
                }
                .into(),
            ],
            State::Browse if self.layer == Layer::Pick => vec![
                "Tastatur".into(),
                "Laufen mit Tasten".into(),
                "Controller".into(),
                "Zurück".into(),
            ],
            State::Browse => {
                let mut rows: Vec<_> = self
                    .actions()
                    .iter()
                    .map(|&a| {
                        let name = if self.layer == Layer::Pad {
                            map.button(a).label()
                        } else {
                            map.key(a).label()
                        };
                        format!("{}    {name}", a.label())
                    })
                    .collect();
                rows.extend(["Standard wiederherstellen".into(), "Zurück".into()]);
                rows
            }
        }
    }
    fn capture(
        self,
        a: Action,
        keys: &ButtonInput<KeyCode>,
        pad: Option<&Gamepad>,
        mut map: Bindings,
    ) -> Option<(Bindings, Option<Action>)> {
        let conflict = if self.layer == Layer::Pad {
            let pad = pad?;
            let key = *Pad::ALL.iter().find(|k| pad.just_pressed(k.code()))?;
            assign(&mut map.pad, &BUTTONS, a, key)
        } else {
            let key = *Key::ALL.iter().find(|k| keys.just_pressed(k.code()))?;
            assign(&mut map.keys, &KEYS, a, key)
        };
        Some((map, conflict))
    }
}
fn assign<T: Copy + Eq>(values: &mut [T], actions: &[Action], a: Action, key: T) -> Option<Action> {
    let i = index(actions, a);
    if let Some(j) = values.iter().position(|&v| v == key) {
        values.swap(i, j);
        (i != j).then_some(actions[j])
    } else {
        values[i] = key;
        None
    }
}

impl Menu {
    pub(super) fn edit(
        &mut self,
        profiles: &mut Profiles,
        b: Buttons,
        nav: bool,
        keys: &ButtonInput<KeyCode>,
        pad: Option<&Gamepad>,
        clicked: bool,
    ) {
        let Some(mut editor) = self.editor else {
            return;
        };
        let slot = profiles.active;
        let old = profiles.prefs().bindings;
        let mut next = old;
        let back = b.back || b.pause;
        match editor.state {
            State::Capture(a) => {
                if !clicked
                    && !keys.just_pressed(KeyCode::Escape)
                    && !pad.is_some_and(|p| p.just_pressed(GamepadButton::Select))
                {
                    let Some((map, conflict)) = editor.capture(a, keys, pad, old) else {
                        return;
                    };
                    if conflict.is_some() {
                        editor.state = State::Confirm(map, conflict);
                        self.editor = Some(editor);
                        return;
                    }
                    next = map;
                }
                editor.state = State::Browse;
                self.cursor = editor.return_to;
            }
            _ if nav && !back => {
                let n = self.entries(profiles).len();
                self.cursor = (self.cursor + if b.axis.y > 0. { 1 } else { n - 1 }) % n;
            }
            _ if !back && !b.confirm => return,
            State::Confirm(map, _) => {
                if !back && self.cursor == 1 {
                    next = map;
                }
                editor.state = State::Browse;
                self.cursor = editor.return_to;
            }
            State::Browse if editor.layer == Layer::Pick => {
                if back || self.cursor >= 3 {
                    self.editor = None;
                    self.cursor = 10;
                    return;
                }
                editor.layer = [Layer::Keyboard, Layer::Movement, Layer::Pad][self.cursor];
                self.cursor = 0;
            }
            State::Browse => {
                let actions = editor.actions();
                if back || self.cursor > actions.len() {
                    self.cursor = match editor.layer {
                        Layer::Movement => 1,
                        Layer::Pad => 2,
                        _ => 0,
                    };
                    editor.layer = Layer::Pick;
                } else {
                    editor.return_to = self.cursor;
                    editor.state = if let Some(&a) = actions.get(self.cursor) {
                        State::Capture(a)
                    } else {
                        let mut map = old;
                        if editor.layer == Layer::Pad {
                            map.pad = Bindings::default().pad;
                        } else {
                            map.keys = Bindings::default().keys;
                        }
                        State::Confirm(map, None)
                    };
                    self.cursor = 0;
                }
            }
        }
        self.editor = Some(editor);
        if next != old {
            profiles.preferences[slot].bindings = next;
            profiles.save();
        }
    }
}
