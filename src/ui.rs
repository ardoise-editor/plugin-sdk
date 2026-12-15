//! What a panel shows: a tree of nodes, sent whole with `ui/render`. The
//! editor draws it with its own widgets, in its theme; what the user does
//! comes back as a [`UiEvent`](crate::protocol::UiEvent).
//!
//! ```
//! use ardoise_plugin::ui::*;
//! let view = column([
//!     text("Hello").style(TextStyle::Heading),
//!     input("name", "", "Your name").on_submit("greet"),
//!     button("Say hello", "greet"),
//! ]);
//! ```

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Node {
    /// Nodes one under the other.
    Column {
        children: Vec<Node>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spacing: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        padding: Option<f32>,
        /// Its width in pixels (none: all the room left in its row).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<f32>,
    },
    /// Nodes side by side.
    Row {
        children: Vec<Node>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spacing: Option<f32>,
        /// The children start at the top instead of being centered (a list
        /// and its detail). Ardoise 2.18.
        #[serde(default, skip_serializing_if = "is_default")]
        top: bool,
    },
    Text {
        text: String,
        #[serde(default, skip_serializing_if = "is_default")]
        style: TextStyle,
        /// A picto before it, in the accent (a Lucide name). Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    /// Sends `ui/event` with its `action` when pressed.
    Button {
        label: String,
        action: String,
        #[serde(default, skip_serializing_if = "is_default")]
        style: ButtonStyle,
        #[serde(default = "yes", skip_serializing_if = "is_true")]
        enabled: bool,
        /// A key that presses it while its panel has the keyboard (the
        /// user clicked in it last): `"Ctrl+C"`, `"F4"`, `"Shift+Delete"`.
        /// `Ctrl` is Cmd on macOS.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// A square button with a picto instead of the label: the name of a
        /// Lucide icon (`"plus"`, `"refresh-cw"`, `"trash-2"`…) or one
        /// character, as for [`Item::icon`]. The label is then its tooltip
        /// (unless `tooltip` says otherwise) and its accessible name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
        /// What a tooltip says when the pointer rests on the button.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tooltip: Option<String>,
        /// With an `icon`: draws the label after the picto (a button with a
        /// picto and its text, not a square).
        #[serde(default, skip_serializing_if = "is_default")]
        show_label: bool,
        /// A small count on its corner (`↑65`). Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        badge: Option<Badge>,
        /// Drawn lit: the view or the mode that is on. Ardoise 2.20.
        #[serde(default, skip_serializing_if = "is_default")]
        active: bool,
        /// A menu: with an empty `action`, the button opens it; otherwise a
        /// small arrow beside it does (a split button). Each item picked
        /// sends its own action. Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        menu: Vec<MenuItem>,
    },
    /// A line of text. Each change sends `ui/event` with the `id` and the
    /// text; Enter sends `submit` (if set) with the text.
    Input {
        id: String,
        value: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        placeholder: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        submit: Option<String>,
        /// Hides what is typed (passwords).
        #[serde(default, skip_serializing_if = "is_default")]
        secret: bool,
        /// Its width in pixels (none: all the room left in its row).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<f32>,
        /// It takes the keyboard when it appears. Ardoise 2.16.
        #[serde(default, skip_serializing_if = "is_default")]
        focus: bool,
        /// What Shift+Enter (and Shift+F3) sends, with the text; F3 then
        /// sends `submit` too (a search, going back). Ardoise 2.16.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        submit_back: Option<String>,
        /// What Escape sends (closing a search); the terminal of the panel
        /// then takes the keyboard back. Ardoise 2.16.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cancel: Option<String>,
        /// A small folder button inside the field, at its right: it sends
        /// this action (the plugin then asks for a file with
        /// [`Host::pick_file`](crate::Host::pick_file)). Ardoise 2.18.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        browse: Option<String>,
        /// A picto inside the field, at its left (a Lucide name: `search`).
        /// Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    Checkbox {
        id: String,
        label: String,
        checked: bool,
    },
    /// A choice among a few options.
    Select {
        id: String,
        options: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        placeholder: String,
        /// The editor adds, after the options, the fixed-width fonts that
        /// are installed (the plugin can't know them). Ardoise 2.16.
        #[serde(default, skip_serializing_if = "is_default")]
        monospace_fonts: bool,
        /// Its width in pixels; else as wide as its longest option.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<f32>,
        /// The option chosen is written in this tone (a method, GET in
        /// green). Ardoise 2.26.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tone: Option<Tone>,
    },
    /// Rows to click; a click sends the `id` of the list and of the row.
    List {
        id: String,
        items: Vec<Item>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
    },
    /// A strip of tabs, the selected one underlined: a click sends the `id`
    /// of the strip and the `id` of the item.
    Tabs {
        id: String,
        items: Vec<Item>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
    },
    /// Tiles side by side (a picto above the label), one of them selected: a
    /// click sends the `id` of the tiles and the `id` of the item.
    Tiles {
        id: String,
        items: Vec<Item>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
    },
    /// The footer of a dialog, set apart by a line: `start` at the left (the
    /// secondary actions, pictos), `end` at the right (Cancel, then the main
    /// action).
    Footer {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        start: Vec<Node>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        end: Vec<Node>,
    },
    /// Rows that open on their children. A click on a row sends
    /// `{"item", "kind": "click"}`, its chevron `{"item", "kind": "toggle"}`:
    /// the plugin decides what opens (it may load the children then).
    Tree { id: String, items: Vec<TreeItem> },
    /// Its children in a bordered card (a block of a settings page).
    /// Ardoise 2.18.
    Card {
        children: Vec<Node>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spacing: Option<f32>,
    },
    /// Children side by side in one frame: buttons that go together (the
    /// views of a panel). Ardoise 2.20.
    Group { children: Vec<Node> },
    /// A short upright line between parts of a row. Ardoise 2.20.
    Divider,
    /// A small pill that tells a state (`installed`, `not installed`).
    /// Ardoise 2.18.
    Badge {
        text: String,
        #[serde(default, skip_serializing_if = "is_default")]
        tone: Tone,
    },
    /// A switch. Each change sends `ui/event` with the `id` and a yes / no.
    /// Not `enabled`, it only shows a state. Ardoise 2.18.
    Switch {
        id: String,
        checked: bool,
        #[serde(default = "yes", skip_serializing_if = "is_true")]
        enabled: bool,
    },
    /// Cards to choose one from, each a round mark, the `label` in bold and
    /// the `detail` under it; a click sends the `id` of the cards and of the
    /// item. Ardoise 2.18.
    Radios {
        id: String,
        items: Vec<Item>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
    },
    /// A note across the panel: a `Tone::Warn` one warns, the others inform.
    /// Ardoise 2.18.
    Notice {
        text: String,
        #[serde(default, skip_serializing_if = "is_default")]
        tone: Tone,
    },
    /// A small “?” whose bubble says `text` under a `title`. Ardoise 2.18.
    Help { title: String, text: String },
    /// A thin line across.
    Separator,
    /// Empty room.
    Space { height: f32 },
    /// Empty room that takes all the room left in its row: what pushes the
    /// nodes after it to the right.
    Fill,
    /// Text on several lines, highlighted as `language` (an extension:
    /// `json`, `rs`; empty: plain). Each change sends `ui/event` with the
    /// `id` and the whole text, unless it is `read_only`. What is typed stays
    /// until the plugin sends a different `value`.
    Editor {
        id: String,
        value: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        language: String,
        #[serde(default, skip_serializing_if = "is_default")]
        read_only: bool,
        /// Its height in pixels (none: all the room left).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f32>,
        /// Ctrl+Space (and typing a name) asks the plugin what may come at
        /// the cursor (`completion/request`).
        #[serde(default, skip_serializing_if = "is_default")]
        completion: bool,
        /// Spans of lines (from 0, both ends in): the one the cursor is in
        /// is framed (else the next one, else the last), unless something
        /// is selected: the statement a Run would run.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        regions: Vec<[usize; 2]>,
        /// A word underlined in red (where an error is).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mark: Option<EditorMark>,
        /// Where the cursor goes, with the other end of a selection: taken
        /// when it differs from the one sent before (a match found).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selection: Option<EditorSelection>,
        /// What Enter sends, with the whole text (Shift+Enter then starts a
        /// new line), as in a chat. Ardoise 2.11; before, Enter is a line.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        submit: Option<String>,
        /// With `completion`: the plugin is asked while the word at the
        /// cursor (up to a space) begins with one of these (`/`, `@`), and
        /// with Ctrl+Space. Empty: after a `.` and while the list is open.
        /// Ardoise 2.22.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        triggers: Vec<char>,
        /// Its top edge can be dragged: this action is sent with the height
        /// asked, in pixels, once let go, and without a value after a double
        /// click there (back to the usual one). The plugin then draws it
        /// with that `height`. Ardoise 2.22.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resize: Option<String>,
        /// It takes files: those dropped on it, or pasted in it, and a
        /// picture pasted (a screenshot). This action is sent with an
        /// [`Attached`]. Ardoise 2.22.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attach: Option<String>,
        /// A field of one line, as high as a line of text (a condition):
        /// Enter sends `submit`, never a new line, and its completions open
        /// under it, over what follows. Ardoise 2.24; before, an editor.
        #[serde(default, skip_serializing_if = "is_default")]
        line: bool,
        /// Shown dimmed while it is empty. Ardoise 2.24.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        placeholder: String,
        /// Its text drawn on this color (`[r, g, b]`), faint: a console of a
        /// data source of that color. Ardoise 2.24.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tint: Option<[u8; 3]>,
    },
    /// Rows of cells under named columns (the rows of a table): only the
    /// rows on screen are drawn. What the user does comes back as
    /// `ui/event` with the `id` and a [`GridEvent`].
    Grid(Box<Grid>),
    /// A text in Markdown (headings, lists, code, tables), drawn as the
    /// preview of the editor does. An editor older than 2.11 can't draw it.
    Markdown { text: String },
    /// A picture: SVG text.
    Image {
        svg: String,
        /// Its height in pixels (none: its own).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f32>,
    },
    /// A picture of the disk (PNG, JPEG, GIF, WebP), whole, at most this
    /// high, and twice as wide as that. One that can't be read leaves its
    /// room empty. Ardoise 2.22; an older editor can't draw it.
    Picture {
        path: std::path::PathBuf,
        /// In pixels.
        height: f32,
    },
    /// A terminal screen: a grid of styled cells the editor draws (see
    /// [`Screen`]). What the user types, the size it gets, the wheel and a
    /// paste come back as `ui/event` with the `id` (see [`ScreenInput`]).
    Screen(Box<Screen>),
    /// Its child scrolls when it is taller than the panel. With `bottom`, it
    /// stays at the end as the child grows (an output).
    Scroll {
        child: Box<Node>,
        #[serde(default, skip_serializing_if = "is_default")]
        bottom: bool,
        /// Its height in pixels (none: all the room left).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f32>,
    },
    /// The changes of one file, side by side, drawn by the editor as it does
    /// its own diffs. `patch` is a unified diff (one file). With `rollback`,
    /// each block of changes has an arrow that puts it back: it sends this
    /// action with the index of the block (from 0) as a `String` value.
    /// Ardoise 2.19.
    Diff {
        id: String,
        patch: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rollback: Option<String>,
        /// What the diff is of: it decides the buttons of its blocks (stage
        /// or unstage them, with `stage`). Ardoise 2.20.
        #[serde(default, skip_serializing_if = "is_default")]
        mode: crate::protocol::DiffMode,
        /// The arrows of a block stage it (or unstage it, for a diff of the
        /// index): this action, with the index of the block. Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stage: Option<String>,
        /// The file shown among those of the plugin's list, as (index from
        /// 0, count): its arrows send `navigate` with `"prev"` or `"next"`.
        /// Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        files: Option<(usize, usize)>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        navigate: Option<String>,
        /// Changes of blanks left out, and lines of context: with `options`,
        /// their buttons send it with `{"ignore_blanks", "context"}`; the
        /// plugin sends the diff again. Ardoise 2.20.
        #[serde(default, skip_serializing_if = "is_default")]
        ignore_blanks: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        context: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        options: Option<String>,
        /// What the diff is of, a pill on its line of arrows ("Unstaged",
        /// "Commit a3f9c21"). Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        badge: Option<Badge>,
        /// The file its right side is, as it is on the disk now: the editor
        /// shows the problems its linters find there. Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<std::path::PathBuf>,
        /// What is said of its lines: a mark on their numbers, which says it
        /// when pointed at. Ardoise 2.21.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notes: Vec<DiffNote>,
        /// A click on the number of a line sends this action with
        /// `{"old", "new", "side"}`: its numbers in the two files (`null` when
        /// it is in one only) and the side clicked (`"old"` or `"new"`).
        /// Ardoise 2.21.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        comment: Option<String>,
        /// The line looked at: its number is lit, and it is scrolled into
        /// view when it is another one. Ardoise 2.21.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        line: Option<DiffLine>,
    },
    /// A history of commits, with the graph of their branches drawn in
    /// colored lanes, their branches and tags as pills, the author, the date
    /// and the hash in columns. A click on a row sends the `id` of the list
    /// and of the row; its `menu` (a right click) sends each item's action
    /// with `{"item": id}`. Ardoise 2.20.
    Commits {
        id: String,
        rows: Vec<CommitRow>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        menu: Vec<MenuItem>,
        /// The rows picked together (drawn lit). Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marked: Vec<String>,
        /// The rows can be picked with Ctrl and Shift and dragged: a click
        /// then sends `{"item", "ctrl", "shift"}`, a row dropped on another
        /// `{"kind": "move", "item", "to"}`. Ardoise 2.20.
        #[serde(default, skip_serializing_if = "is_default")]
        reorder: bool,
    },
    /// Two parts side by side (or one above the other, `vertical`), the
    /// first taking `ratio` of the room (0.1 to 0.9). Ardoise 2.20.
    Split {
        first: Box<Node>,
        second: Box<Node>,
        #[serde(default, skip_serializing_if = "is_default")]
        vertical: bool,
        #[serde(default = "half")]
        ratio: f32,
        /// With an id, the line between the parts can be dragged: the editor
        /// keeps the share chosen for it. Ardoise 2.20.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
    },
}

/// A grid of cells (see [`Node::Grid`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub id: String,
    pub columns: Vec<GridColumn>,
    pub rows: Vec<GridRow>,
    /// The cells picked: from `anchor` to `cursor` (row, column).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<GridSelection>,
    /// The cell being typed in, and what it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editing: Option<GridEditing>,
    /// A field under each title to filter by that column.
    #[serde(default, skip_serializing_if = "is_default")]
    pub filters: bool,
    /// What a right click on a cell offers: each item sends `ui/event`
    /// with its `action` and `{"row", "col"}`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<MenuItem>,
    /// Its height in pixels (none: all the room left).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    /// How many rows come before its first one (a page further on): the
    /// numbers in its margin go on from there, `first_row + 1` for the
    /// first. The events still give a row from 0, in `rows`. Ardoise 2.23;
    /// before, they start at 1.
    #[serde(default, skip_serializing_if = "is_default")]
    pub first_row: usize,
    /// No numbers in the margin (a short list of pairs, not rows of data).
    /// Ardoise 2.26.
    #[serde(default, skip_serializing_if = "is_default")]
    pub plain: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GridColumn {
    pub name: String,
    /// Under the name, dimmed (a type).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// In pixels (none: as wide as it needs, within limits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
    /// Sorted by it: ascending (`true`) or descending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<bool>,
    /// What its filter field holds.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub filter: String,
    /// The actions of the menu of the grid that are not offered on its
    /// cells (a date picker, on a column of texts), nor done by their key
    /// there. Ardoise 2.23.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu_off: Vec<String>,
    /// Its cells in a fixed-width font (values, codes). Ardoise 2.26.
    #[serde(default, skip_serializing_if = "is_default")]
    pub mono: bool,
}

/// How a row stands against what is saved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowState {
    #[default]
    Saved,
    New,
    Edited,
    Deleted,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GridRow {
    pub cells: Vec<GridCell>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub state: RowState,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridCell {
    pub text: String,
    /// No value (drawn as `NULL`).
    #[serde(default, skip_serializing_if = "is_default")]
    pub null: bool,
    /// Changed and not saved yet.
    #[serde(default, skip_serializing_if = "is_default")]
    pub edited: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridSelection {
    pub anchor: (usize, usize),
    pub cursor: (usize, usize),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridEditing {
    pub row: usize,
    pub col: usize,
    pub value: String,
}

/// A line of a diff, by its number in the new file or (`old`) in the old one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub line: u32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub old: bool,
}

/// What is said of a line of a diff (see [`Node::Diff`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffNote {
    /// Its number, in the new file or (`old`) in the old one.
    pub line: u32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub old: bool,
    pub text: String,
    #[serde(default, skip_serializing_if = "is_default")]
    pub tone: Tone,
}

/// An item of a context menu.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuItem {
    pub label: String,
    pub action: String,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub enabled: bool,
    /// A key that does it on the cell of the cursor (`"F4"`, as the
    /// editor names keys), shown beside the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A picto before the label (a Lucide name). Ardoise 2.20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// What cannot be undone: drawn in red. Ardoise 2.20.
    #[serde(default, skip_serializing_if = "is_default")]
    pub danger: bool,
    /// Not an item: a line between two groups. Ardoise 2.20.
    #[serde(default, skip_serializing_if = "is_default")]
    pub separator: bool,
}

/// The files an editor was given (see [`Node::Editor::attach`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attached {
    /// A picture pasted is written by the editor in the folder `pasted` of
    /// the data of the plugin, which removes it when it is done with it.
    pub files: Vec<std::path::PathBuf>,
}

