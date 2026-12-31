use crate::actions::Action;
use crate::actions::{Available, Cycle, Secondary};
use crate::bindings::{Bindings, Pad};
use crate::{
    Journey, Menu, Profiles,
    bricks::{Choice, STOMP, cards::CARDS, show::Pictures as Cards},
    controls::{Click, Page},
    games::{Phase, Sport},
    movement::{Goal, Interaction},
    play::Toy,
    playground::{
        Play,
        sand::{MOULDS, TREASURES},
    },
    settings::Device,
    voice::Line,
};
use ButtonPic::*;
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};
use std::collections::HashMap;

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
enum ButtonPic {
    Button(Pad),
    Stick,
    Dpad,
}
impl Bindings {
    fn pic(self, a: Action) -> ButtonPic {
        if a == Action::Forward {
            Stick
        } else {
            Button(self.button(a))
        }
    }
}

#[derive(Resource)]
struct Pictures(HashMap<ButtonPic, Handle<Image>>);

/// A hug, hide and seek, tag: what Ina can be asked for
#[derive(Resource)]
struct Pastimes([Handle<Image>; 3]);

fn pastime(sport: Option<Sport>) -> (usize, &'static str) {
    match sport {
        None => (0, "Kuscheln"),
        Some(Sport::Hide) => (1, "Verstecken"),
        Some(Sport::Tag) => (2, "Fangen"),
    }
}

fn icon_image(images: &mut Assets<Image>, bytes: &[u8]) -> Handle<Image> {
    let image = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("valid embedded icon");
    images.add(image)
}

fn load_pictures(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Embed the artwork in the executable so it also works outside the project folder.
    let files: [(ButtonPic, &[u8]); 9] = [
        (
            Button(Pad::Cross),
            include_bytes!("../assets/controls/cross.png"),
        ),
        (
            Button(Pad::Circle),
            include_bytes!("../assets/controls/circle.png"),
        ),
        (
            Button(Pad::Triangle),
            include_bytes!("../assets/controls/triangle.png"),
        ),
        (
            Button(Pad::Square),
            include_bytes!("../assets/controls/square.png"),
        ),
        (Stick, include_bytes!("../assets/controls/stick.png")),
        (Dpad, include_bytes!("../assets/controls/dpad.png")),
        (
            Button(Pad::OptionsButton),
            include_bytes!("../assets/controls/options.png"),
        ),
        (Button(Pad::L1), include_bytes!("../assets/controls/l1.png")),
        (Button(Pad::R1), include_bytes!("../assets/controls/r1.png")),
    ];
    let pictures = files
        .into_iter()
        .map(|(key, data)| (key, icon_image(&mut images, data)))
        .collect();
    commands.insert_resource(Pictures(pictures));
    let pastimes: [&[u8]; 3] = [
        include_bytes!("../assets/spiele/kuscheln.png"),
        include_bytes!("../assets/spiele/verstecken.png"),
        include_bytes!("../assets/spiele/fangen.png"),
    ];
    let pastimes = pastimes.map(|bytes| icon_image(&mut images, bytes));
    commands.insert_resource(Pastimes(pastimes));
    commands.spawn((
        ToyMarker,
        ImageNode::new(icon_image(
            &mut images,
            include_bytes!("../assets/toy-marker.png"),
        )),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            ..default()
        },
        GlobalZIndex(1),
    ));
}

impl Pictures {
    fn show(&self, parent: &mut ChildSpawnerCommands, button: ButtonPic, size: f32) {
        if button == Button(Pad::R3) {
            parent.spawn((
                Text::new("R3"),
                TextFont::from_font_size(size * 0.55),
                TextColor(ROSE),
                BackgroundColor(CREAM),
            ));
            return;
        }
        parent.spawn((
            ImageNode::new(self.0[&button].clone()),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.,
                ..default()
            },
        ));
    }
    fn row(
        &self,
        parent: &mut ChildSpawnerCommands,
        face: &Typeface,
        items: &[(ButtonPic, &str)],
        colour: Color,
    ) {
        parent.spawn(prompt_row()).with_children(|row| {
            for &(button, description) in items {
                self.show(row, button, 29.);
                if !description.is_empty() {
                    row.spawn((
                        face.label(description, 16., colour),
                        Node {
                            margin: UiRect::right(px(6)),
                            ..default()
                        },
                    ));
                }
            }
        });
    }
}
fn prompt_row() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(7),
        ..default()
    }
}

pub struct Interface;
impl Plugin for Interface {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_typeface, load_pictures))
            .add_systems(Update, display)
            .add_systems(
                PostUpdate,
                position_marker
                    .after(TransformSystems::Propagate)
                    .before(bevy::ui::UiSystems::Layout),
            );
    }
}
#[derive(Component)]
pub(crate) struct ToyTop(pub Toy);

#[derive(Component)]
struct ToyMarker;

// Project a single marker above the pile so even toys in the back row stay selectable
// by sight. Its size is independent of each plush toy's model scale and the camera zoom.
fn position_marker(
    game: Res<Journey>,
    menu: Res<Menu>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    toys: Query<(&ToyTop, &GlobalTransform)>,
    mut marker: Single<&mut Node, With<ToyMarker>>,
) {
    let (camera, view) = *camera;
    let point = match (menu.page, game.interaction()) {
        (Page::Playing, Some(Interaction::Pickup(id))) => toys
            .iter()
            .find(|(top, _)| top.0 == id)
            .and_then(|(_, t)| camera.world_to_viewport(view, t.translation()).ok()),
        _ => None,
    };
    let Some(point) = point else {
        marker.display = Display::None;
        return;
    };
    // One slow pulse every 1.4 seconds. The tip stays just above the selected toy.
    let pulse = (std::f32::consts::TAU * (game.tick % 140) as f32 / 140.).sin();
    let size = 58. + 6. * pulse;
    marker.display = Display::Flex;
    marker.width = px(size);
    marker.height = px(size);
    marker.left = px(point.x - size * 0.5);
    marker.top = px((point.y - size - 4. - 3. * pulse).max(0.));
}

#[derive(Component)]
struct Overlay;

