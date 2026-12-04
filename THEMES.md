# Themes

Classic theme on a light terminal:
![](assets/light-theme.png)

With no `theme.ron`, gitui uses the amber theme on terminals that set `COLORTERM=truecolor` or `COLORTERM=24bit`, and the classic gitui colors otherwise. On a light-background truecolor terminal, put `(base: Some("classic"))` in `theme.ron` to use the classic colors.

## Configuration

To change colors, add a `theme.ron` file with the fields you want to override. `gitui` never writes or modifies `theme.ron` on disk.

Any field—including `base`, semantic role keys, and per-field keys—may be written with `Some(x)` or bare `x`, mixed freely in the same file. Unset fields are filled from the classic gitui colors unless the file sets `base: "amber"` (or `base: Some("amber")`). Base names ignore case; an omitted or unrecognized `base` uses `"classic"`.

Overrides are applied in the following precedence order (later layers win):

1. **Resolved base:** `"amber"` or `"classic"`
2. **Semantic role keys:** palette-level overrides that set groups of related `Theme` fields
3. **Explicit per-field keys:** individual `Theme` fields, which override both the base and any semantic role key

If `theme.ron` exists but cannot be read or parsed, `gitui` falls back to the classic theme and leaves the file unchanged.

## Semantic Roles

Instead of overriding every individual `Theme` field, you can set any of the 10 semantic role keys to restyle cohesive groups of UI elements at once. Like all other keys, each role accepts either `Some(Color)` or a bare `Color`.

| Role key | `Theme` fields driven |
| --- | --- |
| `canvas` | `canvas_bg` |
| `panel` | `panel_bg`, `cmdbar_bg` |
| `primary` | `command_fg`, `diff_file_modified`, `commit_author`, `branch_fg`, `border_focused_fg` |
| `bright` | `selected_tab`, `selection_fg`, `diff_file_moved`, `commit_hash`, `push_gauge_fg`, `tag_fg`, `block_title_focused`, `scroll_thumb_fg` |
| `dim` | `disabled_fg`, `commit_time` |
| `rule` | `push_gauge_bg`, `scroll_track_fg`, `rule_fg` |
| `alert` | `danger_fg`, `attention_fg` |
| `add` | `diff_line_add`, `diff_file_added` |
| `delete` | `diff_line_delete`, `diff_file_removed` |
| `selection` | `selection_bg` |

Non-color fields (`use_selection_fg`, `line_break`, and `syntax`) are per-field only.

Because precedence runs **resolved base (`amber` / `classic`) -> semantic role keys -> explicit per-field keys**, you can override a role broadly and still customize a single field within it, mixing bare values and `Some(...)` freely:

```ron
(
    base: "amber",
    primary: "#66D9EF",
    selection: "#1A2B3C",
    branch_fg: Some("#FFD866"),
)
```

In this example, `primary` updates `command_fg`, `diff_file_modified`, `commit_author`, `border_focused_fg`, and `branch_fg`, and then the explicit `branch_fg` key overrides `branch_fg` back to `#FFD866`.

## Default Theme

The default theme uses an amber-on-black RGB palette:

| Field | Default |
| --- | --- |
| `selected_tab` | `#FFD866` |
| `command_fg` | `#FFB000` |
| `selection_bg` | `#2A1A00` |
| `selection_fg` | `#FFD866` |
| `use_selection_fg` | `true` |
| `cmdbar_bg` | `#0C0800` |
| `disabled_fg` | `#996300` |
| `diff_line_add` | `#7FD962` |
| `diff_line_delete` | `#FF5500` |
| `diff_file_added` | `#7FD962` |
| `diff_file_removed` | `#FF5500` |
| `diff_file_moved` | `#FFD866` |
| `diff_file_modified` | `#FFB000` |
| `commit_hash` | `#FFD866` |
| `commit_time` | `#996300` |
| `commit_author` | `#FFB000` |
| `danger_fg` | `#FF5500` |
| `push_gauge_bg` | `#5C3A00` |
| `push_gauge_fg` | `#FFD866` |
| `tag_fg` | `#FFD866` |
| `branch_fg` | `#FFB000` |
| `line_break` | `"¶"` |
| `block_title_focused` | `#FFD866` |
| `border_focused_fg` | `#FFB000` |
| `scroll_track_fg` | `#5C3A00` |
| `scroll_thumb_fg` | `#FFD866` |
| `panel_bg` | `#0C0800` |
| `attention_fg` | `#FF5500` |
| `canvas_bg` | `#000000` |
| `rule_fg` | `#5C3A00` |
| `syntax` | `"one-dark"` |