impl Attached {
    /// What an editor was given, from the value of its event.
    pub fn from_event(event: &crate::protocol::UiEvent) -> Option<Self> {
        serde_json::from_value(event.value.clone()?).ok()
    }
}

/// What a grid sends back, as the `value` of its `ui/event`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GridEvent {
    /// Cells picked with the mouse or the arrows.
    Select {
        anchor: (usize, usize),
        cursor: (usize, usize),
    },
    /// A double click (or Enter, or F2) on a cell: to type in it.
    Open {
        row: usize,
        col: usize,
    },
    /// What the cell being typed in holds now.
    Edit {
        value: String,
    },
    /// Enter in the cell typed in; Escape.
    Commit,
    Cancel,
    /// A click on the title of a column.
    Sort {
        col: usize,
    },
    /// A column was made wider or narrower.
    Resize {
        col: usize,
        width: f32,
    },
    /// Its filter field changed (Enter: `submit` true).
    Filter {
        col: usize,
        value: String,
        submit: bool,
    },
    /// Scrolled to the last row (to load more).
    End,
    /// Ctrl+C on the cells picked; Ctrl+V with this text; Delete.
    Copy,
    Paste {
        text: String,
    },
    Delete,
}

impl GridEvent {
    /// What a grid sent, from the value of its event.
    pub fn from_event(event: &crate::protocol::UiEvent) -> Option<Self> {
        serde_json::from_value(event.value.clone()?).ok()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextStyle {
    #[default]
    Normal,
    /// Grey, smaller: hints and details.
    Muted,
    Error,
    Bold,
    Heading,
    /// Monospaced: code, paths.
    Mono,
    /// Small capitals over a block: its title. Ardoise 2.18.
    Caption,
}

/// What a badge or a note says by its color.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    /// Neutral: automatic, absent, off.
    #[default]
    Quiet,
    /// Good: installed, found, on.
    Good,
    /// To look at: not installed.
    Warn,
    /// Set apart: manual.
    Accent,
    /// Blue: what comes in (commits to pull, a remote). Ardoise 2.20.
    Info,
    /// Red: what fails or cannot be undone (a server error, a delete).
    /// Ardoise 2.26; before, it is drawn as `Warn`.
    Danger,
    /// Violet: a change in place (PATCH). Ardoise 2.26; before, `Warn`.
    Violet,
}

/// A pill after the label of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Badge {
    pub text: String,
    #[serde(default, skip_serializing_if = "is_default")]
    pub tone: Tone,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonStyle {
    Primary,
    #[default]
    Outline,
    /// No border: in rows of tools.
    Ghost,
    Danger,
    /// An important action that ends nothing: a wash of the accent
    /// (Install). Ardoise 2.18.
    Accent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub label: String,
    /// Grey text after the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// One character drawn before the label: a glyph of the Nerd Fonts
    /// (<https://www.nerdfonts.com/cheat-sheet>) or any symbol.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// A pill at the right of the row. Ardoise 2.18.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<Badge>,
    /// The row is drawn dimmed (what is off). Ardoise 2.18.
    #[serde(default, skip_serializing_if = "is_default")]
    pub dim: bool,
    /// Its context menu (a right click): an item picked sends its action
    /// with `{"item": id}`. Ardoise 2.20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<MenuItem>,
    /// A second line, small and grey, under the label. Ardoise 2.20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A row of a [`Node::Commits`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitRow {
    pub id: String,
    pub subject: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// As shown (`2 h ago`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    /// The short hash.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hash: String,
    /// Its branches and tags: a local branch in the accent, a remote one
    /// quiet, a tag to look at.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<Badge>,
    #[serde(default)]
    pub graph: GraphCell,
    /// Drawn dimmed: not in the branch shown.
    #[serde(default, skip_serializing_if = "is_default")]
    pub dim: bool,
    /// Its own context menu, in place of the list's (a commit with a tag
    /// offers to delete it). Ardoise 2.20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<MenuItem>,
}

/// What the graph draws on a row: the dot in `lane`, lines from the top of
/// the row to it and from it to the bottom, lanes that cross the row; each
/// as (lane, color), the colors cycling through eight.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphCell {
    pub lane: u16,
    pub color: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub through: Vec<(u16, u16)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub from_above: Vec<(u16, u16)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_below: Vec<(u16, u16)>,
}