#[derive(PartialEq)]
struct Layout {
    notice: Option<&'static str>,
    scene: bool,
    page: Page,
    cursor: usize,
    pad: bool,
    mouse: bool,
    tips: bool,
    text: bool,
    mouse_actions: Vec<(Click, &'static str)>,
    count: usize,
    lumies: u32,
    title: String,
    hint: String,
    icon: Option<ButtonPic>,
    controls: Vec<(ButtonPic, &'static str)>,
    keyboard: String,
    bindings: Bindings,
    rows: Vec<String>,
    /// The picture card in the corner and whether it has its star
    card: Option<(usize, bool)>,
    /// A picture has just been finished.
    done: Option<&'static str>,
    /// The pictures beside Ina and the chosen one
    picks: Option<(&'static [Option<Sport>], usize)>,
}

const INK: Color = Color::srgb(0.16, 0.10, 0.30);
const PLUM: Color = Color::srgb(0.36, 0.16, 0.51);
const CREAM: Color = Color::srgb(1., 0.97, 0.91);
const ROSE: Color = Color::srgb(0.76, 0.12, 0.36);

#[derive(Resource)]
pub(crate) struct Typeface(pub Handle<Font>);

// The built-in subset omits umlauts. Use a locally installed macOS font.
fn load_typeface(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = [
        "Arial Rounded Bold.ttf",
        "Trebuchet MS Bold.ttf",
        "Arial.ttf",
    ]
    .iter()
    .find_map(|name| {
        std::fs::read(std::path::Path::new("/System/Library/Fonts/Supplemental").join(name)).ok()
    })
    .map(|data| fonts.add(Font::from_bytes(data)))
    .unwrap_or_default();
    commands.insert_resource(Typeface(font));
}

impl Typeface {
    fn label(&self, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
        (
            Text::new(s),
            TextFont::from_font_size(size).with_font(self.0.clone()),
            TextColor(color),
        )
    }
}
fn panel() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(22)),
        padding: UiRect::axes(px(22), px(13)),
        ..default()
    }
}

/// What Leonie can do with the parts and the chest right now
fn building(game: &Journey, choice: Option<Interaction>) -> Option<String> {
    let bricks = &game.bricks;
    Some(match choice {
        Some(Interaction::Set) if bricks.on_top() => Line::Stack.text().into(),
        Some(Interaction::Set) => "Hinstellen".into(),
        Some(Interaction::Stow) => "Zurück in die Truhe".into(),
        Some(Interaction::Lift(_)) => "Baustein nehmen".into(),
        Some(Interaction::Chest) => match bricks.choice {
            Choice::Part(kind) => {
                format!("{} nehmen (noch {})", kind.label(), bricks.left(kind))
            }
            Choice::Card(k) if bricks.card == Some(k) => "Bildkarte weglegen".into(),
            Choice::Card(k) => format!("Bildkarte „{}“ nachbauen", CARDS[k].name),
        },
        _ => return None,
    })
}
/// What the button does on the playground
fn verb(game: &Journey, toy: Play) -> String {
    match toy {
        Play::Swing(_) => "Auf die Schaukel setzen",
        Play::Ladder { up: true } => "Die Leiter hochklettern",
        Play::Ladder { up: false } => "Die Leiter runterklettern",
        Play::Net { up: true } => "Das Netz hochklettern",
        Play::Net { up: false } => "Das Netz runterklettern",
        Play::Rails { .. } => "Hangeln",
        Play::Pole => "Die Stange runterrutschen",
        Play::Chute => "Rutschen",
        Play::Bake => {
            let mould = MOULDS[game.playground.sand.tool.max(1) - 1];
            return format!("{mould} backen");
        }
        Play::Adorn => "Kuchen schmücken",
        Play::Dig => "Graben",
        Play::Hide => "Schätze wieder verstecken",
    }
    .into()
}
/// Short words for the buttons of the mouse
fn short(toy: Play) -> &'static str {
    match toy {
        Play::Swing(_) => "Schaukeln",
        Play::Ladder { up: true } | Play::Net { up: true } => "Hoch",
        Play::Ladder { up: false } | Play::Net { up: false } => "Runter",
        Play::Rails { .. } => "Hangeln",
        Play::Pole => "Runterrutschen",
        Play::Chute => "Rutschen",
        Play::Bake => "Backen",
        Play::Adorn => "Schmücken",
        Play::Dig => "Graben",
        Play::Hide => "Verstecken",
    }
}
/// The line at the bottom while something of the playground is in use
fn playing(
    game: &Journey,
    device: Device,
    map: Bindings,
    choice: Option<Interaction>,
) -> Option<(Option<ButtonPic>, String)> {
    if !game.at_playground() || game.scene().is_some() || game.goal == Goal::Hug {
        return None;
    }
    let key = |a| map.key(a).label();
    let sand = &game.playground.sand;
    if let Some((i, tick)) = sand.treasure
        && game.tick < tick + 330
    {
        let found = TREASURES[i];
        return Some((
            None,
            if sand.full() && game.tick > tick + 210 {
                "Alle Schätze sind gefunden!".into()
            } else {
                format!("Gefunden: {found}!")
            },
        ));
    }
    let press = |verb: String| match device {
        Device::Controller => (Some(map.pic(Action::Use)), verb),
        Device::Mouse => (None, verb),
        _ => (None, format!("[ {} ]   {verb}", key(Action::Use))),
    };
    if let Some(ride) = game.play_ride() {
        let pad = device == Device::Controller;
        let mouse = device == Device::Mouse;
        return Some(match ride.kind {
            Play::Swing(_) if ride.auto => (None, "Gleich steht die Schaukel still.".into()),
            Play::Swing(_) if pad => (
                Some(map.pic(Action::Forward)),
                "Hin und her drücken und Schwung holen".into(),
            ),
            Play::Swing(_) if mouse => (None, "Zieh die Maus hin und her und hol Schwung.".into()),
            Play::Swing(_) => (
                None,
                format!(
                    "Mit {} und {} Schwung holen",
                    key(Action::Left),
                    key(Action::Right)
                ),
            ),
            Play::Ladder { .. } | Play::Net { .. } if pad => {
                (Some(map.pic(Action::Forward)), Line::Climb.text().into())
            }
            Play::Ladder { .. } | Play::Net { .. } if mouse => {
                (None, "Zieh die Maus hoch oder runter.".into())
            }
            Play::Ladder { .. } | Play::Net { .. } => (
                None,
                format!(
                    "Mit {} und {} klettern",
                    key(Action::Forward),
                    key(Action::Backward)
                ),
            ),
            Play::Rails { .. } if pad => {
                (Some(map.pic(Action::Forward)), "Zur Seite hangeln".into())
            }
            Play::Rails { .. } if mouse => (None, "Zieh die Maus zur Seite.".into()),
            Play::Rails { .. } => (
                None,
                format!(
                    "Mit {} und {} hangeln",
                    key(Action::Left),
                    key(Action::Right)
                ),
            ),
            Play::Chute => (None, Line::Whee.text().into()),
            _ => (None, String::new()),
        });
    }
    if game.sand_full_hands()
        && let Some(toy) = game.friends.held
        && game.playground.sand.spot.is_some()
    {
        let text = format!("{} in den Sand setzen", toy.label());
        return Some(match device {
            Device::Controller => (Some(map.pic(Action::Place)), text),
            Device::Mouse => (None, text),
            _ => (None, format!("[ {} ]   {text}", key(Action::Place))),
        });
    }
    match choice {
        Some(Interaction::Play(toy)) => Some(press(verb(game, toy))),
        _ => None,
    }
}
/// Whether a stomp or a big wave would knock something down here
fn near_tower(game: &Journey) -> bool {
    !game.outside()
        && game.bricks.tower(
            game.player.feet,
            if game.player.grounded {
                game.content.stone.blast
            } else {
                STOMP
            },
        )
}

