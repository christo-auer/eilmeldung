# Configuration 
- [Configuration](#configuration)
  * [Table of Contents](#table-of-contents)
  * [Location of Configuration Files](#location-of-configuration-files)
    + [eilmeldung Configuration File](#eilmeldung-configuration-file)
    + [news-flash State Files](#news-flash-state-files)
  * [Reloading the Configuration](#reloading-the-configuration)
  * [List of Configuration Options](#list-of-configuration-options)
    + [Feed List Label Placeholders](#feed-list-label-placeholders)
    + [Article Table Columns](#article-table-columns)
    + [Card View](#card-view)
    + [Dimension](#dimension)
  * [Startup Commands](#startup-commands)
  * [Default Sort Order](#default-sort-order)
  * [Keyboard Input Configuration](#keyboard-input-configuration)
    + [General Keyboard Input Settings](#general-keyboard-input-settings)
    + [Keybinding Customization](#keybinding-customization)
      - [Modifier Keys](#modifier-keys)
      - [Special Keys](#special-keys)
  * [Mouse Input Configuration](#mouse-input-configuration)
    + [General Mouse Input Settings](#general-mouse-input-settings)
    + [Mouse Input Customization](#mouse-input-customization)
      - [Mouse Input Events](#mouse-input-events)
      - [Command Sequences](#command-sequences)
  * [Theme Configuration](#theme-configuration)
    + [Base16 Themes](#base16-themes)
      - [Setting a Base16 Theme](#setting-a-base16-theme)
      - [Custom Base16 Themes](#custom-base16-themes)
    + [Color Palette](#color-palette)
    + [Component Styles](#component-styles)
    + [Component Style Modifiers](#component-style-modifiers)
    + [Base16 Color Mapping](#base16-color-mapping)
  * [Border Theme](#border-theme)
- [Icon Set](#icon-set)
  * [Core UI Icons](#core-ui-icons)
  * [Feed and List Labels](#feed-and-list-labels)
  * [Sorting and Filtering](#sorting-and-filtering)
  * [Batch Operations](#batch-operations)
  * [Status Bar](#status-bar)
  * [Feed List Configuration](#feed-list-configuration)
  * [After-Sync Commands](#after-sync-commands)
    + [Example: Marking Paywall/Ad Articles as Read](#example-marking-paywallad-articles-as-read)
    + [Example: Automatic Tagging](#example-automatic-tagging)
    + [Example: Expand Categories with Unread Articles](#example-expand-categories-with-unread-articles)
    + [Example: Chain of Operations](#example-chain-of-operations)
  * [Notify After Sync](#notify-after-sync)
    + [Notification Format](#notification-format)
    + [Notify Command](#notify-command)
  * [Share Target Configuration](#share-target-configuration)
  * [Opening Enclosures](#opening-enclosures)
  * [Layout Configuration](#layout-configuration)
    + [Example: Static Layout (default)](#example-static-layout-default)
    + [Example: Dynamic Layout](#example-dynamic-layout)
    + [Example: Fully Dynamic Layout](#example-fully-dynamic-layout)
  * [Automatic Login](#automatic-login)
    + [Secrets](#secrets)
      - [Notes on secrets under Windows](#notes-on-secrets-under-windows)
    + [Finding the Right Settings](#finding-the-right-settings)
  * [CLI Options](#cli-options)
  * [Variable Expansion](#variable-expansion)

 **Important**: You don't need a `config.toml` file. If you don't provide your own `config.toml` *eilmeldung* uses sensible defaults. If you are interested in what these defaults are, you can consult `examples/default-config.toml`.

 **Note**: You should not use `examples/default-config.toml` as your configuration as this will cause breaking changes with future releases. Start with an empty `config.toml` and add all the settings you want to have *different* from the default configuration.

**Note:** Icons and special characters require a terminal and font that support [Nerd Fonts](https://www.nerdfonts.com/).

**eilmeldung** uses a TOML configuration file to customize behavior, appearance, and key bindings. The configuration file is optional, eilmeldung works out-of-the-box with sensible defaults.
## Table of Contents


- [Location of Configuration Files](#location-of-configuration-files)
  - [eilmeldung Configuration File](#eilmeldung-configuration-file)
  - [news-flash State Files](#news-flash-state-files)
- [List of Configuration Options](#list-of-configuration-options)
  - [Feed List Label Placeholders](#Feed List Label Placeholders)
  - [Article Table Columns]
  - [Dimension]

- [Default Sort Order](#default-sort-order)
- [Keyboard Input Configuration](#keyboard-input-configuration)
  - [General Keyboard Input Settings](#general-keyboard-input-settings)
  - [Global and Panel-Specific Key Bindings](#global-and-panel-specific-key-bindings)
  - [Input Prompt Mappings](#input-prompt-mappings)
- [Mouse Input Configuration](#mouse-input-configuration)
  - [General Mouse Input Settings](#general-mouse-input-settings)
  - [Mouse Input Customization](#mouse-input-customization)
- [Theme Configuration](#theme-configuration)
  - [Base16 Themes](#base16-themes)
  - [Color Palette](#color-palette)
  - [Component Styles](#component-styles)
  - [Component Style Modifiers](#component-style-modifiers)
  - [Base16 Color Mapping](#base16-color-mapping)
- [Border Theme](#border-theme)
- [Icon Set](#icon-set)
- [After-Sync Commands](#after-sync-commands)
- [Notify After Sync](#notification-after-sync)
- [Share Target Configuration](#share-target-configuration)
- [Opening Enclosures](#opening-enclosures)
- [Layout Configuration](#layout-configuration)
  - [Example: Static Layout (default)](#example-static-layout-default)
  - [Example: Dynamic Layout](#example-dynamic-layout)
  - [Example: Fully Dynamic Layout](#example-fully-dynamic-layout)
- [Automatic Login](#automatic-login)
  - [Secrets](#secrets)
  - [Finding the Right Settings](#finding-the-right-settings)
- [CLI Options](#cli-options)
- [Variable Expansion](#variable-expansion)

---


## Location of Configuration Files

### eilmeldung Configuration File
**eilmeldung** tries the following locations for `config.toml` in order:

- if environment variable `XDG_CONFIG_HOME` is defined `$XDG_CONFIG_HOME/eilmeldung/config.toml` (this variable is usually defined for Linux/Unix and macOS)
- else: `$HOME/.config/eilmeldung/config.toml` on all OSes
- else:
  - Linux: default config is used
  - macos: `~/Library/Application Support/org.christo-auer.eilmeldung/config.toml`
  - Windows: `{FOLDERID_RoamingAppData}/christo-auer/eilmeldung/config` which is usually `%HOME%/AppData/Roaming/christo-auer/eilmeldung/config/config.toml`
- if none of the above exists, the default configuration is used

You can overwrite this behavior by using the `--config-dir <PATH>` [Command Line Option](cli_args.md) which takes precedence over all.

### news-flash State Files

news-flash configuration files (`newsflash.json` and authentication files) are stored in:

- Linux/Unix: `$XDG_CONFIG_HOME/eilmeldung` (which is usually `~/.config/eilmeldung`)
- macos: `~/Library/Application Support/org.christo-auer.eilmeldung`
- Windows: `{FOLDERID_RoamingAppData}/christo-auer/eilmeldung/config` which is usually `%HOME%/AppData/Roaming/christo-auer/eilmeldung/config`

news-flash local database and caches are stored in:

- Linux/Unix: `$XDG_DATA_HOME/eilmeldung` which is usually (`~/.local/state/eilmeldung`)
- macos: `~/Library/Application Support/org.christo-auer.eilmeldung`
- Windows: `{FOLDERID_RoamingAppData}/christo-auer/eilmeldung/data` which is usually `%HOME%/AppData/Roaming/christo-auer/eilmeldung/data`

You can change this behaviour by using the [Command Line Options](cli_args.md) `--news-flash-config-dir` and `--news-flash-state-dir`

---

## Reloading the Configuration

You can reload the configuration while *eilmeldung* is running:

- via the command `reloadconfig` (press `:reloadconfig` and then enter)
- via the default key binding `Ctrl-r` which simply maps to `reloadconfig`
- if you set `auto_reload_config` to `true`, *eilmeldung* checks for changes automatically

**Note**: If on startup the configuration file does not exist, then `auto_reload_config` won't pickup if the configuration file has been created afterwards. 
In this case, manually execute the command `reloadconfig` (or press `Ctrl-r`)). 
Afterwards, auto-reloading should work.

---


## List of Configuration Options


| Option                            | Type                  | Description                                                                                                                                                           |
| --------                          | ------                | -------------                                                                                                                                                         |
| `auto_reload_config`              | boolean               | auto-reload the config file on change (default is `true`); see also [Reloading the Configuration](#reloading-the-configuration)                                       |
| `startup_commands`                | list                  | list of commands to execute on startup, e.g., `startup_commands = ["sync", "focus panel articles"]`                                                                         |
| `refresh_fps`                     | integer               | UI refresh rate in frames per second                                                                                                                                  |
| `network_timeout_seconds`         | integer               | timeout for network operations                                                                                                                                        |
| `mouse_support`                   | bool                  | Enable mouse support, default is `false`                                                                                                                              |
| `article_scope`                   | string                | Default article scope: `"all"`, `"unread"`, or `"marked"`                                                                                                             |
| `feed_list_scope`                 | string                | Default feed list scope: `"all"`, `"unread"`, or `"marked"`                                                                                                           |
| `default_sort_order`              | string (sort order)   | Default sort order for articles: e.g., `"<date"` (newest first), `">date"` (oldest first), `"feed date"` (see [Commands](commands.md#sorting-articles) for syntax)    |
| `hide_default_sort_order`         | boolean               | If true, hides the sort order if the default sort order is applied; otherwise always show sort order                                                                  |
| `zen_mode_show_header`            | boolean               | Show header in distraction-free (zen) mode                                                                                                                            |
| `keep_articles_days`              | integer               | amount of days before articles are removed (see to `0` to **never** remove)                                                                                           |
| `sync_every_minutes`              | integer (optional)    | Interval in minutes for automatic feed sync (disabled if omitted, must be >0 if set)                                                                                  |
| `after_sync_commands`             | list                  | List of commands to execute after a sync has finished, e.g., `after_sync_commands = ["query lastsync", "tag rust title:rust", "refresh"]`                             |
| `notify_after_sync`               | boolean               | If true, notifies the user about newly synced articles (see [Notify After Sync](#notify-after-sync))                                                                  |
| `notify_after_sync_cmd`           | string or none        | If defined, (shell) command which is executed after a sync, e.g., `"notify-send \"{summary}\" \"{body}\"` (see [Notify After Sync](#notify-after-sync))               |
| `notify_after_sync_stats_format`  | sync stats definition | Format of sync stats (see [Notify After Sync](#notify-after-sync))                                                                                                    |
| `cli_sync_stats_format`           | sync stats definition | Format of sync stats for `--sync` CLI option (see [CLI Arguments](cli_args.md))                                                                                       |
| ~`show_top_bar`~                  | boolean               | **deprecated**, will be removed in future versions                                                                                                                    |
| ~`scrollbar_begin_symbol`~        | char                  | **deprecated**, will be removed in future version                                                                                                                     |
| ~`scrollbar_end_symbol`~          | char                  | **deprecated**, will be removed in future version                                                                                                                     |
| ~`scrollbar_thumb_symbol`~        | char                  | **deprecated**, will be removed in future version                                                                                                                     |
| ~`scrollbar_track_symbol`~        | char                  | **deprecated**, will be removed in future version                                                                                                                     |
| `feeds_label`                     | string                | format for parent of feeds                                                                                                                                            |
| ~`all_label`~                     | string                | **renamed** to `feeds_label`                                                                                                                                          |
| `last_synced_label`               | string                | Label format for "Last Synced" query items in feed list                                                                                                               |
| `feed_label`                      | string                | Label format for a single feed                                                                                                                                        |
| `categories_label`                | string                | Label format for parent of categories                                                                                                                                 |
| `category_label`                  | string                | Label format for a single category                                                                                                                                    |
| `tags_label`                      | string                | Label format for parent of tags                                                                                                                                       |
| `tag_label`                       | string                | Label format for a single tag                                                                                                                                         |
| `query_label`                     | string                | Label format for query items                                                                                                                                          |
| `article_table`                   | string                | Article list column format                                                                                                                                            |
| `article_list_view`               | string                | How the article list shows articles: `"table"` (one line per article) or `"cards"` (see [Card View](#card-view))                                                      |
| `article_card_width`              | integer               | Minimum width of a card in the card view (in columns)                                                                                                                 |
| `date_format`                     | string                | Date format (strftime syntax)                                                                                                                                         |
| `articles_after_selection`        | integer               | Number of articles to show after selection                                                                                                                            |
| `auto_scrape`                     | boolean               | Automatically scrape full article content when viewing an article in the content panel                                                                                |
| `shadows`                         | boolean               | Show shadows (for popups)                                                                                                                                             |
| `thumbnail_show`                  | boolean               | Show article thumbnails                                                                                                                                               |
| `thumbnail_width`                 | dimension             | Width of region reserved for thumbnail                                                                                                                                |
| `thumbnail_height`                | dimension             | Height of region reserved for thumbnail                                                                                                                               |
| `thumbnail_resize`                | boolean               | Resize thumbnails to fit reserved space (may impact performance)                                                                                                      |
| `thumbnail_fetch_debounce_millis` | integer               | Delay before fetching thumbnail (ms)                                                                                                                                  |
| `article_list_show_position`      | boolean               | Show position indicator in article list (top right)                                                                                                                   |
| `content_show_position`           | boolean               | Show position indicator in article content (bottom right)                                                                                                             |
| `text_max_width`                  | integer               | Maximum text width for article content                                                                                                                                |
| `content_preferred_type`          | string                | Preferred content type: `"plain_text"` or `"markdown"`                                                                                                                |
| `feed_list_focused_width`         | dimension             | Width of feed list when focused                                                                                                                                       |
| `article_list_focused_width`      | dimension             | Width of article list when focused                                                                                                                                    |
| `article_list_focused_height`     | dimension             | Height of article list when focused                                                                                                                                   |
| `article_content_focused_height`  | dimension             | Height of article content when focused                                                                                                                                |
| `feed_list_query_compute_unread`  | boolean               | If `true`, computes the amount of unread items in a query; note: this may cause a slowdown if you have many queries (set `false` to not compute the unread count)     |
| `enclosure_command`               | string                | Command with which enclosure URLs are opened (see [Opening Enclosures](opening-enclosures))                                                                           |
| `video_enclosure_command`         | string (optional)     | Command with which video enclosure URLs are opened (see [Opening Enclosures](opening-enclosures))                                                                     |
| `audio_enclosure_command`         | string (optional)     | Command with which audio enclosure URLs are opened (see [Opening Enclosures](opening-enclosures))                                                                     |
| `image_enclosure_command`         | string (optional)     | Command with which image enclosure URLs are opened (see [Opening Enclosures](opening-enclosures))                                                                     |
| `content_show_urls`               | boolean               | If `true`, URLs are shown for links/images when displaying the content of an article                                                                                  |
| `hint_type`                       | string                | If `letters`, letters are used for link hints in the article content display. If `numbers`, numbers are used.                                                         |
| `tag_force_scope`                 | string (optional)     | If set to `all`, `unread` or `marked`, article list will show either only `all`, `unread` or `marked` articles; if not set, the article scope is selected by the user |
| `article_images_auto_load`        | boolean               | Automatically load and display images that becomes visible in the content panel                                                                                       |
| `article_images_height`           | dimension             | Maximum height of the article images (either absolute or relative to the size of the content panel)                                                                   |
| `article_images_rounded_corners`  | boolean               | Display article images with a rounded corner                                                                                                                          |
| `article_images_drop_shadow`      | boolean               | Display article images with a drop shadow (color is defined by `image_drop_shadow`)                                                                                   |
| `article_images_cache_size`       | string                | Artice images are cached in memory. This setting define the maximum size of the cache (given as a string, e.g., `"512 MiB"`)                                          |


### Feed List Label Placeholders 

The formatting of the elements in the feed list (tree) is freely customizable via placeholders, for example:

```toml
feed_label = "{icon} {label} {unread_count}"

```

- `{icon}` is replaced by the icon (which is also configurable)
- `{label}` is replaced by the label of the feed
- `{unread_count}` is replaced by the number of unread elements in the feed; if the number of unread elements is 0, an empty string is inserted

The following values are available:

- `icon`: Icon (see [Icon Set](#icon-set))
- `label`: Item name
- `unread_count`: Number of unread articles
- `marked_count`: Number of marked articles (only for feeds and categories)
- `count`: Total number of articles (only for queries and tags)

There even more ways to customize what is printed:

- The exact formatting within the `{}`s can be adjusted, e.g., `{(unread_count)}` prints the unread count in parentheses. 
- By default, if the numerical count value  (`unread_count`, `marked_count`, `count`) is 0, nothing is inserted. You can overwrite this behavior by using `:`, e.g, `{(count):-}` is replaced by `-` if `count` is 0. Use `{...:0}` to display `0` if the numerical value is 0.

A more complex example is:

```toml
tag_label = "{icon} {label} {unread_count/}{count:0}"
```

Which shows the icon and label (tag name) and the amount of unread elements but only if there is at least one, and then the amount of articles with this tag or `0` if there is none.


**Note**: You cannot use `{`, `}` or `:` within the placeholders.


### Article Table Columns

The article table columns can be adjusted by using the following placeholders:

- `{read}`: Read/unread icon
- `{marked}`: Marked/unmarked icon
- `{tag_icons}`: Tag icons
- `{age}`: Article age/date
- `{title}`: Article title

### Card View

With `article_list_view = "cards"` the article list shows a grid of cards instead of a table. Each card shows the thumbnail of the article, its title, its feed and its age. Articles without a thumbnail show the beginning of their summary instead. The command `cards` (mapped to `C`) toggles between both views.

- `article_card_width` is the minimum width of a card: the article list shows as many columns of cards as fit, and the cards share the remaining width
- the height of a card follows from its width (thumbnails are roughly 16:9), i.e., the height of the article list decides how many rows of cards are visible
- `thumbnail_show = false` also hides the thumbnails of the cards

Cards need more height than table rows. A layout which gives the article list more room works best, for instance:

```toml
article_list_view = "cards"
article_list_focused_height = "66%"
```

### Dimension

The width/height of the panels is defined by a dimension value which is a string:

- **Percentage**: `"n%"` where `n` is a number from 1 to 100, e.g., `"33%"`, meaning 33% of the available width/height
- **Length**: `"n length"` where `n` is a positive integer, e.g., `"10 length"`, meaning 10 rows (height)  or 10 columns (width)


---

## Startup Commands

`startup_commands` is a list of [Commands](commands.md) which are executed when `eilmeldung` starts. For instance, on startup the feeds should be synced automatically, the article list should be selected showing all articles, set `startup_commands` to:

```toml
startup_commands = ["sync", "focus panel articles", "in articles show all"]
```

You can use any command in `startup_commands`, even asynchronous ones. A popup will appear to show you the progress of operations.

## Default Sort Order

You can configure the default sort order for articles using the `default_sort_order` option. This sort order is applied whenever articles are displayed, unless overridden by a query-specific sort order or an adhoc sort command.

**Syntax:**
```toml
default_sort_order = "<sort order>"
```

**Examples:**
```toml
# Sort by date, newest first (common for RSS readers, this is the default)
default_sort_order = "date"

# Sort by feed name, then by date (newest first within each feed)
default_sort_order = "feed date"

# Sort by title alphabetically (case is ignored)
default_sort_order = "title"

# Sort by date oldest first
default_sort_order = ">date"
```

For complete sort order syntax and available sort keys, see [Commands](commands.md#sorting-articles).

**Default Value:** `"date"` (newest first)

---

## Keyboard Input Configuration

### General Keyboard Input Settings

Input configuration is defined in the `[input_config]` section.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `scroll_amount` | integer | `10` | Number of lines to scroll with page up/down. |
| `timeout_millis` | integer | `5000` | Timeout for multi-key sequences in milliseconds. |
| `mappings` | table | See below | Global key bindings available in all panels. |
| `feeds_mappings` | table | See below | Key bindings active while the feed list is focused. |
| `articles_mappings` | table | See below | Key bindings active while the article list is focused. |
| `content_mappings` | table | See below | Key bindings active while article content is focused. |
| `input_prompt_mappings` | table | See below | Single-key actions for text prompts, command input, help, and selection popups. |

### Global and Panel-Specific Key Bindings

Command mappings associate a key or key sequence with an array of commands. Mappings in `[input_config.mappings]` are global. The panel-specific tables add mappings for the currently focused panel:

- `[input_config.feeds_mappings]`
- `[input_config.articles_mappings]`
- `[input_config.content_mappings]`

If the same key sequence is defined globally and for the active panel, the panel-specific mapping takes precedence. Unspecified mappings retain their defaults. You therefore only need to add mappings you want to change.

For example:

```toml
# Available in every panel
[input_config.mappings]
"?" = ["helpinput"]
"g a" = ["focus panel articles"]

# Available only while the feed list is focused
[input_config.feeds_mappings]
"space" = ["toggle"]
"c f" = ["cmd add feed"]

# Available only while the article list is focused
[input_config.articles_mappings]
"R" = ["confirm read %"]

# Overrides the global J/K mappings in article content
[input_config.content_mappings]
"J" = ["in content move pagedown"]
"K" = ["in content move pageup"]
```

Within a panel-specific mapping, commands execute in that panel's context, so an `in articles ...` or `in feeds ...` prefix is usually unnecessary.

**Key Syntax:**
- Single keys: `"a"`, `"j"`, `"k"`
- Control keys: `"C-c"` (Ctrl+C), `"C-r"` (Ctrl+R)
- Special keys: `"space"`, `"tab"`, `"backtab"`, `"up"`, `"down"`, `"left"`, `"right"`, `"esc"`, `"enter"`
- Multi-key sequences: `"g g"` (press g twice), `"c w"` (c then w)
- To unbind a key, map it to `[]`: `"x" = []` unbinds `x`

**Examples:**
```toml
[input_config.mappings]
# Single command
"q" = ["quit"]

# Multiple commands executed in sequence
"o" = ["open", "read", "move nextunread"]

# Multi-key sequences
"g g" = ["move first"]
"g t" = ["focus panel feeds"]

# Unbind a key
"x" = []
```

#### Modifier Keys

- `C-` Ctrl
- `M-` Meta (Alt)
- `S-` Shift (don't use for characters, use this for special keys, see below)

**Note**: For uppercase characters, you don't need `S-`. Just use the uppercase character itself: `J` instead of `S-j`.

#### Special Keys
- `enter`, `space`, `tab`, `backtab`, `backspace`
- `esc`
- navigation: `left`, `right`, `up`, `down`, `page_up`, `page_down`, `home`, `end`
- modification: `insert`, `delete`
- function keys: `f1`, `f2`, `f3`, `f4`, `f5`, `f6`, `f7`, `f8`, `f9`, `f10`, `f11`, `f12`


For a complete list of available commands, see the [Commands Reference](commands.md). For default keybindings, see the [Key Bindings Reference](keybindings.md) or execute the command `helpinput`.

### Input Prompt Mappings

`[input_config.input_prompt_mappings]` controls command input, text prompts, help dialogs, and selection popups. Unlike command mappings, each entry maps a **single key to one action string**, not a key sequence to an array of commands.

These are the defaults:

```toml
[input_config.input_prompt_mappings]
"enter" = "submit"
"esc" = "abort"
"C-g" = "abort"
"C-u" = "clear"
"tab" = "complete"
"backtab" = "completeback"
"up" = "prev"
"down" = "next"
```

Unspecified keys retain their default actions.

| Action | Description |
|--------|-------------|
| `submit` | Submit input, confirm a selection, or close the applicable dialog. |
| `abort` | Cancel input or close the applicable dialog. |
| `clear` | Clear the current text input. |
| `complete` | Cycle command completion forward. |
| `completeback` | Cycle command completion backward. |
| `prev` | Select the previous command-history entry or previous popup item, depending on context. |
| `next` | Select the next command-history entry or next popup item, depending on context. |

---

## Mouse Input Configuration
### General Mouse Input Settings

Mouse configuration is defined in the `[mouse_config]` section.

| Option                   | Type    | Default   | Description                                                                                                                                                                     |
| --------                 | ------  | --------- | -------------                                                                                                                                                                   |
| `enable`                 | boolean | `true`    | Mouse support enabled if `true`                                                                                                                                                 |
| `content_resize`         | boolean | `true`    | If `true`, enables change of content panel's size by dragging the bar between article list and content                                                                          |
| `toggle_tree_on_click`   | boolean | `true`    | If `true`, clicking a selected element in the feed tree toggles it open/closed. If `false`, it just selects the item.                                                           |
| `scroll_debounce_millis` | integer | `0`       | Minimum amount of milliseconds between mouse scroll events. Set this value to a value between 50 and 500 for terminal emulators/input devices which rapidly fire scroll events (looking at you *ghostty*). |



### Mouse Input Customization

Mouse input bindings are defined just like keyboard input bindings but for each panel separately:

```toml
[mouse_config.feeds_mappings]
left = ["focus panel feeds"] # focus feeds on a left click (and select item under cursor)

[mouse_config.articles_mappings]
middle = ["in articles open", "in articles read"] # open the selected article in the browser and mark as read

[mouse_config.content_mappings]
middle = ["scrape"] # on middle click, scrape article

```

The left-side values are mouse input events, the right side are *eilmeldung* command sequences.

#### Mouse Input Events

| Value                  | Description                                                     |
| --------               | ------                                                          |
| `left`                 | Left mouse button, automatically selects element under cursor   |
| `middle`               | Middle mouse button, automatically selects element under cursor |
| `right`                | Right mouse button, automatically selects element under cursor  |
| `scroll_up`/`up`       | Scroll (mouse wheel) up                                         |
| `scroll_down`/`down`   | Scroll (mouse wheel) up                                         |
| `scroll_left`          | Scroll  left                                                    |
| `scroll_right`/`right` | Scroll right                                                    |


Mouse input events support modifier keys

- `C-` Ctrl, e.g., `C-left` for *control left-click*
- `M-` Meta (Alt), e.g., `M-middle` for *alt middle-click*
- `S-` Shift, e.g., `S-page_down` for *shift while scrolling down*

**Note**: Depending on the operating system, terminal emulator, window manager, desktop environment, etc. not all modifier-mouse input combination are working!

#### Command Sequences

As with key bindings, you can define arbitrary command sequences. 
For button clicks (`left`, `right`, `middle`), the element under the cursor is automatically selected bevor any of the commands are executed. 
However, the panel which is clicked is **not** focused automatically!
For instance, if you middle-click on an article in the article list while the feed panel is focused, any command is executed within the context of the feed panel.
This means that if you set
```toml
[mouse_config.articles_mappings]
middle = ["read"]
```
and click on an article, while the feeds panel is active, the `read` command is executed on whatever is selected in the feeds panel.
In order to execute `read` on the article, there are two possibilities. 
You either focus the articles panel before:
```toml
[mouse_config.articles_mappings]
middle = ["focus panel articles", "read"]
```
Or you explicitely execute the `read` command in the articles panel using the `in` meta command:
```toml
[mouse_config.articles_mappings]
middle = ["in articles read"]
```
Other than that, sky is the limit!


---

## Theme Configuration

Theme configuration is defined in the `[theme]` section.

### Base16 Themes

*eilmeldung* natively supports [Base16 Themes](https://github.com/chriskempson/base16) and in fact statically imports the Base16 themes from the [Tinted Theming Project](https://github.com/tinted-theming/schemes).
A preview of all themes can be found [here](https://tinted-theming.github.io/tinted-gallery/).
In *eilmeldung* you can preview a theme using the command `theme`: Press `:` to open the command line, type in `theme`, *space* and then press *TAB* to cycle through the themes:

<img width="640" height="442" alt="eilmeldung-themes" src="https://github.com/user-attachments/assets/9051ad9d-e5de-42db-9609-0e7cfdac9017" />


#### Setting a Base16 Theme

To statically set a theme, use the option `theme.base16_theme`. Set it to the **filename** of the base16 theme, e.g., `dracula` instead of `Dracula`, `arroz-con-dulce-dark` instead of `Arroc con Dulce Dark`:

```toml
base16_theme = "dracula"
```

#### Custom Base16 Themes

There are two ways to install a custom theme:
- Place Base16 YAML-file into your *eilmeldung* configuration directory under the subdirectory `themes`, e.g., `~/.config/eilmeldung/themes/frankenstein.yaml`. Don't use whitespaces or special characters in your filename. Reload your configuration (`:reloadconfig`) and your custom theme should be available via the `theme` command. To permantly use it, set `theme.base16_theme` to the name of your custom theme.
- Or directly define a custom theme within your *eilmeldung* `config.toml` file like so:

```toml
[theme.base16_themes.frankenstein]
variant = "dark" # this field is mandatory and either `dark` or `light`

[theme.base16_themes.frankenstein.palette] 
# this is just the awesome dracula theme renamed
base00 = "#282a36"
base01 = "#21222c"
base02 = "#44475A"
base03 = "#6272a4"
base04 = "#9ea8c7"
base05 = "#f8f8f2"
base06 = "#f8f8f2"
base07 = "#ffffff"
base08 = "#ff5555"
base09 = "#FFB86C"
base0A = "#f1fa8c"
base0B = "#50fa7b"
base0C = "#8be9fd"
base0D = "#bd93f9"
base0E = "#ff79c6"
base0F = "#993333"
```
  Dont' forget to also set `theme.base16_theme = "frankenstein"` to actually use it. You can define as many custom themes as you want.

**Note**: In case of name clashes with predefined themes, themes from `config.toml` take precedence or themes in the `themes` directory which in turn take precedence over statically included theme files. Or you just use a different name.

<details><summary>NixOS home-manager configuration</summary>
If you have *eilmeldung* configured with home-manager, you can also define your custom theme within home-manager:

```nix
programs.eilmeldung.settings.theme = {
  base16_theme = "frankenstein";

  base16_themes = 
  {
    frankenstein = {
      variant = "dark";

      palette = {
        base00= "#282a36";
        base01= "#21222c";
        base02= "#44475A";
        base03= "#6272a4";
        base04= "#9ea8c7";
        base05= "#f8f8f2";
        base06= "#f8f8f2";
        base07= "#ffffff";
        base08= "#ff5555";
        base09= "#FFB86C";
        base0A= "#f1fa8c";
        base0B= "#50fa7b";
        base0C= "#8be9fd";
        base0D= "#bd93f9";
        base0E= "#ff79c6";
        base0F= "#993333";
      };

    };
  } ;

};
```
Also set `programs.eilmeldung.settings.theme.base16_theme` to the theme you want to use.
</details>



### Color Palette

The color palette defines the base colors used throughout the application. Colors can be specified as color names or hex codes (see [ratatui Color documentation](https://docs.rs/ratatui/latest/ratatui/style/enum.Color.html) for all options).

| Option              | Default (ANSI)   | Description                     |
| --------            | ---------------- | -------------                   |
| `background`        | `"black"`        | Background color                |
| `foreground`        | `"white"`        | Foreground/text color           |
| `muted`             | `"dark_gray"`    | Muted/inactive elements         |
| `highlight`         | `"yellow"`       | Highlighted elements            |
| `accent_primary`    | `"magenta"`      | Primary accent (feeds, borders) |
| `accent_secondary`  | `"blue"`         | Secondary accent (categories)   |
| `accent_tertiary`   | `"cyan"`         | Tertiary accent (tags)          |
| `accent_quaternary` | `"yellow"`       | Quaternary accent (queries)     |
| `info`              | `"magenta"`      | Info messages                   |
| `warning`           | `"yellow"`       | Warning messages                |
| `error`             | `"red"`          | Error messages                  |
| `image_drop_shadow` | `"magenta"`      | Drop shadow of images           |

**Example:**
```toml
[theme.color_palette]
background = "#1e1e2e"
foreground = "#cdd6f4"
accent_primary = "#f5c2e7"
accent_secondary = "#89b4fa"
```

### Component Styles

Component styles define how UI elements appear. Each component can have:
- `fg`: Foreground color (from palette or custom)
- `bg`: Background color (from palette or custom)
- `mods`: Array of modifiers

**Color References:**
- Palette colors: `"background"`, `"foreground"`, `"muted"`, `"highlight"`, `"accent_primary"`, `"accent_secondary"`, `"accent_tertiary"`, `"accent_quaternary"`, `"info"`, `"warning"`, `"error"`
- Custom colors via hex: ` "#ff0000" `

**Available Modifiers:**
`"bold"`, `"dim"`, `"italic"`, `"underlined"`, `"slow_blink"`, `"rapid_blink"`, `"reversed"`, `"hidden"`, `"crossed_out"`

| Component | Default FG | Default BG | Default Mods | Description |
|-----------|-----------|------------|--------------|-------------|
| `header` | `accent_primary` | `none` |: | Section headers |
| `paragraph` | `foreground` | `none` |: | Regular text |
| `article` | `foreground` | `none` |: | Article items |
| `feed` | `accent_primary` | `none` |: | Feed items |
| `category` | `accent_secondary` | `none` |: | Category items |
| `tag` | `accent_tertiary` | `none` |: | Tag items |
| `query` | `accent_quaternary` | `none` |: | Query items |
| `yanked` | `highlight` | `none` | `["reversed"]` | Yanked items (for moving) |
| `border` | `muted` | `none` |: | Panel borders |
| `border_focused` | `accent_primary` | `none` |: | Focused panel border |
| `statusbar` | `background` | `accent_primary` |: | Status bar |
| `command_input` | `foreground` | `muted` |: | Command line input |
| `inactive` | `muted` | `none` |: | Inactive elements |
| `tooltip_info` | `background` | `info` |: | Info tooltips |
| `tooltip_warning` | `background` | `warning` |: | Warning tooltips |
| `tooltip_error` | `background` | `error` |: | Error tooltips |

**Example:**
```toml
[theme.style_set]
border_focused = { fg = "accent_primary", mods = ["bold"] }
feed = { fg = "#f5c2e7" }
```
### Component Style Modifiers

The following component styles are *modifiers* which are applied depending on the state of the item (e.g., article, feed, category, etc.)

| Component | Default FG | Default BG | Default Mods | Description |
|-----------|-----------|------------|--------------|-------------|
| `unread`       | `none`      | `none` | `bold`     | Unread articles or items with unread articles                |
| `read`         | `none`      | `none` | `dim`      | Read articles or items with only read articles               |
| `selected`     | `none`      | `none` | `reversed` | Selected items (e.g., in feed or article list)               |
| `highlighted`  | `highlight` | `none` | `none`     | Highlighted items (e.g., articles matching the search query) |
| `unread_count` | `none`      | `none` | `italic`   | Unread count label                      |
| `marked_count` | `none`      | `none` | `italic`   | Marked count label                      |
| `count` | `none`      | `none` | `italic`   | Count label                      |


**Note**: These modifiers are applied *additively* to the other component styles, e.g., for an *unread article* the component style `article` is overwritten with all defined attributes of the `unread` component style.

```toml
[theme.style_set]
unread = { fg = "highlight", mods = ["italic"] }
highlighted = { bg = "#FF0000" }
unread_count = { fg = "highlight" }
```

### Base16 Color Mapping

If you use a Base16 theme, *eilmeldung* automatically maps the 16 base colors to an *eilmeldung* color palette for *dark* and *light* themes. 
The mappings are defined by the settings `base16_dark` and `base16_light` with the following defaults:

```toml
[theme.base16_dark]
background = "base00"
foreground = "base05"
muted = "base02"
highlight = "base0A"
flagged = "base08"
accent_primary = "base0B"
accent_secondary = "base0C"
accent_tertiary = "base0D"
accent_quaternary = "base0E"

info = "base0B"
warning = "base0A"
error = "base08"

image_drop_shadow = "base0B"

[theme.base16_dark]
background = "base00"
foreground = "base07"
muted = "base03"
highlight = "base02"
flagged = "base08"
accent_primary = "base0B"
accent_secondary = "base0C"
accent_tertiary = "base0D"
accent_quaternary = "base0E"

info = "base0B"
warning = "base0A"
error = "base08"

image_drop_shadow = "base0B"
```

If you want to fine-tune the exact happing between your base16 theme and a color map, overwrite these settings.
  

---

## Border Theme

The section `border_theme` defines how the border looks like

| Setting     | Type         | Default       | Description                        |
| ----------- | ---          | -----------   | ------------                       |
| `framing`   | framing type | `"connected"` | how each panel is framed           |
| `focused`   | border type  | `"rounded"`   | border style of a focused panel    |
| `unfocused` | border type  | `"rounded"`   | border style of an unfocused panel |


- framing type can be 
  - `"open"` to one side (classic)
  - `"closed"` to all sides
  - `"connected"` at the corners of the panels
- border type can be
  - `"plain"`
     ```plain
    ┌───────┐
    │       │
    └───────┘
     ```
  - `"rounded"`
    ```plain
    ╭───────╮
    │       │
    ╰───────╯
    ```
  - `"double"`
    ```plain
    ╔═══════╗
    ║       ║
    ╚═══════╝
    ```
  - `"thick"`
    ```plain
    ┏━━━━━━━┓
    ┃       ┃
    ┗━━━━━━━┛
    ```
  - `"quadrant_inside"`
    ```plain
    ▗▄▄▄▄▄▄▄▖
    ▐       ▌
    ▐       ▌
    ▝▀▀▀▀▀▀▀▘
    ```
  - `"quadrant_outside"`
    ```plain
    ▛▀▀▀▀▀▀▀▜
    ▌       ▐
    ▌       ▐
    ▙▄▄▄▄▄▄▄▟
    ```

---
# Icon Set
 
`eilmeldung` uses a lot of icons in its interface which you can customize in the config section `icon_set`.
The setting `preset` defines the base icon set you want to use:

- `nerd` (default) are icons taken from [Nerd Font](https://www.nerdfonts.com/) so your font has to be nerd font patched
- `ascii` are icons taken from the ASCII code table; use this for compatibility (e.g., on a TTY)

Optionally you can customize each of the icons as described in the following sections. A simple example for making the left and right delimiters of the status bar invisible is:

```toml
[icon_set]
preset = "nerd"
status_bar_left = " "
status_bar_right = " "
```

All default values can be found in `examples/default-config.toml`

## Core UI Icons


| Name                  | Description                                                                            |
| ---                   | ---                                                                                    |
| `offline`             | Status bar: offline indicator                                                          |
| `read`                | Article list: read article                                                             |
| `unread`              | Article list: unread article                                                           |
| `all`                 | Feed/Article list: all feeds/articles                                                  |
| `marked`              | Article list: marked article                                                           |
| `unmarked`            | Article list: unmarked article                                                         |
| `tag`                 | Feed/Article list, Content: shown left of tag names                                    |
| `command_line_prompt` | Command line prompt: shown at the left of the prompt                                   |
| `info`                | Status bar: information tooltip/message                                                |
| `warning`             | Status bar: information tooltip/message                                                |
| `error`               | Status bar: error tooltip/message                                                      |
| `enclosure_video`     | Content: article contains video enclosure                                              |
| `enclosure_audio`     | Content: article contains audio enclosure                                              |
| `enclosure_image`     | Content: article contains image enclosure                                              |
| `flagged`             | Article list: flagged article                                                          |
| `big_icon_left`       | left delimiter for big icons (e.g., tags, enclosures); set to `' '` to make invisible  |
| `big_icon_right`      | right delimiter for big icons (e.g., tags, enclosures); set to `' '` to make invisible |


## Article Content 

| Name           | Description                             |
| ---            | ---                                     |
| `image`        | link to image                           |
| `url`          | link to site                            |
| `loading`      | Loading (e.g., Image)                   |
| `image_failed` | Image which couldn't be loaded          |
| `scraped`      | Scraped content available and displayed |

  ## Feed and List Labels

| Name          | Description                    |
| ---           | ---                            |
| `last_synced` | icon for last synced articles  |
| `feeds`       | icon for feeds folder          |
| `feed`        | icon for a single feed         |
| `category`    | icon for a category            |
| `categories`  | icon for all categories folder |
| `tags`        | icon for tags folder           |
| `query`       | icon for a query               |



## Sorting and Filtering
| Name              | Description           |
| ---               | ---                   |
| `sort_ascending`  | ascending sort order  |
| `sort_descending` | descending sort order |
| `sort_normal`     | normal sort order     |
| `sort_reversed`   | reversed sort order   |

## Batch Operations

| Name             | Description                 |
| ---              | ---                         |
| `batch`          | batched operation           |
| `check_progress` | currently running operation |
| `check_complete` | completed running operation |

## Status Bar

| Name               | Description                                                   |
| ---                | ---                                                           |
| `status_bar_left`  | left delimiter of status bar; set to `' '` to make invisible  |
| `status_bar_right` | right delimiter of status bar; set to `' '` to make invisible |




---

## Feed List Configuration

The `feed_list` array defines what appears in the feed list panel and in what order. Each entry is a string that specifies the type and display format.

**Syntax:**
- `"feeds"`: Show feeds as a tree (hierarchical)
- `"categories"`: Show categories as a tree
- `"tags"`: Show tags as a tree
- `"* feeds"`: Show feeds as a flat list (prefix with `*`)
- `"* categories"`: Show categories as a flat list
- `"* tags"`: Show tags as a flat list
- `'query: "<label>" <query>'`: Custom query with label (label must be in double quotes)

**Default:**
```toml
feed_list = [
  'query: "Today Unread" today unread',
  'query: "Today Marked" today marked',
  "feeds",
  "* categories",
  "tags",
]
```

**Custom Example:**
```toml
feed_list = [
  'query: "Urgent" marked #urgent',
  'query: "This Week" newer:"1 week ago"',
  'query: "Tech News" feed:/tech/ unread',
  "feeds",                    # Hierarchical feed tree
  "* tags",                   # Flat tag list
]
```
---

## After-Sync Commands

You can automate operations after synchronization has finished via the option `after_sync_commands`, which is a list of commands which are executed after the synchronization has finished. Usually, you want to carry out *bulk-operations* on the newly synced articles. For this, the *first* commands should always be `query lastsync` which brings all articles which where just synchronized into the article list. Afterwards, you can execute any operation on them (see below for some examples). To return to your original selection, the command `refresh` is used.

**Note**: Don't call `sync` in `after_sync_commands` to avoid an infinite loop.

### Example: Marking Paywall/Ad Articles as Read

If you can identify paywall articles by their title (e.g., they contain a certain string), you can mark them as read. For instance, on [heise](https://www.heise.de) articles which start with the word `Anzeige:` contain advertisements. To immediately mark them as read, use:

```toml
after_sync_commands = [ "query lastsync", "in articles read title:/^Anzeige:/", "refresh" ]
```

### Example: Automatic Tagging

If you automatically want to tag certain articles, you can use the (bulk) operation `tag`. 

```toml
after_sync_commands = [ "query lastsync", "tag science feed:quanta", "refresh" ]
```

### Example: Expand Categories with Unread Articles

If you want to automatically expand only the categories which have unread elements, use the following:

```toml
after_sync_commands = [ "collapse all", "expand scope unread" ]
```

### Example: Chain of Operations

This is my personal chain of operations after a sync:

```toml
after_sync_commands = [ "query lastsync",                                                  # operate on articles that were synced
                        "in articles read title:/Anzeige:|g\\+|heise\\+|heise-Angebot/",   # mark paywall articles and ads as read
                        "tag reviews title:review",                                        # tag articles with the word review in the title
                        "collapse all",                                                    # collapse all categories and...
                        "expand scope unread",                                         # ...expand all with unread elements
                        "refresh" ]                                                        # refresh the content

```

---

## Notify After Sync

By default `notify_after_sync=true` which uses [notify-rust](https://docs.rs/notify-rust/latest/notify_rust/) to display a *sync statistics notification*.
In the following, you see how you can customize the notification.

### Notification Format

The notification format (what is displayed) is defined in the section `[notify_after_sync_stats_format]` with:

| Option               | Description                                        | Default             |
| ---                  | ---                                                | ---                 |
| `sync_output_format` | Format of a line in the output                     | `{label}: {count}` |
| `all_label_format`   | Label of summary                                   | `New Unread Items`  |
| `feed_label_format`  | Label of a feed (leave empty to not display feeds) | `{label}`           |


- In `sync_output_format`:
    - `{label}` is replaced with either the content from `all_label_format` or `feed_label_format`
    - `{count}` is replaced with the amount of newly synced articles
- In `feed_label_format`
  - `{category}` is replaced by the name of the parent category (or the empty string if there is no parent category)
  - `{label}` is replaced by the name of the feed

With the default settings, you get:

```
New Unread Items: 71                  # this is the summary (usually bold)
Polygon.com: 6
Golem.de: 6
heise online News: 7
Phoronix: 2
Pitchfork: 3
The Quietus: 2
SPIEGEL: 16
zeit.de: 30
```

### Notify Command

If you want to use a custom (shell) command, you can define the configuration option `notify_after_sync_cmd`, for instance:

```toml
notify_after_sync_cmd = "notify-send \"{summary}\" \"{body}\""    # note the escaped double quotes!
```

`{summary}` is replaced with the information from `sync_output_format`, i.e., *all* new articles, and `{body}` is replaced with new article count for each feed (see `feed_label_format` above) separated by new-line characters.
The final command call may look like this:

```bash
notify-send "71 New Unread Items" "6 Games: Polygon.com\n6 IT-News: Golem.de\n7 IT-News: heise online News\n2 IT-News: Phoronix\n3 Music: Pitchfork\n2 Music: The Quietus\n16 News: SPIEGEL\n30 News: zeit.de"
```

Instead of `notify-send` you can use any command you like.


## Share Target Configuration

The `share_targets` array defines available sharing targets. Each entry can be a built-in target name or a custom target definition.

**Built-in Targets:**
- `"clipboard"`: Copy URL to clipboard
- `"reddit"`: Share on Reddit
- `"mastodon"`: Share on Mastodon
- `"telegram"`: Share on Telegram
- `"instapaper"`: Save to Instapaper

**Custom Target Syntax:**
`'<name> <template>'` where:
- `<name>`: Target name used in commands (not quoted, a single word)
- `<template>`: any occurrence of `{url}` is replaced by the URL of the article and any `{title}` is replaced by its title
  - **Sharing via Webbrowser**: if the template starts with `http://...` or `https://...` the template is interpreted as a web URL and upon sharing the webbrowser is opened with the given URL
  - **Sharing to a Shell Command**: otherwise the template is interpreted as a shell command with arguments. **Note**: 
    - A new process is spawned in the background with `stdin`, `stdout`, and `stderr` redirected to `null`. In particular, you won't see any terminal output.
    - [Environment variable expansion](#variable-expansion) is supported.
    - This does not support any shell features like input output redirection (`>`, etc.), pipes (`|`) or other advanced shell features. If you want more sophisticated behaviour, create a shell script and call the shell script.

**Default:**
```toml
share_targets = [
  "clipboard",
  "reddit",
  "mastodon",
  "instapaper",
  "telegram",
]
```

**Custom Example:**
```toml
share_targets = [
  "clipboard",
  "reddit",
  'hackernews https://news.ycombinator.com/submitlink?u={url}&t={title}',
  'pocket https://getpocket.com/save?url={url}&title={title}',
  'sendmail ./sendmail.sh me@eilmeldung.org \"{title}\" \"{url}\"', # note the double quotes around the two variables
  'chromium chromium \"{url}\"',
  'org-mode xdg-open \"org-protocol://capture?template=L&url=\"{url}\"&title=\"{title}\"\"' # share on emacs/org-mode (by @luogni)
]
```

## Opening Enclosures

With the command `open enclosure`, an enclosure of an article can be opened by passing it to an external command. This external command is defined by the option `enclosure_command`. There are three placeholders that are replaced in `enclosure_command`:

- `{url}`: URL to enclosure
- `{mime}`: MIME type of enclosure
- `{type}`: type of enclosure, either `video`, `audio`, `image`

For instance, `enclosure_command = "xdg-open {url}"` calls `xdg-open` with the URL of the enclosure. If you want different commands depending on the type you can either write a small script which evaluated `{type}` or use the following options:

- `video_enclosure_command`: command for opening video enclosures
- `audio_enclosure_command`: command for opening audio enclosures
- `image_enclosure_command`: command for opening image enclosures

These commands can use the same placeholders. An example configuration could be:

```toml
audio_enclosure_command = "vlc {url}"
video_enclosure_command = "mpv {url}"
```

Note: These commands support [environment variable expansion](#variable-expansion).


## Layout Configuration

You can adjust the layout, that is, the size of the different panels when they are focused and unfocused by the following variables:

- `feed_list_focused_width`: width of feed list when focused
- `article_list_focused_width`: width of article list when focused
- `article_list_focused_height`: height of article list when focused
- `article_content_focused_height`: height of article content when focused

Each has a *dimension* value which is a string, e.g., `"10 length"` for ten rows/columns or `"33%"` for 33% of the available width/height. For instance, if the feed list should occupy 25% of the total width when focused, set its value to `"25%"` and if you want have 10 articles visible in the article list, set its height value to `"11 length"` (+1 for the header).


### Example: Static Layout (default)

With the default values, the width/height of each panel is fixed. For example, the feed list is always 25% of the whole width regardless of whether it is focused or not.

```toml
feed_list_focused_width = "25%"
article_list_focused_width = "75%"
article_list_focused_height = "20%"
article_content_focused_height = "80%"
```

https://github.com/user-attachments/assets/c4e6e89d-e95e-4a80-b660-5e1b982f6108

### Example: Dynamic Layout

Here is an example of values, where unfocused panels are smaller to give more space to the focused panel:

```toml
feed_list_focused_width = "33%"
article_list_focused_width = "85%"
article_list_focused_height = "66%"
article_content_focused_height = "80%"
```

https://github.com/user-attachments/assets/ffc51e67-1842-4b49-a798-6a5d65b04265

### Example: Fully Dynamic Layout

Here is an example where the feed list completely vanishes when the article list is focused, and the article list completely vanishes when the content is focused:

```toml
feed_list_focused_width = "33%"
article_list_focused_width = "100%"
article_list_focused_height = "66%"
article_content_focused_height = "100%"
```

https://github.com/user-attachments/assets/e9277d94-a6da-49de-8dd0-8c6a75e09430

## Automatic Login

Upon first starting `eilmeldung`, the user is asked to enter login information after which `eilmeldung` logs into the provider and syncs the content. This interactive login setup can be *automated* by filling the section `[login_setup]`. The settings are:


| Option                | Type   | `login_type`                               | Description                                                                   |
| ---                   | ---    | ---                                        | ---                                                                           |
| `login_type`          | string |                                            | Type of login: `"no_login"`, `"direct_password"`, `"direct_token"`, `"oauth"` |
| `provider`            | string | all                                        | Provider: `"local_rss"`, `"freshrss"`, etc.                                   |
| `url`                 | secret | `oauth` (required); `direct_password`, `direct_token` (optional) | URL for connection |
| `user`                | secret | `direct_password`                          | Username for direct login                                                     |
| `password`            | secret | `direct_password`                          | Password or command which produces password  (see below!)                     |
| `token`               | secret | `direct_token`                             | Token for login by token                                                      |
| `oauth_client_id`     | string | `oauth`                                    | *Optional*: client ID for oauth login (see note below)                        |
| `oauth_client_secret` | secret | `oauth`                                    | *Optional*: client secret for oauth login (see note below)                    |
| `basic_auth_user`     | string | `direct_password`, `direct_token`          | *Optional*: user name for http basic authentication |
| `basic_auth_password` | secret | `direct_password`, `direct_token`          | *Optional*: password for http basic authentication |

**Note:** For OAuth login, if you provide custom OAuth credentials, both `oauth_client_id` and `oauth_client_secret` must be provided together. You cannot provide only one of them. If you want to use the provider's default OAuth credentials, omit both fields.

**Overwhelmed?** Check *Finding the Right Settings* below! But first read about:

### Secrets

Configuration options with type *secret* are strings which

- either contain the secret itself (e.g, `password = "abcd1234" `); storing password in *clear text* is **NOT RECOMMENDED**
- or contain a command with prefix `cmd:` which outputs the secret to stdout (e.g., `password = "cmd:pass my-passwords/eilmeldung"`); **THIS IS THE WAY**

Note 

- `url` and `user` also support the `cmd:` prefix, so you can retrieve all credentials from a password manager, not just the password.
- `cmd:` support [variable expansion](#variable-expansion)


####  Notes on secrets under Windows

By using environment variables, configuration can be made portable under Windows:

```toml
password = "cmd:pwsh -NoProfile -File ${USERPROFILE}/.config/eilmeldung/get-pass.ps1"
url      = "cmd:pwsh -NoProfile -File ${USERPROFILE}/.config/eilmeldung/get-url.ps1"
user     = "cmd:pwsh -NoProfile -File ${USERPROFILE}/.config/eilmeldung/get-user.ps1"
```

Note that `.ps1` scripts cannot be run directly on Windows, they must be invoked via `pwsh -NoProfile -File`.

For step-by-step examples of setting up secrets for FreshRSS, see:
- [FreshRSS automatic login with pass (Linux and macOS)](examples/freshrss_secrets_linux_macos.md)
- [FreshRSS automatic login with GPG (Windows / PowerShell)](examples/freshrss_secrets_windows.md)

### Finding the Right Settings

`eilmeldung` outputs all needed values via the command line switch `--print-login-data`. If you are already logged in, it simply outputs the login data. If you are not logged in, you will be led through the interactive login process and the login data is output afterwards:

```bash
eilmeldung --print-login-data

Welcome to +++ eilmeldung +++
...
...
> Are you satisfied with these settings? Select `n` to change them. Yes
Attempting to login and synchronize...
login and initial sync successful

login_type = "direct_password"
provider = "freshrss"
user = "chris"
url = "http://x.y.z.w/api/greader.php/"
password = "*******"
```

Note that the password is *redacted*! You have to replace the contents of `password`  with your actual password command. If you, for some reason, want to output the password values verbatim, add the command line switch `--show-secrets`.
Simply copy and paste this into your `config.toml`.

```toml
[login_setup]
login_type = "direct_password"
provider = "freshrss"
user = "username"
url = "http://x.y.z.w/api/greader.php/"
password = "cmd:pass my-passwords/eilmeldung"
```


## CLI Options

For options to customize the output of the `--sync` option see [here](cli_args.md).

## Variable Expansion

Shell commands in

- [Share Targets](#share-target-configuration)
- [Secrets](#secrets)
- [Enclosure Commands](#opening-enclosures)

support environment variable expansion via `$VAR` and `${VAR}`. A `~` at the beginning of a command is expanded to the home directory. Example:
```toml
share_targets = [ 'saveurl ~/.local/bin/save-url.sh "{url}" "${HOME}/Documents/news/urls.txt" ]
```