/// The box of a row of a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    On,
    Off,
    /// Some of what is under it, not all.
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeItem {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TreeItem>,
    /// Shows a chevron even without children yet (they load when opened).
    #[serde(default, skip_serializing_if = "is_default")]
    pub expandable: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub expanded: bool,
    /// Its context menu: an item picked sends `ui/event` with the item's
    /// `action` and `{"item": id}`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<MenuItem>,
    /// A box before the label: a click on it sends `{"item", "kind":
    /// "check"}`. Ardoise 2.20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    /// A letter at the right of the row (`M`, `A`, `D`…), in its tone.
    /// Ardoise 2.20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Badge>,
    /// Drawn lit: the row picked. Ardoise 2.20.
    #[serde(default, skip_serializing_if = "is_default")]
    pub selected: bool,
    /// The label in bold (a heading row). Ardoise 2.20.
    #[serde(default, skip_serializing_if = "is_default")]
    pub strong: bool,
    /// Small buttons at the right of the row, each its picto with its label
    /// as a tooltip: a click sends its action with `{"item": id}`.
    /// Ardoise 2.20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<MenuItem>,
    /// The row and all those under it drawn on this color (`[r, g, b]`),
    /// faint: what belongs to a data source of that color. Ardoise 2.24.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<[u8; 3]>,
    /// A pill at the right edge of the row (a method, a count), whatever the
    /// length of its text. Ardoise 2.26.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<Badge>,
}

/// A place in an editor: a line and a column, in characters, from 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorPos {
    pub line: usize,
    pub column: usize,
}

/// A word underlined in an editor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorMark {
    pub line: usize,
    pub column: usize,
    /// In characters.
    pub len: usize,
}

/// A cursor, and the other end of what it selects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorSelection {
    pub anchor: EditorPos,
    pub cursor: EditorPos,
}

/// What a terminal shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screen {
    pub id: String,
    /// The size of the grid the lines are for: (rows, columns).
    pub size: (u16, u16),
    /// The visible lines, top first.
    pub lines: Vec<Vec<Run>>,
    /// Where the cursor is drawn (none: hidden).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<(u16, u16)>,
    /// The arrows send `ESC O` (application cursor keys).
    #[serde(default, skip_serializing_if = "is_default")]
    pub app_cursor: bool,
    /// A paste is wrapped in `ESC [200~` … `ESC [201~`.
    #[serde(default, skip_serializing_if = "is_default")]
    pub bracketed_paste: bool,
    /// What a program asked of the mouse.
    #[serde(default, skip_serializing_if = "is_default")]
    pub mouse: MouseMode,
    /// The mouse is reported in the SGR encoding (else the old one).
    #[serde(default, skip_serializing_if = "is_default")]
    pub mouse_sgr: bool,
    /// A full-screen program (less, vim): the wheel moves its cursor.
    #[serde(default, skip_serializing_if = "is_default")]
    pub alternate: bool,
    /// The folder relative paths of the output are from (a click on
    /// `src/a.rs:3` opens it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<std::path::PathBuf>,
    /// A text marked wherever it is on screen (a search).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub highlight: String,
    /// Its height in pixels (none: all the room left). Ardoise 2.11.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u16>,
    /// What a search found on the visible lines. With any, they are marked
    /// instead of `highlight`. Ardoise 2.16, as the fields below.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<ScreenMark>,
    /// The number of the first visible line, counted since the program
    /// started: it names a line even as the text moves. With it, the plugin
    /// keeps the selection (see [`ScreenInput::Select`]), which can then be
    /// longer than the screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<u64>,
    /// For each visible line, whether it goes on in the next one (a long
    /// line wrapped).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrapped: Vec<bool>,
    /// What is selected, as the plugin keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<ScreenSelection>,
    /// When it changes (and is not 0), the screen takes the keyboard: a
    /// terminal just opened or chosen.
    #[serde(default, skip_serializing_if = "is_default")]
    pub focus: u64,
    /// The family of its font, which must be installed and of fixed width
    /// (none: the editor's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// The size of its text in pixels (none: the usual one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<u16>,
    /// What the right click offers after Copy and Paste, which are the
    /// editor's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<ScreenAction>,
}

/// Cells of a visible line a search found: columns `start` to `end`, the end
/// excluded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenMark {
    pub row: u16,
    pub start: u16,
    pub end: u16,
    /// The one the search stands on.
    #[serde(default, skip_serializing_if = "is_default")]
    pub current: bool,
}

/// A selection, from a cell to another, both included: (line, column), the
/// lines numbered as [`Screen::top`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenSelection {
    pub from: (u64, u16),
    pub to: (u64, u16),
    /// What it holds, lines that were wrapped put back together.
    pub text: String,
}