/// This label must remain meaningful even when narration is suppressed.
fn action_label(game: &Journey, action: Interaction) -> &'static str {
    match action {
        Interaction::Door(d) => d.label(game.home.open(d)),
        Interaction::Tub if game.in_foam() => "Heraus",
        Interaction::Tub => "Hinein",
        Interaction::Sit(_) => "Hinsetzen",
        Interaction::Flush(_) => "Spülen",
        Interaction::Hands(_) if game.staying().is_some() => "Fertig",
        Interaction::Hands(_) => "Waschen",
        Interaction::Shower if game.wash.rain.is_some() => "Abstellen",
        Interaction::Shower => "Duschen",
        Interaction::Chest if game.bricks.next().is_none() => "Bildkarte",
        Interaction::Chest | Interaction::Lift(_) => "Nehmen",
        Interaction::Stow => "In die Truhe",
        Interaction::Set => "Hinstellen",
        Interaction::Pickup(_) => "Hochheben",
        Interaction::Hug => "Kuscheln",
        Interaction::Invite(sport) => pastime(Some(sport)).1,
        Interaction::Leave => "Garten",
        Interaction::Return => "Zimmer",
        Interaction::Inspect => "Berühren",
        Interaction::BackGarden => "Garten",
        Interaction::Wind => "Hinauf",
        Interaction::Investigate => "Ina schicken",
        Interaction::Down => "Runter",
        Interaction::Up => "Hoch",
        Interaction::Slide => "Rutschen",
        Interaction::Play(toy) => short(toy),
    }
}

pub(crate) fn mouse_actions(game: &Journey, actions: &Available) -> Vec<(Click, &'static str)> {
    let ride = actions.ride;
    let mut buttons = Vec::new();
    if actions.jump {
        buttons.push((
            Click::Do(Action::Jump),
            match ride {
                Some(Play::Swing(_)) => "Abspringen",
                Some(_) => "Loslassen",
                None => "Springen",
            },
        ));
    }
    if actions.stomp {
        buttons.push((Click::Do(Action::Stomp), "Stampfen"));
    }
    let choice = actions.primary;
    if let Some(cycle) = actions.cycle {
        let turn = cycle == Cycle::Turn;
        buttons.push((
            Click::Do(Action::Previous),
            if turn { "< Drehen" } else { "<" },
        ));
        buttons.push((Click::Do(Action::Next), if turn { "Drehen >" } else { ">" }));
    }
    if let Some(action) = choice {
        buttons.push((Click::Do(Action::Use), action_label(game, action)));
    } else if actions.climbing {
        buttons.push((Click::Do(Action::Use), "Weiterklettern"));
    } else if matches!(ride, Some(Play::Swing(_))) {
        buttons.push((Click::Do(Action::Use), "Absteigen"));
    }
    if let Some(place) = actions.secondary {
        let label = match place {
            Secondary::PutDown if game.inside() => "Zurücklegen",
            Secondary::PutDown => "Hinsetzen",
            Secondary::Set => "Hinstellen",
            Secondary::Tidy => "Aufräumen halten",
            Secondary::Cast => "Zaubern",
        };
        buttons.push((Click::Do(Action::Place), label));
    }
    buttons.push((Click::Do(Action::Pause), "Pause"));
    buttons
}

fn mouse_bar(ui: &mut ChildSpawnerCommands, face: &Typeface, actions: &[(Click, &str)]) {
    ui.spawn(Node {
        position_type: PositionType::Absolute,
        bottom: px(14),
        ..prompt_row()
    })
    .with_children(|bar| {
        for &(target, text) in actions {
            bar.spawn((
                target,
                Node {
                    padding: UiRect::axes(px(18), px(12)),
                    ..panel()
                },
                BackgroundColor(if target == Click::Do(Action::Use) {
                    ROSE
                } else {
                    PLUM
                }),
                children![face.label(text, 18., CREAM)],
            ));
        }
    });
}

/// What the round is about, at the top of the picture
fn round_title(game: &Journey) -> Option<String> {
    let round = game.games.round.as_ref()?;
    let ina = |line: Line| format!("Ina: „{}“", game.content.text(line));
    let words = match (round.sport, round.leads, round.phase) {
        (_, _, Phase::Tell) => return Some(ina(Line::HideToday)),
        (Sport::Hide, true, Phase::Count) => return Some(ina(Line::HideInvite)),
        // Her riddle stays there to read until she is found.
        (Sport::Hide, true, Phase::Hunt) if let Some(line) = game.riddle() => {
            return Some(ina(line));
        }
        (Sport::Hide, false, Phase::Hunt) => "Pst! Ina sucht dich.",
        (Sport::Hide, true, Phase::End) => "Du hast Ina gefunden!",
        (Sport::Hide, false, Phase::End) => "Ina hat dich gefunden!",
        (Sport::Tag, true, Phase::End) => "Du hast Ina gefangen!",
        (Sport::Tag, false, Phase::End) if round.gave_up() => "Du bist schneller als Ina!",
        (Sport::Tag, false, Phase::End) => "Ina hat dich gefangen!",
        _ => game.task_line()?.text(),
    };
    Some(words.into())
}

/// Hug, hide and seek or tag: a row of pictures, so nobody has to read.
fn choices(
    ui: &mut ChildSpawnerCommands,
    face: &Typeface,
    pictures: &Pictures,
    pastimes: &Pastimes,
    (all, chosen): (&[Option<Sport>], usize),
    pad: bool,
    map: Bindings,
) {
    // At the top, because both friends stand below the middle.
    ui.spawn(Node {
        position_type: PositionType::Absolute,
        top: px(84),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(16),
        ..default()
    })
    .with_children(|row| {
        if pad {
            pictures.show(row, map.pic(Action::Previous), 44.);
        }
        for (i, &sport) in all.iter().enumerate() {
            let on = i == chosen;
            let (picture, name) = pastime(sport);
            let size = if on { 150. } else { 112. };
            row.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    padding: UiRect::new(px(8), px(8), px(8), px(6)),
                    border_radius: BorderRadius::all(px(24)),
                    ..panel()
                },
                BackgroundColor(if on { ROSE } else { CREAM.with_alpha(0.86) }),
                BoxShadow::new(
                    if on {
                        Color::srgba(1., 0.45, 0.72, 0.75)
                    } else {
                        INK.with_alpha(0.28)
                    },
                    px(0),
                    px(if on { 0. } else { 4. }),
                    px(0),
                    px(if on { 24. } else { 12. }),
                ),
            ))
            .with_children(|card| {
                card.spawn((
                    ImageNode::new(pastimes.0[picture].clone()),
                    Node {
                        width: px(size),
                        height: px(size),
                        border_radius: BorderRadius::all(px(17)),
                        ..default()
                    },
                ));
                let (size, colour) = if on { (21., CREAM) } else { (16., INK) };
                card.spawn(face.label(name, size, colour));
            });
        }
        if pad {
            pictures.show(row, map.pic(Action::Next), 44.);
        }
    });
}