With the classic base, an unset `rule_fg` follows `disabled_fg`.

The file uses the [Ron format](https://github.com/ron-rs/ron) and is located at one of the following paths, depending on your operating system:

* `$HOME/.config/gitui/theme.ron` (mac)
* `$XDG_CONFIG_HOME/gitui/theme.ron` (linux using XDG)
* `$HOME/.config/gitui/theme.ron` (linux)
* `%APPDATA%/gitui/theme.ron` (Windows)

Alternatively, you can create a theme in the same directory mentioned above and use it with the `-t` flag followed by the name of the file in the directory. E.g. If you are on linux calling `gitui -t arc.ron`, this will load the theme in `$XDG_CONFIG_HOME/gitui/arc.ron` or `$HOME/.config/gitui/arc.ron`.

Example theme override (fills unset fields from classic colors):

```ron
(
    base: Some("classic"),
    selection_bg: Some("Blue"),
    selection_fg: Some("#ffffff"),
    scroll_thumb_fg: Some("Cyan"),
)
```

To override only a few colors on top of the amber default theme, set `base: Some("amber")`:

```ron
(
    base: Some("amber"),
    selection_bg: Some("Black"),
)
```

Note that wrapping values in `Some(...)` is optional: every key (including `base`, semantic role keys, and per-field keys) accepts either `Some(x)` or bare `x`, and both styles may be mixed in the same file.

Notes:

* rgb colors might not be supported in every terminal.
* using a color like `yellow` might appear in whatever your terminal/theme defines for `yellow`
* valid colors can be found in ratatui's [Color](https://docs.rs/ratatui/latest/ratatui/style/enum.Color.html) struct.
* all customizable theme elements can be found in [`style.rs` in the `impl Default for Theme` block](https://github.com/gitui-org/gitui/blob/master/src/ui/style.rs#L305)

## Preset Themes

You can find preset themes by Catppuccin [here](https://github.com/catppuccin/gitui.git).

## Syntax Highlighting

The syntax highlighting theme can be defined using the element `syntax`. Built-in themes from [`arborium-theme`](https://docs.rs/arborium-theme) are supported (default: `"one-dark"`), including `"one-dark"`, `"ayu-dark"`, `"ayu-light"`, `"catppuccin-frappe"`, `"catppuccin-latte"`, `"catppuccin-macchiato"`, `"catppuccin-mocha"`, `"dracula"`, `"github-dark"`, `"github-light"`, `"gruvbox-dark"`, `"gruvbox-light"`, `"monokai"`, `"nord"`, `"solarized-dark"`, `"solarized-light"`, `"tokyo-night"`, and `"zenburn"`.

Example syntax theme:
```ron
(
    syntax: Some("tokyo-night"),
)
```

Custom TextMate `.tmTheme` files are no longer loaded. If `syntax` is set to an unknown name (including legacy `syntect` theme names), gitui logs a warning and falls back to `"one-dark"`.

## Customizing line breaks

If you want to change how the line break is displayed in the diff, you can also specify `line_break` in your `theme.ron`:

```ron
(
    line_break: Some("¶"),
)
```

Note that if you want to turn it off, you should use a blank string:

```ron
(
    line_break: Some(""),
)
```
## Customizing selection

By default the `selection_fg` color is used to color the text of the selected line.
Diff line, filename, commit hashes, time and author are re-colored with `selection_fg` color.
This can be changed by specifying the `use_selection_fg` boolean in your `theme.ron`:

```
(
    use_selection_fg: Some(false),
)
```

By default, `use_selection_fg` is set to `true`.