/// An entry of the menu of a screen: `ui/event` with `action` when chosen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenAction {
    pub label: String,
    pub action: String,
    /// Its shortcut while the screen has the keyboard: a letter, with
    /// Ctrl+Shift (Cmd on macOS; not `c` nor `v`, which copy and paste), or
    /// `PageUp` / `PageDown`, with Ctrl.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A line above it, which starts a group.
    #[serde(default, skip_serializing_if = "is_default")]
    pub separated: bool,
}

/// Cells of a line that look the same, from column `col`. A wide glyph
/// (two columns) is a run of its own, with `wide`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub col: u16,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg: Option<TermColor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg: Option<TermColor>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub underline: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub dim: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub inverse: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub wide: bool,
}

/// A color of a terminal: one of its 256 (the first 16 follow the theme of
/// the editor), or an exact one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TermColor {
    Idx(u8),
    Rgb(u8, u8, u8),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseMode {
    #[default]
    None,
    Press,
    PressRelease,
    ButtonMotion,
    AnyMotion,
}

/// What a screen sends back, as the `value` of its `ui/event`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScreenInput {
    /// Bytes to write to the program: keys, a paste, the mouse.
    Input { bytes: Vec<u8> },
    /// The screen has room for this grid.
    Resize { rows: u16, cols: u16 },
    /// The wheel over the history: lines up (positive) or down.
    Scroll { lines: i32 },
    /// Cells were selected, both ends included, with the lines numbered as
    /// [`Screen::top`] (a screen that gives it). Ardoise 2.16.
    Select { from: (u64, u16), to: (u64, u16) },
    /// Nothing is selected any more.
    Deselect,
}