/// The chosen picture stays in the corner while Leonie builds.
fn picture_card(
    ui: &mut ChildSpawnerCommands,
    face: &Typeface,
    cards: &Cards,
    k: usize,
    star: bool,
) {
    ui.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(84),
            right: px(22),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::new(px(9), px(9), px(9), px(8)),
            border_radius: BorderRadius::all(px(20)),
            ..panel()
        },
        BackgroundColor(if star {
            Color::srgb(1., 0.84, 0.42)
        } else {
            CREAM
        }),
        BoxShadow::new(INK.with_alpha(0.28), px(0), px(5), px(0), px(14)),
    ))
    .with_children(|card| {
        card.spawn((
            ImageNode::new(cards.0[k].clone()),
            Node {
                width: px(172),
                height: px(172),
                border_radius: BorderRadius::all(px(13)),
                ..default()
            },
        ));
        card.spawn(face.label(CARDS[k].name, 19., INK));
    });
}

/// The menu of the start screen, below the letters of the module title. All
/// sizes follow the height of the window like the letters do.
fn cover(ui: &mut ChildSpawnerCommands, face: &Typeface, pictures: &Pictures, layout: &Layout) {
    let night = Color::srgba(0.16, 0.07, 0.36, 0.74);
    let shadow = Color::srgba(0.07, 0.02, 0.18, 0.55);
    let text = |s: &str, size: f32, color: Color| {
        (
            Text::new(s),
            TextFont::from_font_size(FontSize::Vh(size)).with_font(face.0.clone()),
            TextColor(color),
        )
    };
    ui.spawn(Node {
        position_type: PositionType::Absolute,
        left: vw(crate::title::LEFT * 100.),
        top: vh((crate::title::TOP + crate::title::TALL) * 100. + 2.2),
        width: vh(63.8),
        max_width: vw(92),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: vh(1.25),
        ..default()
    })
    .with_children(|list| {
        list.spawn((
            text(&layout.hint, 3.1, CREAM),
            TextShadow {
                offset: Vec2::new(0., 2.),
                color: shadow,
            },
            Node {
                margin: UiRect::bottom(vh(0.9)),
                ..default()
            },
        ));
        for (i, s) in layout.rows.iter().enumerate() {
            let selected = i == layout.cursor;
            let first = i == 0;
            let mut row = list.spawn((
                Click::Row(i),
                Node {
                    width: vh(if selected { 48. } else { 44. }),
                    height: vh(if first { 8.2 } else { 6.2 }),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(vh(0.35)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(night),
                BorderColor::all(CREAM.with_alpha(if selected { 0.95 } else { 0.20 })),
                BoxShadow::new(
                    if selected {
                        Color::srgba(1., 0.45, 0.72, 0.60)
                    } else {
                        shadow
                    },
                    px(0),
                    vh(if selected { 0. } else { 0.5 }),
                    px(0),
                    vh(if selected { 3.2 } else { 1.6 }),
                ),
                children![(
                    text(s, if first { 3.5 } else { 2.7 }, CREAM),
                    TextShadow {
                        offset: Vec2::new(0., 1.5),
                        color: shadow,
                    },
                )],
            ));
            if selected {
                row.insert(BackgroundGradient::from(LinearGradient::new(
                    LinearGradient::TO_BOTTOM,
                    vec![
                        ColorStop::new(Color::srgb(0.98, 0.45, 0.66), percent(0)),
                        ColorStop::new(Color::srgb(0.80, 0.13, 0.42), percent(100)),
                    ],
                )));
            }
        }
        list.spawn((
            Node {
                margin: UiRect::top(vh(0.6)),
                padding: UiRect::axes(px(16), px(6)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(night.with_alpha(0.45)),
        ))
        .with_children(|help| {
            if layout.pad {
                pictures.row(
                    help,
                    face,
                    &[(Dpad, "Wählen"), (Button(Pad::Cross), "OK")],
                    CREAM,
                );
            } else {
                help.spawn(face.label(
                    if layout.mouse {
                        "Zum Auswählen klicken"
                    } else {
                        "Pfeiltasten   /   Enter"
                    },
                    15.,
                    CREAM,
                ));
            }
        });
    });
}

fn prompts(
    game: &Journey,
    available: &Available,
    picks: bool,
) -> &'static [(Action, &'static str)] {
    if picks {
        &[
            (Action::Previous, ""),
            (Action::Next, "Aussuchen"),
            (Action::Jump, "Springen"),
        ]
    } else if game.led().is_some() {
        &[(Action::Pause, "Pause")]
    } else if game.in_round() && game.player.grounded && game.riding().is_none() {
        &[
            (Action::Forward, "Laufen"),
            (Action::Jump, "Springen"),
            (Action::Pause, "Pause"),
        ]
    } else if game.in_tunnel() {
        &[(Action::Forward, "Fliegen"), (Action::Pause, "Pause")]
    } else if game.passage.start().is_some() {
        &[(Action::Pause, "Pause")]
    } else if available.cycle == Some(Cycle::Turn) {
        if available.secondary == Some(Secondary::Set) {
            &[
                (Action::Previous, ""),
                (Action::Next, "Drehen"),
                (Action::Place, "Hinstellen"),
            ]
        } else {
            &[
                (Action::Previous, ""),
                (Action::Next, "Drehen"),
                (Action::Jump, "Springen"),
            ]
        }
    } else if available.primary == Some(Interaction::Chest) {
        if available.secondary == Some(Secondary::Tidy) {
            &[
                (Action::Previous, ""),
                (Action::Next, "Aussuchen"),
                (Action::Place, "Halten: Aufräumen"),
            ]
        } else {
            &[(Action::Previous, ""), (Action::Next, "Aussuchen")]
        }
    } else if available.secondary == Some(Secondary::Tidy) {
        if available.cycle == Some(Cycle::Friends) {
            &[
                (Action::Use, "Hochheben"),
                (Action::Place, "Halten zum Aufräumen"),
            ]
        } else {
            &[(Action::Place, "Halten zum Aufräumen")]
        }
    } else if let Some(ride) = game.play_ride() {
        match ride.kind {
            Play::Swing(_) => &[(Action::Jump, "Abspringen"), (Action::Use, "Absteigen")],
            toy if toy.climbs() => &[(Action::Use, "Weiterklettern"), (Action::Jump, "Loslassen")],
            toy if toy.digs() => &[(Action::Pause, "Pause")],
            _ => &[(Action::Jump, "Loslassen")],
        }
    } else if available.cycle == Some(Cycle::Sand) {
        &[
            (Action::Previous, ""),
            (Action::Next, "Förmchen aussuchen"),
            (Action::Jump, "Erst springen"),
        ]
    } else if available.primary == Some(Interaction::Play(Play::Adorn)) {
        &[(Action::Jump, "Erst springen, dann stampfen")]
    } else if available.stomp && crate::playground::in_sand(game.player.feet) {
        &[(Action::Stomp, "Platt stampfen")]
    } else if near_tower(game) && available.stomp {
        &[(Action::Stomp, "Stampfen und umwerfen")]
    } else if game.crawling() && available.secondary == Some(Secondary::PutDown) {
        &[(Action::Place, "Hinsetzen"), (Action::Forward, "Krabbeln")]
    } else if game.crawling() {
        &[(Action::Forward, "Krabbeln"), (Action::Pause, "Pause")]
    } else if matches!(game.riding(), Some(Interaction::Up | Interaction::Down)) {
        &[(Action::Use, "Weiterklettern"), (Action::Pause, "Pause")]
    } else if available.cycle == Some(Cycle::Friends) {
        &[(Action::Use, "Hochheben")]
    } else if available.secondary == Some(Secondary::PutDown) {
        if game.outside() {
            &[(Action::Jump, "Springen"), (Action::Place, "Hinsetzen")]
        } else if game.inside() {
            &[(Action::Place, "Zurück ins Zelt")]
        } else {
            &[(Action::Place, "Hinsetzen")]
        }
    } else if game.enchanted() && game.garden_hint() == Some(Line::Dive) {
        &[
            (Action::Jump, "Springen"),
            (Action::Stomp, "In der Luft stampfen"),
        ]
    } else if game.enchanted() && available.stomp {
        &[
            (Action::Stomp, "Stampfen"),
            (Action::Jump, "Halten zum Schweben"),
        ]
    } else if available.secondary == Some(Secondary::Cast)
        && available.primary == Some(Interaction::Hug)
    {
        &[
            (Action::Use, "Kuscheln"),
            (Action::Place, "Zaubern"),
            (Action::Jump, "Springen"),
        ]
    } else if available.stomp {
        &[(Action::Stomp, "Stampfen")]
    } else if available.secondary == Some(Secondary::Cast) {
        &[(Action::Place, "Zaubern"), (Action::Jump, "Springen")]
    } else if game.player.bounce.level > 0 {
        &[(Action::Forward, "Lenken"), (Action::Pause, "Pause")]
    } else if matches!(available.primary, Some(Interaction::Up | Interaction::Down)) {
        &[
            (Action::Forward, "Selbst klettern"),
            (Action::Jump, "Springen"),
            (Action::Pause, "Pause"),
        ]
    } else {
        &[
            (Action::Forward, "Laufen"),
            (Action::Jump, "Springen"),
            (Action::Pause, "Pause"),
        ]
    }
}

fn display(
    mut commands: Commands,
    old: Query<Entity, With<Overlay>>,
    mut cache: Local<Option<Layout>>,
    game: Res<Journey>,
    menu: Res<Menu>,
    profiles: Res<Profiles>,
    (face, pictures, cards, pastimes): (Res<Typeface>, Res<Pictures>, Res<Cards>, Res<Pastimes>),
) {
    let map = profiles.prefs().bindings;
    let key = |a| map.key(a).label();
    let device = menu.device(&profiles);
    let pad = device == Device::Controller;
    let mouse = device == Device::Mouse;
    let text = profiles.prefs().text;
    let tips = text && profiles.prefs().tips && game.goal != Goal::Hug && !game.on_stage();
    let spoken = if game.story.is_some() {
        game.caption(text)
    } else {
        game.spoken()
            .map(|(who, line)| format!("{}: „{}“", who.name(), game.content.text(line)))
    };
    let round = round_title(&game);
    let mut icon = None;
    let play = menu.page == Page::Playing;
    let title = match menu.page {
        Page::Title => "Leonie & Ina",
        Page::Options => menu.editor.map_or("Einstellungen", |e| e.title()),
        Page::Pause => "Kleine Pause",
        Page::Playing if let Some(words) = &spoken => words,
        Page::Playing if game.scene().is_some() => "",
        Page::Playing if game.acting() && game.goal != Goal::Hug => "",
        Page::Playing if game.travel_line() == Some(Line::Chapter) => "Kapitel 1 – Der Herzbaum",
        Page::Playing if let Some(words) = &round => words,
        Page::Playing if game.in_home() && game.goal != Goal::Hug => {
            crate::home::room(game.player.feet.xz())
        }
        Page::Playing if game.at_playground() && game.goal != Goal::Hug => "Spielplatz",
        Page::Playing => Line::main(&game).text(),
    };
    let available = game.available();
    let cue = Line::hint_for(&game, &available);
    let picks = game.picks().filter(|_| play && !game.owl_waits());
    let can_cycle = play && available.cycle == Some(Cycle::Friends);
    let hint = if play {
        if game.passage.start().is_some() || game.led().is_some() {
            String::new()
        } else if picks.is_some() {
            let words = match pastime(game.games.choice).1 {
                "Kuscheln" => "Kuscheln",
                "Verstecken" => "Verstecken spielen",
                _ => "Fangen spielen",
            };
            match device {
                Device::Controller => {
                    icon = Some(map.pic(Action::Use));
                    words.into()
                }
                Device::Mouse => words.into(),
                _ => format!("[ {} ]   {words}", key(Action::Use)),
            }
        } else if let Some((button, text)) = playing(&game, device, map, available.primary) {
            icon = button;
            text
        } else if let Some(line) = game.garden_hint() {
            let (action, mouse_key) = match line {
                Line::EnterArch => (Action::Forward, "Ziehen"),
                Line::Slam => (Action::Stomp, "Stampfen"),
                Line::Leap | Line::PondGlide | Line::Float | Line::Dive | Line::Fly => {
                    (Action::Jump, "Rechtsklick")
                }
                Line::Peek | Line::Tea | Line::Together => (Action::Use, "Kuscheln"),
                _ => (Action::Place, "Zaubern"),
            };
            if pad {
                icon = Some(map.pic(action));
                game.content.text(line).into()
            } else if mouse && line == Line::Peek {
                game.content.text(line).into()
            } else if mouse {
                format!("{mouse_key}   {}", game.content.text(line))
            } else {
                format!(
                    "[ {} ]   {}",
                    if action == Action::Forward {
                        map.movement()
                    } else {
                        key(action).into()
                    },
                    game.content.text(line)
                )
            }
        } else if (game.enchanted() || game.away())
            && (game.lumies.celebration(game.tick).is_some()
                || (game.friends.held.is_none() && available.primary == Some(Interaction::Hug))
                || (game.garden_reaction().is_some() && available.primary.is_none()))
        {
            String::new()
        } else if can_cycle {
            let switch = Line::Choose.text();
            match device {
                Device::Controller => switch.to_owned(),
                Device::Mouse => format!("Mausrad   {switch}"),
                _ => format!(
                    "{}   /   {}     {switch}",
                    key(Action::Previous),
                    key(Action::Next)
                ),
            }
        } else if let Some(act) = available.primary {
            let verb = match act {
                Interaction::Hug => "Kuscheln",
                Interaction::Wind => "Mit dem Wind hinaufschweben",
                Interaction::Invite(sport) => pastime(Some(sport)).1,
                Interaction::Chest
                | Interaction::Stow
                | Interaction::Set
                | Interaction::Lift(_) => &building(&game, available.primary).unwrap_or_default(),
                Interaction::Door(crate::home::Door::Bedroom)
                    if game.home.open(crate::home::Door::Bedroom) && !game.in_home() =>
                {
                    "Tür schließen · Zum Flur weiterlaufen"
                }
                Interaction::Door(d) => d.label(game.home.open(d)),
                Interaction::Tub if game.in_foam() => "Aus der Wanne klettern",
                Interaction::Tub => "In den Zauberschaum klettern",
                Interaction::Sit(_) => "Auf die Toilette setzen",
                Interaction::Flush(_) if game.staying().is_some() => "Aufstehen und spülen",
                Interaction::Flush(_) => "An der Kette ziehen",
                Interaction::Hands(_) if game.staying().is_some() => "Fertig gewaschen",
                Interaction::Hands(_) => "Hände waschen",
                Interaction::Shower if game.wash.rain.is_some() => "Dusche abstellen",
                Interaction::Shower => "Dusche anstellen",
                Interaction::Down if !pad && !mouse => {
                    &format!("Runterklettern oder {} halten", key(Action::Backward))
                }
                Interaction::Up if !pad && !mouse => {
                    &format!("Hochklettern oder {} halten", key(Action::Forward))
                }
                _ => action_label(&game, act),
            };
            let action = if pad {
                icon = Some(map.pic(Action::Use));
                ""
            } else if mouse {
                ""
            } else {
                &format!("[ {} ]   ", key(Action::Use))
            };
            format!("{action}{verb}")
        } else if let Some(ride) = game.riding() {
            match ride {
                Interaction::Slide => Line::Whee.text().into(),
                _ if pad => {
                    icon = Some(map.pic(Action::Forward));
                    Line::Climb.text().into()
                }
                _ if mouse => "Zieh die Maus hoch oder runter.".into(),
                _ => format!(
                    "Mit {} und {} klettern",
                    key(Action::Forward),
                    key(Action::Backward)
                ),
            }
        } else if game.bricks.carried.is_some()
            && crate::home::Door::Glass.near(game.player.feet.xz())
        {
            "Stell den Baustein ab, bevor du in den Garten gehst.".into()
        } else if game.guide.is_none() && crate::home::Door::Glass.near(game.player.feet.xz()) {
            "Kuschle zuerst mit Ina, dann geht’s in den Garten.".into()
        } else if game.player.bounce.level > 0 {
            let action = if pad {
                icon = Some(map.pic(Action::Jump));
                ""
            } else if mouse {
                "Rechtsklick   "
            } else {
                &format!("[ {} ]   ", key(Action::Jump))
            };
            format!("{action}{}", cue.map_or("", Line::text))
        } else {
            cue.map_or("", Line::text).into()
        }
    } else if let Some(editor) = menu.editor {
        editor.hint()
    } else if menu.missing_pad(&profiles) {
        "Controller fehlt. Die Tastatur ist aktiv.".into()
    } else {
        let jump_tip = format!("Kurz vor der Landung {} drücken.", key(Action::Jump));
        match menu.page {
            Page::Title => "Das Geheimnis der Zaubersteine",
            Page::Pause if game.at_tree() => "Am Herzbaum",
            Page::Pause if game.passage.glade() => "Im Flüsterwald",
            Page::Pause if game.in_tunnel() => "Im Sternentunnel",
            Page::Pause if game.in_home() => crate::home::room(game.player.feet.xz()),
            Page::Pause if game.outside() => "Im Garten",
            Page::Pause => "Mein Kinderzimmer",
            Page::Options => match menu.cursor {
                0 => "Spring noch kurz nach der Kante ab.",
                1 if pad => {
                    icon = Some(map.pic(Action::Jump));
                    "Kurz vor der Landung drücken"
                }
                1 if mouse => "Klicke kurz vor der Landung rechts.",
                1 => &jump_tip,
                10 => "Tasten für dieses Profil ändern.",
                2 if mouse => "Zum Laufen die linke Maustaste halten.",
                2 => "Wähle, womit du spielen möchtest.",
                3 => "Zusätzliche Tipps beim Spielen.",
                4 => "Stimmen und Hinweise hören.",
                5 => "Ziele und Sätze mitlesen.",
                6 => "Wie schnell drehst du die Kamera?",
                7 if profiles.prefs().invert_y => "Stick nach oben bewegt den Blick nach unten.",
                7 => "Stick nach oben bewegt den Blick nach oben.",
                crate::controls::OPTION_MUSIC => "Wie laut spielt die Musik?",
                crate::controls::OPTION_SOUNDS => "Schritte, Vögel, Zauber und mehr",
                _ => "Deine Auswahl wird automatisch gespeichert.",
            },
            _ => "",
        }
        .into()
    };
    let prompts = if play && tips && !mouse {
        prompts(&game, &available, picks.is_some())
    } else {
        &[]
    };

    let controls = if pad {
        prompts
            .iter()
            .map(|&(a, label)| (map.pic(a), label))
            .collect()
    } else {
        vec![]
    };
    let mut keyboard = String::new();
    if !pad {
        for &(a, label) in prompts {
            if a == Action::Forward {
                keyboard.push_str(&map.movement());
            } else {
                keyboard.push_str(key(a));
            }
            if label.is_empty() {
                keyboard.push_str(" / ");
            } else {
                keyboard.push_str("   ");
                keyboard.push_str(label);
                keyboard.push_str("     ");
            }
        }
    }
    let layout = Layout {
        notice: profiles
            .notice()
            .or(game
                .access
                .failed
                .then_some("Dieser Ort konnte nicht geladen werden."))
            .or(game.access.hold.then_some("Einen Moment …")),
        scene: game.on_stage(),
        mouse,
        tips,
        text,
        mouse_actions: if play && mouse {
            mouse_actions(&game, &available)
        } else {
            Vec::new()
        },
        controls,
        bindings: map,
        keyboard,
        icon,
        page: menu.page,
        cursor: menu.cursor,
        pad,
        lumies: game.lumies.saved.count_ones(),
        count: if game.in_tunnel() || game.at_tree() || game.passage.glade() {
            game.passage.dust.count_ones() as usize
        } else if game.enchanted() {
            game.magic.hearts.count_ones() as usize
        } else if game.outside() {
            game.garden.blossoms(game.tick)
        } else {
            game.sparks.iter().filter(|s| **s).count()
        },
        title: title.into(),
        hint,
        rows: menu.entries(&profiles),
        card: game
            .bricks
            .card
            .filter(|_| play && !game.outside() && game.scene().is_none())
            .map(|k| (k, game.bricks.stars & 1 << k != 0)),
        done: game
            .bricks
            .party
            .as_ref()
            .filter(|_| play && !game.outside())
            .map(|p| CARDS[p.card].done),
        picks,
    };
    if cache.as_ref() == Some(&layout) {
        return;
    }
    for e in old.iter() {
        commands.entity(e).despawn();
    }
    let mut root = commands.spawn((
        Overlay,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: if play {
                JustifyContent::Center
            } else {
                JustifyContent::FlexStart
            },
            padding: UiRect::horizontal(percent(4)),
            ..default()
        },
    ));
    root.with_children(|ui| {
        if let Some(message) = layout.notice {
            ui.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(if play { 82. } else { 6. }),
                    right: px(12),
                    max_width: percent(90),
                    ..panel()
                },
                GlobalZIndex(5),
                BackgroundColor(INK),
                children![face.label(message, 17., CREAM)],
            ));
        }
        if menu.page == Page::Title {
            cover(ui, &face, &pictures, &layout);
        } else if play {
            if game.on_stage() {
                if text && !layout.title.is_empty() {
                    ui.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(if mouse { 83. } else { 32. }),
                            ..panel()
                        },
                        BackgroundColor(INK),
                        children![face.label(layout.title.clone(), 25., CREAM)],
                    ));
                }
                if mouse {
                    mouse_bar(ui, &face, &layout.mouse_actions);
                }
                return;
            }
            if text {
                ui.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(20),
                        left: px(22),
                        ..panel()
                    },
                    BackgroundColor(CREAM),
                    children![face.label(layout.title.clone(), 22., INK)],
                ));
            }
            ui.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(20),
                    right: px(22),
                    ..panel()
                },
                BackgroundColor(INK),
                children![face.label(
                    if game.in_tunnel() || game.at_tree() || game.passage.glade() {
                        format!(
                            "Sternenstaub   {} / {}",
                            layout.count,
                            crate::portal::DUST.len()
                        )
                    } else if game.enchanted() {
                        format!(
                            "Lumies   {} / 3     Gartenherzen   {} / 7",
                            layout.lumies, layout.count
                        )
                    } else if game.outside() {
                        format!("Blüten   {} / 3", layout.count)
                    } else {
                        format!("Sterne   {} / 5", layout.count)
                    },
                    20.,
                    CREAM
                )],
            ));
            if let Some((k, star)) = layout.card {
                picture_card(ui, &face, &cards, k, star);
            }
            if let Some(done) = layout.done {
                ui.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(92),
                        padding: UiRect::axes(px(34), px(17)),
                        border_radius: BorderRadius::MAX,
                        ..panel()
                    },
                    BackgroundColor(ROSE),
                    children![face.label(done, 34., CREAM)],
                ));
            }
            if let Some((all, chosen)) = layout.picks {
                choices(ui, &face, &pictures, &pastimes, (all, chosen), pad, map);
            }
            if mouse {
                mouse_bar(ui, &face, &layout.mouse_actions);
            }
            if !tips {
                return;
            }
            ui.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(if mouse { 72. } else { 22. }),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    ..panel()
                },
                BackgroundColor(INK),
            ))
            .with_children(|bar| {
                if !layout.hint.is_empty() {
                    bar.spawn(prompt_row()).with_children(|line| {
                        if can_cycle && pad {
                            pictures.show(line, map.pic(Action::Previous), 36.);
                            pictures.show(line, map.pic(Action::Next), 36.);
                        } else if let Some(key) = layout.icon {
                            pictures.show(line, key, 36.);
                        }
                        line.spawn(face.label(layout.hint.clone(), 21., CREAM));
                    });
                }
                let rose = Color::srgb(1., 0.77, 0.84);
                if pad {
                    pictures.row(bar, &face, &layout.controls, rose);
                } else if mouse {
                    if game.in_tunnel() {
                        bar.spawn(face.label("Links halten und ziehen   Fliegen", 15., rose));
                    } else if game.passage.start().is_some() {
                        bar.spawn(face.label("Pause", 15., rose));
                    } else if game.garden_hint() == Some(Line::Dive) {
                        bar.spawn(face.label("In der Luft auf Stampfen klicken", 15., rose));
                    } else if game.crawling() {
                        bar.spawn(face.label("Links halten   Krabbeln", 15., rose));
                    } else if let Some(ride) = game.play_ride() {
                        let jump = match ride.kind {
                            Play::Swing(_) => "Rechtsklick   Abspringen",
                            toy if toy.digs() => "Gleich ist es fertig.",
                            _ => "Rechtsklick   Loslassen",
                        };
                        bar.spawn(face.label(jump, 15., rose));
                    } else if !can_cycle {
                        bar.spawn(face.label(
                            "Links halten   Laufen     Rechtsklick   Springen",
                            15.,
                            rose,
                        ));
                    }
                } else {
                    bar.spawn(face.label(layout.keyboard.clone(), 15., rose));
                }
            });
        } else {
            ui.spawn((
                Node {
                    width: px(430),
                    max_width: percent(96),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(if menu.page == Page::Options { 6. } else { 12. }),
                    padding: UiRect::all(px(26)),
                    border_radius: BorderRadius::all(px(32)),
                    ..panel()
                },
                BackgroundColor(CREAM),
            ))
            .with_children(|list| {
                list.spawn(face.label(
                    if game.outside()
                        && (menu.page == Page::Pause
                            || menu.from_pause && menu.page == Page::Options)
                    {
                        if game.at_tree() {
                            "AM HERZBAUM"
                        } else if game.passage.glade() {
                            "IM FLÜSTERWALD"
                        } else if game.in_tunnel() {
                            "IM STERNENTUNNEL"
                        } else {
                            "IM GARTEN"
                        }
                    } else if menu.at_title() {
                        "LEONIE & INA"
                    } else {
                        "MEIN KINDERZIMMER"
                    },
                    15.,
                    ROSE,
                ));
                list.spawn(face.label(
                    layout.title.clone(),
                    if menu.page == Page::Options { 34. } else { 44. },
                    INK,
                ));
                list.spawn(prompt_row()).with_children(|line| {
                    if let Some(key) = layout.icon {
                        pictures.show(line, key, 30.);
                    }
                    line.spawn((
                        face.label(layout.hint.clone(), 17., PLUM),
                        TextLayout::justify(Justify::Center),
                    ));
                });
                for (i, s) in layout.rows.iter().enumerate() {
                    let selected = i == layout.cursor;
                    list.spawn((
                        Click::Row(i),
                        Node {
                            width: percent(100),
                            padding: UiRect::axes(
                                px(14),
                                px(if menu.page == Page::Options { 4. } else { 13. }),
                            ),
                            ..panel()
                        },
                        BackgroundColor(if selected {
                            ROSE
                        } else {
                            Color::srgb(0.94, 0.88, 0.96)
                        }),
                    ))
                    .with_children(|row| {
                        row.spawn(prompt_row()).with_children(|line| {
                            if let Some(button) = menu.editor.and_then(|editor| editor.icon(i, map))
                            {
                                pictures.show(line, Button(button), 24.);
                            }
                            line.spawn(face.label(
                                s.clone(),
                                if menu.page == Page::Options { 18. } else { 20. },
                                if selected { Color::WHITE } else { INK },
                            ));
                        });
                    });
                }
                if menu.editor.is_some_and(|e| e.capturing()) {
                    return;
                }
                if pad {
                    pictures.row(
                        list,
                        &face,
                        &[
                            (Dpad, "Wählen"),
                            (Button(Pad::Cross), "OK"),
                            (Button(Pad::Circle), "Zurück"),
                        ],
                        PLUM,
                    );
                } else {
                    list.spawn(face.label(
                        if mouse {
                            "Zum Auswählen klicken"
                        } else {
                            "Pfeiltasten   /   Enter   /   Esc"
                        },
                        15.,
                        PLUM,
                    ));
                }
            });
        }
    });
    *cache = Some(layout);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_follows_a_round_from_its_start_to_the_hug() {
        let titles = |sport: Sport, first: bool| {
            let mut game = Journey::checkpoint(true);
            game.tick = 1000;
            game.player.feet = crate::garden::at(-1.6, 0.01, 3.4);
            game.heart.companion = game.player.feet + vec3(0.7, 0.58, 0.);
            game.player.grounded = true;
            if !first {
                game.begin_round(sport);
                game.quit_round();
            }
            game.begin_round(sport);
            let mut all: Vec<String> = vec![];
            for _ in 0..9000 {
                all.extend(round_title(&game).filter(|t| all.last() != Some(t)));
                let round = game.games.round.as_ref();
                if round.is_some_and(|r| r.phase == Phase::Hunt) && game.riddle().is_some() {
                    // Right beside her
                    game.player.feet = game.heart.companion.with_y(0.01);
                }
                game.tick += 1;
                game.play_round();
                if !game.in_round() {
                    break;
                }
            }
            all
        };
        let all = titles(Sport::Hide, true);
        assert_eq!(
            all[..3],
            [
                "Ina: „Heute verstecke ich mich im ganzen Haus und im Garten!“",
                "Ina: „Zähl bis fünf! Ich verstecke mich!“",
                "Wo hat sich Ina versteckt?",
            ]
        );
        assert_eq!(all.last().unwrap(), "Du hast Ina gefunden!");
        assert!(all.iter().any(|t| t.starts_with("Ina: „Hier ")), "{all:?}");
        let caught = titles(Sport::Tag, false);
        assert_eq!(
            caught,
            ["Lauf schnell weg vor Ina!", "Ina hat dich gefangen!"]
        );
    }

    #[test]
    fn toy_beside_chest_does_not_advertise_cast_when_place_tidies() {
        let mut game = Journey::default();
        game.friends.awake = true;
        game.player.feet = vec3(5.72, 0.01, 3.12);
        game.friends.placed[Toy::Cat as usize] = Some(game.player.feet);
        game.bricks.town(&[(crate::bricks::Kind::Cube, 0, 0, 0)]);
        let choices = game.available();
        assert_eq!(choices.primary, Some(Interaction::Pickup(Toy::Cat)));
        assert_eq!(choices.secondary, Some(Secondary::Tidy));
        let rows = prompts(&game, &choices, false);
        assert!(rows.contains(&(Action::Place, "Halten zum Aufräumen")));
        assert!(!rows.contains(&(Action::Place, "Zaubern")));
    }
    #[test]
    fn slide_and_doorway_labels_are_independent_of_round_narration() {
        let game = Journey::default();
        for (act, label) in [
            (Interaction::Slide, "Rutschen"),
            (Interaction::Return, "Zimmer"),
            (Interaction::Leave, "Garten"),
        ] {
            assert_eq!(action_label(&game, act), label);
            let choices = Available {
                primary: Some(act),
                ..default()
            };
            assert!(mouse_actions(&game, &choices).contains(&(Click::Do(Action::Use), label)));
        }
    }
    #[test]
    fn sand_prompts_only_offer_stomp_in_the_air() {
        for awake in [false, true] {
            let mut game = Journey::checkpoint(awake);
            game.player.feet = crate::playground::SAND + Vec3::Y * 0.11;
            game.player.grounded = true;
            game.friends.held = None;
            game.play_along();
            for airborne in [false, true] {
                game.player.grounded = !airborne;
                let choices = game.available();
                let rows = prompts(&game, &choices, false);
                assert_eq!(rows.iter().any(|r| r.0 == Action::Stomp), airborne);
                assert_eq!(rows.iter().any(|r| r.0 == Action::Jump), !airborne);
            }
        }
    }
    #[test]
    fn mouse_stomp_before_awakening_is_available_only_in_the_playground_outdoors() {
        let mut game = Journey::checkpoint(false);
        game.player.grounded = false;
        game.friends.held = None;
        for (feet, expected) in [
            (crate::garden::POND + Vec3::Y, false),
            (crate::garden::at(18.9, 1., 3.6), true),
        ] {
            game.player.feet = feet;
            assert_eq!(game.can_stomp(), expected);
            assert_eq!(
                mouse_actions(&game, &game.available())
                    .iter()
                    .any(|(c, _)| *c == Click::Do(Action::Stomp)),
                expected
            );
        }
    }
}
