//! Physical inputs are translated at the edge. Array order is part of V3.
use crate::actions::Action::{self, *};
use bevy::prelude::{GamepadButton, KeyCode};
use serde::{Deserialize, Serialize};

macro_rules! inputs {
    ($name:ident, $code:ident, $($id:ident => $physical:ident, $label:literal),+) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,Serialize,Deserialize)]
        pub(crate) enum $name { $($id),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$id),+];
            pub fn code(self)->$code {match self {$(Self::$id => $code::$physical),+}}
            pub fn label(self)->&'static str { match self {$(Self::$id => $label),+}}
        }
    }
}

inputs!(Key, KeyCode, A => KeyA, "A",
B => KeyB, "B",
C => KeyC, "C",
D => KeyD, "D",
E => KeyE, "E",
F => KeyF, "F",
G => KeyG, "G",
H => KeyH, "H",
I => KeyI, "I",
J => KeyJ, "J",
K => KeyK, "K",
L => KeyL, "L",
M => KeyM, "M",
N => KeyN, "N",
O => KeyO, "O",
P => KeyP, "P",
Q => KeyQ, "Q",
R => KeyR, "R",
S => KeyS, "S",
T => KeyT, "T",
U => KeyU, "U",
V => KeyV, "V",
W => KeyW, "W",
X => KeyX, "X",
Y => KeyY, "Y",
Z => KeyZ, "Z", Space => Space, "Leertaste", F5 => F5, "F5");
inputs!(Pad, GamepadButton, Cross=>South,"Kreuz", Triangle=>North,"Dreieck",
 Square=>West,"Quadrat",Circle=>East,"Kreis", L1=>LeftTrigger,"L1", R1=>RightTrigger,"R1", OptionsButton=>Start,"Options", R3=>RightThumb,"R3");

pub(crate) const MOTION: [Action; 4] = [Forward, Left, Backward, Right];
pub(crate) const KEYS: [Action; 12] = [
    Jump, Use, Place, Stomp, Previous, Next, Pause, Restart, Forward, Left, Backward, Right,
];
pub(crate) const BUTTONS: [Action; 8] = [Jump, Use, Place, Stomp, Previous, Next, Pause, Center];

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Jump => "Springen / Schweben",
            Use => "Benutzen / Kuscheln",
            Place => "Ablegen / Zaubern",
            Stomp => "Stampfen",
            Previous => "Zurückblättern",
            Next => "Weiterblättern",
            Pause => "Pause",
            Forward => "Vorwärts",
            Left => "Nach links",
            Backward => "Rückwärts",
            Right => "Nach rechts",
            Restart => "Neu starten",
            Center => "Kamera zentrieren",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Bindings {
    pub keys: [Key; KEYS.len()],
    pub pad: [Pad; BUTTONS.len()],
}
impl Default for Bindings {
    fn default() -> Self {
        use Key::*;
        Self {
            keys: [Space, E, F, C, Q, R, P, F5, W, A, S, D],
            pad: [
                Pad::Cross,
                Pad::Triangle,
                Pad::Square,
                Pad::Circle,
                Pad::L1,
                Pad::R1,
                Pad::OptionsButton,
                Pad::R3,
            ],
        }
    }
}
impl Bindings {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
    pub fn valid(&self) -> bool {
        fn unique<T: PartialEq>(xs: &[T]) -> bool {
            xs.iter().enumerate().all(|(i, x)| !xs[..i].contains(x))
        }
        unique(&self.keys) && unique(&self.pad)
    }
    pub fn key(self, a: Action) -> Key {
        self.keys[index(&KEYS, a)]
    }
    pub fn button(self, a: Action) -> Pad {
        self.pad[index(&BUTTONS, a)]
    }
    pub fn movement(self) -> String {
        MOTION.map(|a| self.key(a).label()).join(" ")
    }
}
pub(crate) fn index(actions: &[Action], a: Action) -> usize {
    actions
        .iter()
        .position(|&x| x == a)
        .expect("action supported by this device")
}