impl ScreenInput {
    /// What a screen sent, from the value of its event.
    pub fn from_event(event: &crate::protocol::UiEvent) -> Option<Self> {
        serde_json::from_value(event.value.clone()?).ok()
    }
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

fn is_true(value: &bool) -> bool {
    *value
}

fn yes() -> bool {
    true
}

fn half() -> f32 {
    0.5
}

// ─── Builders ─────────────────────────────────────────────────────────────

pub fn column(children: impl IntoIterator<Item = Node>) -> Node {
    Node::Column {
        children: children.into_iter().collect(),
        spacing: None,
        padding: None,
        width: None,
    }
}

pub fn row(children: impl IntoIterator<Item = Node>) -> Node {
    Node::Row {
        children: children.into_iter().collect(),
        spacing: None,
        top: false,
    }
}

pub fn text(text: impl Into<String>) -> Node {
    Node::Text {
        text: text.into(),
        style: TextStyle::Normal,
        icon: None,
    }
}

pub fn button(label: impl Into<String>, action: impl Into<String>) -> Node {
    Node::Button {
        label: label.into(),
        action: action.into(),
        style: ButtonStyle::Outline,
        enabled: true,
        key: None,
        icon: None,
        tooltip: None,
        show_label: false,
        badge: None,
        active: false,
        menu: Vec::new(),
    }
}

pub fn input(
    id: impl Into<String>,
    value: impl Into<String>,
    placeholder: impl Into<String>,
) -> Node {
    Node::Input {
        id: id.into(),
        value: value.into(),
        placeholder: placeholder.into(),
        submit: None,
        secret: false,
        width: None,
        focus: false,
        submit_back: None,
        cancel: None,
        browse: None,
        icon: None,
    }
}

pub fn tabs(id: impl Into<String>, items: impl IntoIterator<Item = Item>) -> Node {
    Node::Tabs {
        id: id.into(),
        items: items.into_iter().collect(),
        selected: None,
    }
}

pub fn tiles(id: impl Into<String>, items: impl IntoIterator<Item = Item>) -> Node {
    Node::Tiles {
        id: id.into(),
        items: items.into_iter().collect(),
        selected: None,
    }
}

pub fn footer(start: impl IntoIterator<Item = Node>, end: impl IntoIterator<Item = Node>) -> Node {
    Node::Footer {
        start: start.into_iter().collect(),
        end: end.into_iter().collect(),
    }
}

/// Its children in a bordered card.
pub fn card(children: impl IntoIterator<Item = Node>) -> Node {
    Node::Card {
        children: children.into_iter().collect(),
        spacing: None,
    }
}

/// A short upright line between parts of a row (see [`Node::Divider`]).
pub fn divider() -> Node {
    Node::Divider
}

/// Children side by side in one frame (see [`Node::Group`]).
pub fn group(children: impl IntoIterator<Item = Node>) -> Node {
    Node::Group {
        children: children.into_iter().collect(),
    }
}

pub fn badge(text: impl Into<String>, tone: Tone) -> Node {
    Node::Badge {
        text: text.into(),
        tone,
    }
}

pub fn switch(id: impl Into<String>, checked: bool) -> Node {
    Node::Switch {
        id: id.into(),
        checked,
        enabled: true,
    }
}

pub fn radios(id: impl Into<String>, items: impl IntoIterator<Item = Item>) -> Node {
    Node::Radios {
        id: id.into(),
        items: items.into_iter().collect(),
        selected: None,
    }
}

pub fn notice(text: impl Into<String>, tone: Tone) -> Node {
    Node::Notice {
        text: text.into(),
        tone,
    }
}

pub fn help(title: impl Into<String>, text: impl Into<String>) -> Node {
    Node::Help {
        title: title.into(),
        text: text.into(),
    }
}

pub fn checkbox(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Node {
    Node::Checkbox {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

pub fn select(
    id: impl Into<String>,
    options: impl IntoIterator<Item = impl Into<String>>,
    selected: Option<String>,
) -> Node {
    Node::Select {
        id: id.into(),
        options: options.into_iter().map(Into::into).collect(),
        selected,
        placeholder: String::new(),
        monospace_fonts: false,
        width: None,
        tone: None,
    }
}

pub fn list(id: impl Into<String>, items: impl IntoIterator<Item = Item>) -> Node {
    Node::List {
        id: id.into(),
        items: items.into_iter().collect(),
        selected: None,
    }
}

pub fn tree(id: impl Into<String>, items: impl IntoIterator<Item = TreeItem>) -> Node {
    Node::Tree {
        id: id.into(),
        items: items.into_iter().collect(),
    }
}

pub fn item(id: impl Into<String>, label: impl Into<String>) -> Item {
    Item {
        id: id.into(),
        label: label.into(),
        detail: None,
        icon: None,
        badge: None,
        dim: false,
        menu: Vec::new(),
        note: None,
    }
}

pub fn tree_item(id: impl Into<String>, label: impl Into<String>) -> TreeItem {
    TreeItem {
        id: id.into(),
        label: label.into(),
        detail: None,
        icon: None,
        children: Vec::new(),
        expandable: false,
        expanded: false,
        menu: Vec::new(),
        check: None,
        status: None,
        selected: false,
        strong: false,
        tools: Vec::new(),
        tint: None,
        badge: None,
    }
}

pub fn editor(
    id: impl Into<String>,
    value: impl Into<String>,
    language: impl Into<String>,
) -> Node {
    Node::Editor {
        id: id.into(),
        value: value.into(),
        language: language.into(),
        read_only: false,
        height: None,
        completion: false,
        regions: Vec::new(),
        mark: None,
        selection: None,
        submit: None,
        triggers: Vec::new(),
        resize: None,
        attach: None,
        line: false,
        placeholder: String::new(),
        tint: None,
    }
}

/// A text in Markdown.
pub fn markdown(text: impl Into<String>) -> Node {
    Node::Markdown { text: text.into() }
}

pub fn separator() -> Node {
    Node::Separator
}

pub fn fill() -> Node {
    Node::Fill
}

pub fn space(height: f32) -> Node {
    Node::Space { height }
}

/// A diff of one file (a unified patch), side by side.
pub fn diff(id: impl Into<String>, patch: impl Into<String>) -> Node {
    Node::Diff {
        id: id.into(),
        patch: patch.into(),
        rollback: None,
        mode: crate::protocol::DiffMode::Plain,
        stage: None,
        files: None,
        navigate: None,
        ignore_blanks: false,
        context: None,
        options: None,
        badge: None,
        file: None,
        notes: Vec::new(),
        comment: None,
        line: None,
    }
}

/// A history of commits with its graph (see [`Node::Commits`]).
pub fn commits(id: impl Into<String>, rows: impl IntoIterator<Item = CommitRow>) -> Node {
    Node::Commits {
        id: id.into(),
        rows: rows.into_iter().collect(),
        selected: None,
        menu: Vec::new(),
        marked: Vec::new(),
        reorder: false,
    }
}

/// Two parts side by side, the first taking `ratio` of the width.
pub fn split(first: Node, second: Node, ratio: f32) -> Node {
    Node::Split {
        first: Box::new(first),
        second: Box::new(second),
        vertical: false,
        ratio,
        id: None,
    }
}

/// Two parts one above the other, the first taking `ratio` of the height.
pub fn split_vertical(first: Node, second: Node, ratio: f32) -> Node {
    Node::Split {
        first: Box::new(first),
        second: Box::new(second),
        vertical: true,
        ratio,
        id: None,
    }
}

pub fn scroll(child: Node) -> Node {
    Node::Scroll {
        child: Box::new(child),
        bottom: false,
        height: None,
    }
}

pub fn grid(
    id: impl Into<String>,
    columns: impl IntoIterator<Item = GridColumn>,
    rows: impl IntoIterator<Item = GridRow>,
) -> Grid {
    Grid {
        id: id.into(),
        columns: columns.into_iter().collect(),
        rows: rows.into_iter().collect(),
        ..Grid::default()
    }
}

/// A picture, from SVG text.
pub fn image(svg: impl Into<String>) -> Node {
    Node::Image {
        svg: svg.into(),
        height: None,
    }
}

/// A picture of the disk, at most this high.
pub fn picture(path: impl Into<std::path::PathBuf>, height: f32) -> Node {
    Node::Picture {
        path: path.into(),
        height,
    }
}

impl From<Grid> for Node {
    fn from(grid: Grid) -> Node {
        Node::Grid(Box::new(grid))
    }
}

impl Node {
    /// Room between the children of a column or a row.
    pub fn spacing(mut self, value: f32) -> Self {
        if let Node::Column { spacing, .. }
        | Node::Row { spacing, .. }
        | Node::Card { spacing, .. } = &mut self
        {
            *spacing = Some(value);
        }
        self
    }

    /// A switch that only shows a state.
    pub fn disabled(mut self) -> Self {
        if let Node::Switch { enabled, .. } = &mut self {
            *enabled = false;
        }
        self
    }

    /// The children of a row start at the top, not centered.
    pub fn top(mut self) -> Self {
        if let Node::Row { top, .. } = &mut self {
            *top = true;
        }
        self
    }

    /// An editor that is only read.
    pub fn read_only(mut self) -> Self {
        if let Node::Editor { read_only, .. } = &mut self {
            *read_only = true;
        }
        self
    }

    /// The height of an editor, a scroll or a picture, in pixels.
    pub fn height(mut self, value: f32) -> Self {
        match &mut self {
            Node::Editor { height, .. }
            | Node::Scroll { height, .. }
            | Node::Image { height, .. } => *height = Some(value),
            Node::Grid(grid) => grid.height = Some(value),
            _ => {}
        }
        self
    }

    /// An editor that asks the plugin what may come at the cursor.
    pub fn with_completion(mut self) -> Self {
        if let Node::Editor { completion, .. } = &mut self {
            *completion = true;
        }
        self
    }

    /// What the word at the cursor of an editor begins with for the plugin to
    /// be asked what may come (see [`Node::Editor::triggers`]).
    pub fn complete_after(mut self, characters: impl IntoIterator<Item = char>) -> Self {
        if let Node::Editor {
            completion,
            triggers,
            ..
        } = &mut self
        {
            *completion = true;
            *triggers = characters.into_iter().collect();
        }
        self
    }

    /// What dragging the top edge of an editor sends (see
    /// [`Node::Editor::resize`]).
    pub fn on_resize(mut self, action: impl Into<String>) -> Self {
        if let Node::Editor { resize, .. } = &mut self {
            *resize = Some(action.into());
        }
        self
    }

    /// What files given to an editor send (see [`Node::Editor::attach`]).
    pub fn on_attach(mut self, action: impl Into<String>) -> Self {
        if let Node::Editor { attach, .. } = &mut self {
            *attach = Some(action.into());
        }
        self
    }

    /// An editor of one line (see [`Node::Editor::line`]), `placeholder`
    /// shown while it is empty.
    pub fn one_line(mut self, hint: impl Into<String>) -> Self {
        if let Node::Editor {
            line, placeholder, ..
        } = &mut self
        {
            *line = true;
            *placeholder = hint.into();
        }
        self
    }

    /// An editor whose text is on this color (see [`Node::Editor::tint`]).
    pub fn tinted(mut self, color: [u8; 3]) -> Self {
        if let Node::Editor { tint, .. } = &mut self {
            *tint = Some(color);
        }
        self
    }

    /// A scroll that stays at the end as its child grows.
    pub fn stick_to_bottom(mut self) -> Self {
        if let Node::Scroll { bottom, .. } = &mut self {
            *bottom = true;
        }
        self
    }

    /// Room around a column.
    pub fn padding(mut self, value: f32) -> Self {
        if let Node::Column { padding, .. } = &mut self {
            *padding = Some(value);
        }
        self
    }

    /// The look of a text.
    pub fn style(mut self, value: TextStyle) -> Self {
        if let Node::Text { style, .. } = &mut self {
            *style = value;
        }
        self
    }

    /// The look of a button.
    pub fn button_style(mut self, value: ButtonStyle) -> Self {
        if let Node::Button { style, .. } = &mut self {
            *style = value;
        }
        self
    }

    /// A picto for a button (see [`Node::Button`]): its label becomes the
    /// tooltip and the accessible name.
    /// The picto of a button, a text (before it) or a field (inside it).
    pub fn icon(mut self, value: impl Into<String>) -> Self {
        if let Node::Button { icon, .. } | Node::Text { icon, .. } | Node::Input { icon, .. } =
            &mut self
        {
            *icon = Some(value.into());
        }
        self
    }

    /// With an icon, the label stays beside the picto.
    pub fn with_label(mut self) -> Self {
        if let Node::Button { show_label, .. } = &mut self {
            *show_label = true;
        }
        self
    }

    /// A small count on the corner of a button.
    pub fn count(mut self, text: impl Into<String>, tone: Tone) -> Self {
        if let Node::Button { badge, .. } = &mut self {
            *badge = Some(Badge {
                text: text.into(),
                tone,
            });
        }
        self
    }

    /// A split whose line can be dragged; the editor keeps the share chosen
    /// under this id.
    pub fn resizable(mut self, value: impl Into<String>) -> Self {
        if let Node::Split { id, .. } = &mut self {
            *id = Some(value.into());
        }
        self
    }

    /// The rows of a history picked together, and whether they can be
    /// picked with Ctrl and Shift and dragged (see [`Node::Commits`]).
    pub fn reorderable(mut self, picked: impl IntoIterator<Item = String>) -> Self {
        if let Node::Commits {
            marked, reorder, ..
        } = &mut self
        {
            *marked = picked.into_iter().collect();
            *reorder = true;
        }
        self
    }

    /// The menu of the rows of a history (see [`Node::Commits`]).
    pub fn row_menu(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        if let Node::Commits { menu, .. } = &mut self {
            *menu = items.into_iter().collect();
        }
        self
    }

    /// A button drawn lit.
    pub fn active(mut self, value: bool) -> Self {
        if let Node::Button { active, .. } = &mut self {
            *active = value;
        }
        self
    }

    /// The menu of a button (see [`Node::Button`]).
    pub fn dropdown(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        if let Node::Button { menu, .. } = &mut self {
            *menu = items.into_iter().collect();
        }
        self
    }

    /// What a diff is of, and the action its stage arrows send.
    pub fn diff_mode(mut self, value: crate::protocol::DiffMode, action: Option<String>) -> Self {
        if let Node::Diff { mode, stage, .. } = &mut self {
            *mode = value;
            *stage = action;
        }
        self
    }

    /// The pill of a diff that says what it is of.
    pub fn diff_badge(mut self, label: impl Into<String>, tone: Tone) -> Self {
        if let Node::Diff { badge, .. } = &mut self {
            *badge = Some(Badge {
                text: label.into(),
                tone,
            });
        }
        self
    }

    /// The file the right side of a diff is, as on the disk now: its
    /// problems are shown on it.
    pub fn diff_file(mut self, path: impl Into<std::path::PathBuf>) -> Self {
        if let Node::Diff { file, .. } = &mut self {
            *file = Some(path.into());
        }
        self
    }

    /// What is said of the lines of a diff, and the action a click on the
    /// number of a line sends.
    pub fn diff_notes(
        mut self,
        said: impl IntoIterator<Item = DiffNote>,
        action: impl Into<String>,
    ) -> Self {
        if let Node::Diff { notes, comment, .. } = &mut self {
            *notes = said.into_iter().collect();
            *comment = Some(action.into());
        }
        self
    }

    /// The line of a diff looked at.
    pub fn diff_line(mut self, value: Option<DiffLine>) -> Self {
        if let Node::Diff { line, .. } = &mut self {
            *line = value;
        }
        self
    }

    /// The file a diff shows among `count`, and the action of its arrows.
    pub fn diff_files(mut self, at: usize, count: usize, action: impl Into<String>) -> Self {
        if let Node::Diff {
            files, navigate, ..
        } = &mut self
        {
            *files = Some((at, count));
            *navigate = Some(action.into());
        }
        self
    }

    /// The reading options of a diff, and the action that changes them.
    pub fn diff_options(mut self, blanks: bool, lines: u32, action: impl Into<String>) -> Self {
        if let Node::Diff {
            ignore_blanks,
            context,
            options,
            ..
        } = &mut self
        {
            *ignore_blanks = blanks;
            *context = Some(lines);
            *options = Some(action.into());
        }
        self
    }

    /// The arrows of a diff put a block back: they send this action.
    pub fn on_rollback(mut self, action: impl Into<String>) -> Self {
        if let Node::Diff { rollback, .. } = &mut self {
            *rollback = Some(action.into());
        }
        self
    }

    /// A folder button inside a field: it sends this action.
    pub fn browse(mut self, action: impl Into<String>) -> Self {
        if let Node::Input { browse, .. } = &mut self {
            *browse = Some(action.into());
        }
        self
    }

    /// The tooltip of a button, in place of its label.
    pub fn tooltip(mut self, value: impl Into<String>) -> Self {
        if let Node::Button { tooltip, .. } = &mut self {
            *tooltip = Some(value.into());
        }
        self
    }

    /// The key that presses a button while its panel has the keyboard.
    pub fn key(mut self, value: impl Into<String>) -> Self {
        if let Node::Button { key, .. } = &mut self {
            *key = Some(value.into());
        }
        self
    }

    /// The spans of lines of an editor, the one of the cursor framed.
    pub fn regions(mut self, value: impl IntoIterator<Item = [usize; 2]>) -> Self {
        if let Node::Editor { regions, .. } = &mut self {
            *regions = value.into_iter().collect();
        }
        self
    }

    /// A word of an editor underlined in red.
    pub fn mark(mut self, value: EditorMark) -> Self {
        if let Node::Editor { mark, .. } = &mut self {
            *mark = Some(value);
        }
        self
    }

    /// Where the cursor of an editor goes (when it differs from before).
    pub fn selection(mut self, value: EditorSelection) -> Self {
        if let Node::Editor { selection, .. } = &mut self {
            *selection = Some(value);
        }
        self
    }

    /// A button that does nothing when `false`.
    pub fn enabled(mut self, value: bool) -> Self {
        if let Node::Button { enabled, .. } = &mut self {
            *enabled = value;
        }
        self
    }

    /// What Enter sends in a field, or in an editor (see
    /// [`Node::Editor::submit`]).
    pub fn on_submit(mut self, action: impl Into<String>) -> Self {
        if let Node::Input { submit, .. } | Node::Editor { submit, .. } = &mut self {
            *submit = Some(action.into());
        }
        self
    }

    /// A field takes the keyboard when it appears.
    pub fn focused(mut self) -> Self {
        if let Node::Input { focus, .. } = &mut self {
            *focus = true;
        }
        self
    }

    /// What Shift+Enter sends in a field.
    pub fn on_submit_back(mut self, action: impl Into<String>) -> Self {
        if let Node::Input { submit_back, .. } = &mut self {
            *submit_back = Some(action.into());
        }
        self
    }

    /// What Escape sends in a field.
    pub fn on_cancel(mut self, action: impl Into<String>) -> Self {
        if let Node::Input { cancel, .. } = &mut self {
            *cancel = Some(action.into());
        }
        self
    }

    /// Hides what is typed in a field.
    pub fn secret(mut self) -> Self {
        if let Node::Input { secret, .. } = &mut self {
            *secret = true;
        }
        self
    }

    /// Offers the installed fixed-width fonts too, in a choice.
    pub fn with_monospace_fonts(mut self) -> Self {
        if let Node::Select {
            monospace_fonts, ..
        } = &mut self
        {
            *monospace_fonts = true;
        }
        self
    }

    /// Writes the option chosen in a tone (see [`Node::Select::tone`]).
    pub fn tone(mut self, value: Tone) -> Self {
        if let Node::Select { tone, .. } = &mut self {
            *tone = Some(value);
        }
        self
    }

    /// The text shown in an empty choice.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        if let Node::Select { placeholder, .. } = &mut self {
            *placeholder = value.into();
        }
        self
    }

    /// The row of a list (the tab, the tile) that is marked as selected.
    pub fn selected(mut self, value: impl Into<String>) -> Self {
        if let Node::List { selected, .. }
        | Node::Tabs { selected, .. }
        | Node::Radios { selected, .. }
        | Node::Commits { selected, .. }
        | Node::Tiles { selected, .. } = &mut self
        {
            *selected = Some(value.into());
        }
        self
    }

    /// The width of a field, a choice or a column, in pixels.
    pub fn width(mut self, value: f32) -> Self {
        if let Node::Input { width, .. } | Node::Select { width, .. } | Node::Column { width, .. } =
            &mut self
        {
            *width = Some(value);
        }
        self
    }
}

impl Item {
    /// Draws the row dimmed.
    pub fn dimmed(mut self) -> Self {
        self.dim = true;
        self
    }

    /// A pill at the right of the row.
    pub fn badge(mut self, text: impl Into<String>, tone: Tone) -> Self {
        self.badge = Some(Badge {
            text: text.into(),
            tone,
        });
        self
    }

    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    /// Its context menu.
    pub fn menu(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.menu = items.into_iter().collect();
        self
    }

    /// A second line under the label.
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }
}

impl TreeItem {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    pub fn children(mut self, value: impl IntoIterator<Item = TreeItem>) -> Self {
        self.children = value.into_iter().collect();
        self
    }

