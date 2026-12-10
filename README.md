# ardoise-plugin

Write plugins for [Ardoise Editor](https://github.com/ardoise-editor/ardoise).

A plugin is a program with a `plugin.json` beside it. The editor starts it
and they talk [JSON-RPC 2.0](https://www.jsonrpc.org/specification) over its
standard input and output, framed as in the Language Server Protocol
(`Content-Length: <bytes>\r\n\r\n<json>`). The panels of a plugin are trees
of nodes (column, row, text, button, field, list, tree…) that the editor
draws with its own widgets, in its theme.

This crate holds the protocol, the manifest and the interface nodes, and a
runtime that does the talking for plugins written in Rust. A plugin can be
written in any language that reads and writes its standard streams: the
protocol is described in [the guide](https://ardoise-editor.github.io/ardoise/plugins.html).

## A plugin in Rust

```toml
[dependencies]
ardoise-plugin = { git = "https://github.com/ardoise-editor/plugin-sdk", tag = "v0.24.0" }
```

```rust
use ardoise_plugin::protocol::{Context, UiEvent};
use ardoise_plugin::ui::*;
use ardoise_plugin::{run, Host, Plugin};

#[derive(Default)]
struct Hello {
    name: String,
}

impl Plugin for Hello {
    fn command(&mut self, host: &Host, command: &str, _: &Context) {
        if command == "hello.greet" {
            host.notify("Hello from a plugin!");
        }
    }

    fn panel_opened(&mut self, host: &Host, panel: &str) {
        host.render(panel, column([
            text("Hello").style(TextStyle::Heading),
            input("name", &self.name, "Your name").on_submit("greet"),
            button("Say hello", "greet").button_style(ButtonStyle::Primary),
        ]));
    }

    fn ui_event(&mut self, host: &Host, event: &UiEvent) {
        match event.action.as_str() {
            "name" => self.name = event.text().unwrap_or_default().to_string(),
            "greet" => host.notify(format!("Hello, {}!", self.name)),
            _ => {}
        }
    }
}

fn main() -> std::io::Result<()> {
    run(Hello::default())
}
```

With its `plugin.json`:

```json
{
  "id": "acme.hello",
  "name": { "en": "Hello", "fr": "Bonjour" },
  "version": "0.1.0",
  "api": 1,
  "command": ["bin/hello"],
  "contributes": {
    "commands": [{ "id": "hello.greet", "title": "Say hello" }],
    "panels": [{ "id": "hello", "title": "Hello", "icon": "H" }]
  }
}
```

## Pictos and dialogs

A button can be a picto: `button("Refresh", "refresh").icon("refresh-cw")`
draws the [Lucide](https://lucide.dev/icons/) icon in a square button; the
label becomes its tooltip and its accessible name, `.tooltip("…")` says
something else, and `.with_label()` keeps the label beside the picto. A
button without `icon` is drawn as before.

`host.open_dialog(tab, title)` opens a window over the editor in place of a
tab (`host.open_tab`): the same frame everywhere, with the title, a cross and
Escape to close it; `host.open_dialog_with(tab, title, "database", "a line under the title")` adds the picto (a Lucide icon) and the line of its header. It shows what the plugin renders for `tab`; the plugin
hears `tab_closed` when it is closed and can close it with `host.close_tab`.

A dialog is built with `tabs(id, items)` (a strip of tabs, the selected one
underlined), `tiles(id, items)` (a choice among a few, a picto above each
label), `.width(px)` (a field or a column of a given width, to put two side by
side in a row) and `footer(start, end)` (set apart by a line: pictos at the
left, Cancel and the main action at the right).

## Run marks

`host.set_run_marks(path, lines)` puts a ▶ in the gutter on those lines of a
file (from 0; no line: they go); a click calls `Plugin::run_mark_clicked`.
Ardoise 2.10 draws them; an older one ignores them.

## A chat

A panel with `"location": "right"` stands at the right of the editor.
`ui::markdown(text)` is drawn as the preview of the editor does, and
`editor(…).on_submit("send")` sends on Enter (Shift+Enter: a new line). All
three need Ardoise 2.11.

With Ardoise 2.22, that field also does the following:

- `.on_attach("files")`: it takes the files dropped on it and those pasted, a
  screenshot too. The event holds a `ui::Attached`. An older editor ignores it.
- `.on_resize("height")`: its top edge is dragged to make it higher. The event
  holds the height to draw it with, or nothing to go back to the usual one.
- `.complete_after(['/', '@'])`: `Plugin::completion` is called while the word
  at the cursor begins with one of these.

`ui::picture(path, height)` draws a picture of the disk. An older editor can't
read a panel that has one: ask for 2.22 in `plugin.json`.

## Completion in files

`host.set_completer(path, Some(&[" ", "-"]))` has the editor ask the plugin
what may come at the cursor of that file, as it is typed in and on
Ctrl+Space: `Plugin::completion`, with an empty `panel` and the path as
`editor`. Ardoise 2.10; an older one ignores it.

## A linter

A plugin with `"contributes": {"linter": {"extensions": ["py"]}}` is asked
`lint/run` for the problems of those files, and `lint/fix` for the text with
them fixed: implement `Plugin::lint` and `Plugin::fix` (types in
`ardoise_plugin::lint`). A panel with `"location": "settings"` is shown in
**Preferences › Plugins**, under the plugin.

### Settings that wait for Apply

The Preferences of Ardoise 2.18 keep every change waiting until the user
presses Apply (or Close). A plugin whose settings panel does the same gets
`Plugin::settings_mode(host, true)` once after `initialize`; an editor that
does not send it keeps the old way, so the plugin must then save at each
change. In that mode the plugin keeps what is changed in memory, tells how many
changes wait with `host.settings_pending(panel, count)`, saves on
`Plugin::settings_apply`, goes back to what it saved on
`Plugin::settings_cancel` (and draws the panel again), and puts the defaults
in what waits on `Plugin::settings_reset`. Buttons that act at once (an
install) stay immediate.

[`plugin-template`](https://github.com/ardoise-editor/plugin-template) is a
repository to start from, with the workflow that publishes the releases the
editor installs.

## License

MIT