    /// Shows a chevron before the children are known.
    pub fn expandable(mut self) -> Self {
        self.expandable = true;
        self
    }

    pub fn expanded(mut self, value: bool) -> Self {
        self.expanded = value;
        self
    }

    /// Its context menu.
    pub fn menu(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.menu = items.into_iter().collect();
        self
    }

    /// A box before the label.
    pub fn check(mut self, value: Check) -> Self {
        self.check = Some(value);
        self
    }

    /// A pill at the right edge of the row.
    pub fn badge(mut self, text: impl Into<String>, tone: Tone) -> Self {
        self.badge = Some(Badge {
            text: text.into(),
            tone,
        });
        self
    }

    /// A letter at the right of the row.
    pub fn status(mut self, text: impl Into<String>, tone: Tone) -> Self {
        self.status = Some(Badge {
            text: text.into(),
            tone,
        });
        self
    }

    /// The label in bold.
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    /// Small buttons at the right of the row.
    pub fn tools(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.tools = items.into_iter().collect();
        self
    }

    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }

    /// The row and those under it on this color (see [`TreeItem::tint`]).
    pub fn tint(mut self, color: [u8; 3]) -> Self {
        self.tint = Some(color);
        self
    }
}

impl MenuItem {
    pub fn new(label: impl Into<String>, action: impl Into<String>) -> Self {
        MenuItem {
            label: label.into(),
            action: action.into(),
            enabled: true,
            key: None,
            icon: None,
            danger: false,
            separator: false,
        }
    }

    /// A line between two groups of a menu.
    pub fn separator() -> Self {
        MenuItem {
            separator: true,
            ..MenuItem::new("", "")
        }
    }

    /// A picto before the label.
    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    /// Drawn in red: what cannot be undone.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }

    /// The key that does it (see [`MenuItem::key`]).
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nodes_of_a_settings_page_travel_as_they_are_and_old_items_still_read() {
        let page = column([
            card([
                row([
                    switch("on", true),
                    text("ESLint"),
                    badge("found", Tone::Good),
                ]),
                notice("Not installed", Tone::Warn),
                help("Title", "What it does"),
            ]),
            radios("mode", [item("auto", "Automatic").detail("By itself")]).selected("auto"),
            list("lang", [item("py", "Python").badge("Auto", Tone::Quiet)]),
            text("TOOLS").style(TextStyle::Caption),
        ]);
        let json = serde_json::to_string(&page).unwrap();
        assert_eq!(serde_json::from_str::<Node>(&json).unwrap(), page);
        // An item written before pills have none.
        let old: Item = serde_json::from_str(r#"{"id": "a", "label": "A"}"#).unwrap();
        assert_eq!(old.badge, None);
        // A switch only showing a state says so.
        let shown = serde_json::to_string(&switch("x", false).disabled()).unwrap();
        assert!(shown.contains("\"enabled\":false"), "{shown}");
        assert!(!serde_json::to_string(&switch("x", false))
            .unwrap()
            .contains("enabled"));
    }
    use serde_json::json;

    #[test]
    fn nodes_are_plain_json() {
        let view = column([
            text("Hi").style(TextStyle::Heading),
            button("Go", "go"),
            input("name", "", "Name").on_submit("go"),
        ])
        .spacing(8.0);
        assert_eq!(
            serde_json::to_value(&view).unwrap(),
            json!({
                "type": "column",
                "spacing": 8.0,
                "children": [
                    {"type": "text", "text": "Hi", "style": "heading"},
                    {"type": "button", "label": "Go", "action": "go"},
                    {"type": "input", "id": "name", "value": "", "placeholder": "Name", "submit": "go"},
                ]
            })
        );
    }

    #[test]
    fn a_screen_and_its_input_are_plain_json() {
        let node = Node::Screen(Box::new(Screen {
            id: "t".into(),
            size: (2, 4),
            lines: vec![vec![Run {
                col: 0,
                text: "ls".into(),
                fg: Some(TermColor::Idx(2)),
                ..Run::default()
            }]],
            cursor: Some((0, 2)),
            ..Screen::default()
        }));
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["type"], "screen");
        assert_eq!(json["lines"][0][0]["fg"], json!({"idx": 2}));
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), node);
        let input: ScreenInput =
            serde_json::from_value(json!({"kind": "resize", "rows": 3, "cols": 9})).unwrap();
        assert_eq!(input, ScreenInput::Resize { rows: 3, cols: 9 });
    }

    #[test]
    fn markdown_and_an_editor_that_sends_are_plain_json() {
        let node = column([markdown("# Hi"), editor("e", "", "").on_submit("send")]);
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(
            json["children"][0],
            json!({"type": "markdown", "text": "# Hi"})
        );
        assert_eq!(json["children"][1]["submit"], "send");
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), node);
        // Left out when not said.
        let plain = serde_json::to_value(editor("e", "", "")).unwrap();
        for key in [
            "submit",
            "triggers",
            "resize",
            "attach",
            "line",
            "placeholder",
        ] {
            assert!(plain.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn an_editor_of_one_line_says_so_with_its_hint() {
        let field = editor("where", "", "sql")
            .with_completion()
            .on_submit("apply")
            .one_line("price > 10");
        let json = serde_json::to_value(&field).unwrap();
        assert_eq!(
            json,
            json!({"type": "editor", "id": "where", "value": "", "language": "sql",
                   "completion": true, "submit": "apply", "line": true,
                   "placeholder": "price > 10"})
        );
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), field);
        let tinted = serde_json::to_value(editor("e", "", "").tinted([1, 2, 3])).unwrap();
        assert_eq!(tinted["tint"], json!([1, 2, 3]));
        let row = serde_json::to_value(tree_item("a", "A").tint([4, 5, 6])).unwrap();
        assert_eq!(row["tint"], json!([4, 5, 6]));
        assert!(serde_json::to_value(tree_item("a", "A"))
            .unwrap()
            .get("tint")
            .is_none());
        // What an older plugin sent still reads.
        let old: Node =
            serde_json::from_value(json!({"type": "editor", "id": "e", "value": ""})).unwrap();
        assert_eq!(old, editor("e", "", ""));
    }

    #[test]
    fn a_field_that_takes_files_and_a_picture_are_plain_json() {
        let field = editor("e", "", "")
            .complete_after(['/', '@'])
            .on_resize("tall")
            .on_attach("files");
        let node = column([field, picture("/tmp/a.png", 60.0)]);
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(
            json["children"][0],
            json!({"type": "editor", "id": "e", "value": "", "completion": true,
                   "triggers": ["/", "@"], "resize": "tall", "attach": "files"})
        );
        assert_eq!(
            json["children"][1],
            json!({"type": "picture", "path": "/tmp/a.png", "height": 60.0})
        );
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), node);
        let event = crate::protocol::UiEvent {
            panel: "p".into(),
            action: "files".into(),
            value: Some(json!({"files": ["/tmp/a.png"]})),
        };
        let given = Attached::from_event(&event).unwrap();
        assert_eq!(given.files, [std::path::PathBuf::from("/tmp/a.png")]);
    }

    #[test]
    fn what_is_left_out_takes_its_default() {
        let node: Node =
            serde_json::from_value(json!({"type": "button", "label": "A", "action": "a"})).unwrap();
        assert_eq!(node, button("A", "a"));
        let node: Node = serde_json::from_value(json!({
            "type": "tree", "id": "t",
            "items": [{"id": "1", "label": "One", "children": [{"id": "2", "label": "Two"}]}]
        }))
        .unwrap();
        assert_eq!(
            node,
            tree(
                "t",
                [tree_item("1", "One").children([tree_item("2", "Two")])]
            )
        );
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_grid_goes_as_json_and_its_events_come_back() {
        let mut g = grid(
            "rows",
            [GridColumn {
                name: "id".into(),
                detail: "int".into(),
                ..GridColumn::default()
            }],
            [GridRow {
                cells: vec![GridCell {
                    text: "1".into(),
                    ..GridCell::default()
                }],
                state: RowState::Edited,
            }],
        );
        g.menu.push(MenuItem::new("Copy", "copy").key("F4"));
        // What a column leaves out of the menu goes with it, none by default.
        assert!(serde_json::to_value(&g.columns[0])
            .unwrap()
            .get("menu_off")
            .is_none());
        g.columns[0].menu_off.push("pick".into());
        assert_eq!(
            serde_json::to_value(&g.columns[0]).unwrap()["menu_off"],
            json!(["pick"])
        );
        // On its first page, no number to say: left out.
        assert!(serde_json::to_value(Node::from(g.clone()))
            .unwrap()
            .get("first_row")
            .is_none());
        g.first_row = 500;
        let node: Node = g.into();
        let node = node.height(200.0);
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["type"], "grid");
        assert_eq!(json["rows"][0]["state"], "edited");
        assert_eq!(json["height"], 200.0);
        assert!(json["menu"][0].get("enabled").is_none(), "true is left out");
        assert_eq!(json["menu"][0]["key"], "F4");
        assert_eq!(json["first_row"], 500);
        let back: Node = serde_json::from_value(json).unwrap();
        assert_eq!(back, node);
        let event = crate::protocol::UiEvent {
            panel: "p".into(),
            action: "rows".into(),
            value: Some(serde_json::json!({"kind": "select", "anchor": [0, 1], "cursor": [2, 1]})),
        };
        assert_eq!(
            GridEvent::from_event(&event),
            Some(GridEvent::Select {
                anchor: (0, 1),
                cursor: (2, 1)
            })
        );
        // A scroll and a picture take a height too.
        assert_eq!(
            serde_json::to_value(scroll(text("x")).height(10.0)).unwrap()["height"],
            10.0
        );
        assert_eq!(
            serde_json::to_value(image("<svg/>")).unwrap()["type"],
            "image"
        );
    }

    #[test]
    fn a_button_with_a_picto_goes_as_json_and_back_and_without_one_is_as_before() {
        let plain = serde_json::to_value(button("Save", "save")).unwrap();
        assert!(plain.get("icon").is_none() && plain.get("tooltip").is_none());
        let old: Node =
            serde_json::from_str(r#"{"type":"button","label":"Save","action":"save"}"#).unwrap();
        assert_eq!(old, button("Save", "save"));
        let node = button("Refresh", "refresh")
            .icon("refresh-cw")
            .tooltip("Reload the tree");
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["icon"], "refresh-cw");
        assert_eq!(json["tooltip"], "Reload the tree");
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), node);
        let labelled = button("Add", "add").icon("plus").with_label();
        let json = serde_json::to_value(&labelled).unwrap();
        assert_eq!(json["show_label"], true);
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), labelled);
        assert!(plain.get("show_label").is_none());
        // A button, a text and a field take a picto; a column does not.
        assert_eq!(column([]).icon("plus"), column([]));
        // A choice takes a width as a field does.
        let picked = select("s", ["a"], None).width(120.0);
        assert!(serde_json::to_string(&picked)
            .unwrap()
            .contains("\"width\":120.0"));
        let titled = serde_json::to_value(text("main").icon("git-branch")).unwrap();
        assert_eq!(titled["icon"], "git-branch");
        assert!(serde_json::to_value(text("x"))
            .unwrap()
            .get("icon")
            .is_none());
    }

    #[test]
    fn tabs_tiles_footers_and_the_width_of_a_field_go_as_json_and_back() {
        let node = column([
            tabs("tabs", [item("a", "A"), item("b", "B")]).selected("b"),
            tiles("kind", [item("pg", "PostgreSQL").icon("database")]).selected("pg"),
            input("port", "5432", "").width(110.0),
            footer(
                [button("Test", "test").icon("zap")],
                [button("Cancel", "cancel"), button("Save", "save")],
            ),
        ]);
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["children"][0]["type"], "tabs");
        assert_eq!(json["children"][0]["selected"], "b");
        assert_eq!(json["children"][1]["items"][0]["icon"], "database");
        assert_eq!(json["children"][2]["width"], 110.0);
        assert_eq!(
            serde_json::to_value(column([text("a")]).width(90.0)).unwrap()["width"],
            90.0
        );
        assert_eq!(json["children"][3]["end"][1]["action"], "save");
        assert_eq!(serde_json::to_value(fill()).unwrap()["type"], "fill");
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), node);
        // A field without a width goes as before.
        assert!(serde_json::to_value(input("a", "", ""))
            .unwrap()
            .get("width")
            .is_none());
    }

    #[test]
    fn keys_menus_frames_marks_and_selections_go_as_json_and_back() {
        let node = column([
            button("Copy SQL", "copy").key("Ctrl+C"),
            tree(
                "tree",
                [tree_item("a", "A").menu([
                    MenuItem::new("Rename", "rename").key("F2"),
                    MenuItem::new("Delete", "delete").enabled(false),
                ])],
            ),
            editor("sql", "select 1;\nselect 2;", "sql")
                .regions([[0, 0], [1, 1]])
                .mark(EditorMark {
                    line: 1,
                    column: 7,
                    len: 1,
                })
                .selection(EditorSelection {
                    anchor: EditorPos { line: 0, column: 0 },
                    cursor: EditorPos { line: 0, column: 6 },
                }),
        ]);
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["children"][0]["key"], "Ctrl+C");
        let menu = &json["children"][1]["items"][0]["menu"];
        assert_eq!(menu[0]["key"], "F2");
        assert_eq!(menu[1]["enabled"], false);
        let editor = &json["children"][2];
        assert_eq!(editor["regions"], json!([[0, 0], [1, 1]]));
        assert_eq!(editor["mark"]["len"], 1);
        assert_eq!(editor["selection"]["cursor"]["column"], 6);
        let back: Node = serde_json::from_value(json).unwrap();
        assert_eq!(back, node);
        // Left out when not set.
        let plain = serde_json::to_value(editor_plain()).unwrap();
        for absent in ["regions", "mark", "selection"] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
        let plain = serde_json::to_value(button("b", "b")).unwrap();
        assert!(plain.get("key").is_none());
    }

    fn editor_plain() -> Node {
        editor("e", "", "")
    }

    #[test]
    fn a_search_field_and_the_menu_of_a_screen_travel_and_stay_optional() {
        let plain = serde_json::to_value(input("q", "", "")).unwrap();
        for key in ["focus", "submit_back", "cancel"] {
            assert!(plain.get(key).is_none(), "{key}");
        }
        let search = input("q", "a", "")
            .focused()
            .on_submit("older")
            .on_submit_back("newer")
            .on_cancel("close");
        let json = serde_json::to_value(&search).unwrap();
        assert_eq!(json["submit_back"], "newer");
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), search);
        let screen = Screen {
            marks: vec![ScreenMark {
                row: 1,
                start: 2,
                end: 5,
                current: true,
            }],
            top: Some(7),
            wrapped: vec![true, false],
            selection: Some(ScreenSelection {
                from: (7, 0),
                to: (8, 3),
                text: "abc".into(),
            }),
            focus: 2,
            font: Some("Fira Code".into()),
            font_size: Some(15),
            menu: vec![ScreenAction {
                label: "Find".into(),
                action: "search".into(),
                key: Some("f".into()),
                separated: true,
            }],
            ..Screen::default()
        };
        let json = serde_json::to_value(&screen).unwrap();
        assert_eq!(serde_json::from_value::<Screen>(json).unwrap(), screen);
        let fonts = select("font", ["Default"], None).with_monospace_fonts();
        let json = serde_json::to_value(&fonts).unwrap();
        assert_eq!(json["monospace_fonts"], true);
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), fonts);
        let plain = serde_json::to_value(select("s", ["a"], None)).unwrap();
        assert!(plain.get("monospace_fonts").is_none());
    }

    #[test]
    fn a_diff_node_carries_its_patch_and_the_action_of_its_arrows() {
        let node = diff("d", "--- a\n+++ b\n@@ -1 +1 @@\n-x\n+y\n").on_rollback("back");
        let json = serde_json::to_string(&node).unwrap();
        assert!(
            json.contains("\"type\":\"diff\"") && json.contains("\"rollback\":\"back\""),
            "{json}"
        );
        let back: Node = serde_json::from_str(&json).unwrap();
        assert_eq!(back, node);
        // Without the action, nothing is said of it.
        assert!(!serde_json::to_string(&diff("d", ""))
            .unwrap()
            .contains("rollback"));
    }

    #[test]
    fn what_is_said_of_the_lines_of_a_diff_travels() {
        let note = DiffNote {
            line: 3,
            old: true,
            text: "ada: why?".into(),
            tone: Tone::Info,
        };
        let node = diff("d", "")
            .diff_notes([note.clone()], "say")
            .diff_line(Some(DiffLine { line: 3, old: true }));
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["comment"], "say");
        assert_eq!(json["notes"][0]["line"], 3);
        assert_eq!(json["line"]["old"], true);
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), node);
        // A diff nothing is said of is sent as before.
        let plain = serde_json::to_string(&diff("d", "")).unwrap();
        assert!(!plain.contains("notes") && !plain.contains("comment"));
    }

    #[test]
    fn the_nodes_of_the_git_panel_travel_and_old_ones_still_read() {
        use crate::protocol::DiffMode;
        let page = column([
            button("Push", "push")
                .icon("upload")
                .count("↑65", Tone::Accent)
                .active(true)
                .dropdown([MenuItem::new("Force with lease", "push_force")]),
            split(
                tree(
                    "files",
                    [tree_item("a", "a.rs")
                        .check(Check::Mixed)
                        .status("M", Tone::Warn)
                        .selected(true)],
                ),
                diff("d", "")
                    .diff_mode(DiffMode::Unstaged, Some("stage".into()))
                    .diff_files(1, 26, "file")
                    .diff_options(true, 3, "opts"),
                0.3,
            ),
            list(
                "log",
                [item("c1", "fix").menu([MenuItem::new("Copy", "copy")])],
            ),
        ]);
        let json = serde_json::to_string(&page).unwrap();
        let back: Node = serde_json::from_str(&json).unwrap();
        assert_eq!(back, page);
        for word in [
            "\"mixed\"",
            "\"unstaged\"",
            "\"ratio\":0.3",
            "\"active\":true",
        ] {
            assert!(json.contains(word), "{word} in {json}");
        }
        // What an older plugin sends still reads, with the new fields empty.
        let old: Node = serde_json::from_str(
            r#"{"type":"split","first":{"type":"separator"},"second":{"type":"separator"}}"#,
        )
        .unwrap();
        assert!(matches!(old, Node::Split { ratio, .. } if ratio == 0.5));
        let old: Node =
            serde_json::from_str(r#"{"type":"button","label":"Go","action":"go"}"#).unwrap();
        assert!(matches!(old, Node::Button { active: false, ref menu, .. } if menu.is_empty()));
    }

    #[test]
    fn a_history_travels_with_its_graph() {
        let node = commits(
            "log",
            [CommitRow {
                id: "a1".into(),
                subject: "fix".into(),
                refs: vec![Badge {
                    text: "main".into(),
                    tone: Tone::Accent,
                }],
                graph: GraphCell {
                    lane: 1,
                    color: 2,
                    through: vec![(0, 0)],
                    from_above: vec![(1, 2)],
                    to_below: vec![(1, 2), (2, 3)],
                },
                ..CommitRow::default()
            }],
        )
        .selected("a1")
        .row_menu([MenuItem::new("Copy the hash", "log:copy")]);
        let json = serde_json::to_string(&node).unwrap();
        assert!(
            json.contains("\"type\":\"commits\"") && json.contains("\"to_below\":[[1,2],[2,3]]")
        );
        assert_eq!(serde_json::from_str::<Node>(&json).unwrap(), node);
    }

    #[test]
    fn a_tree_row_can_carry_a_badge_at_its_right_and_old_rows_still_read() {
        let row = tree_item("r", "GET users").badge("GET", Tone::Good);
        let json = serde_json::to_string(&row).unwrap();
        assert!(json.contains("\"badge\":{\"text\":\"GET\",\"tone\":\"good\"}"));
        let back: TreeItem = serde_json::from_str(&json).unwrap();
        assert_eq!(back, row);
        let old: TreeItem = serde_json::from_str("{\"id\":\"a\",\"label\":\"b\"}").unwrap();
        assert_eq!(old.badge, None);
    }

    #[test]
    fn a_select_a_column_and_a_tone_can_carry_what_2_26_adds() {
        let n = select("m", ["GET"], Some("GET".into())).tone(Tone::Danger);
        let v = serde_json::to_value(&n).unwrap();
        assert_eq!(v["tone"], "danger");
        // Old nodes still read, and say nothing of what is not set.
        let old: Node = serde_json::from_value(
            serde_json::json!({"type": "select", "id": "m", "options": ["a"]}),
        )
        .unwrap();
        assert!(matches!(old, Node::Select { tone: None, .. }));
        let c: GridColumn =
            serde_json::from_value(serde_json::json!({"name": "n", "mono": true})).unwrap();
        assert!(c.mono);
        assert!(!serde_json::to_string(&GridColumn::default())
            .unwrap()
            .contains("mono"));
        assert!(!serde_json::to_string(&Grid::default())
            .unwrap()
            .contains("plain"));
    }
}
