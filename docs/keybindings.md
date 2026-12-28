# Key Bindings Reference

This document provides a comprehensive reference of all default key bindings in eilmeldung.

**Note:** You can redefine all key bindings according to your preferences. You can also add completely new key bindings via the [configuration file](configuration.md).

---

## Table of Contents

- [Getting Help](#getting-help)
- [Quitting](#quitting)
- [Syncing & Refreshing](#syncing--refreshing)
- [Undoing](#undoing)
- [Navigation](#navigation)
- [Resizing Panels](#resizing-panels)
- [Reading Articles](#reading-articles)
- [Read/Unread Status](#readunread-status)
- [Marking Articles](#marking-articles)
- [Tags](#tags)
- [Flagging Articles](#flagging-articles)
- [Scraping Articles](#scraping-articles)
- [Zen Mode](#zen-mode)
- [Opening Links in Articles with Hints](#opening-links-in-articles-with-hints)
- [Article Views](#article-views)
- [Searching & Filtering](#searching--filtering)
- [Sorting Articles](#sorting-articles)
- [Feed List Management](#feed-list-management)
- [Command Line, Prompts, and Popups](#command-line-prompts-and-popups)
- [Customizing Key Bindings](#customizing-key-bindings)
- [Mouse Input](#mouse-input)

---

## Getting Help

| Key | Action |
|-----|--------|
| `?` | Show all available key bindings |

**Tip:** Press `/` in the help dialog to filter and search for specific commands!

Panel-specific bindings are marked with `(feeds)`, `(articles)`, or `(content)` in the help display. A binding for the active panel takes precedence over a global binding with the same key sequence.

---

## Quitting

| Key | Action |
|-----|--------|
| `q` | Quit eilmeldung (asks for confirmation) |
| `C-c` | Quit immediately |

**Tip:** You can also use `:quit` from the command line.

---

## Syncing & Refreshing

| Key | Action |
|-----|--------|
| `s` | Sync all new articles  |
| `C-s` | Sync all unread articles with your RSS provider |
| `C-r` | Reload the configuration file |
| `C-x` | Clear the terminal |


**Note**: Depending on the provider, `sync new` may not sync articles which are already marked as read on the provider side. To sync all unread articles, use `sync unread`.

---

## Undoing

| Key      | Action                                                               |
| -----    | --------                                                             |
| `C-z` | Undo the last operation (if supported; see [Undo](commands.md#undo)) |


## Navigation

| Key                   | Action                                                                              |
| -----                 | --------                                                                            |
| `j` / `k`, `down` / `up` | Move down / up (vim-style) |
| `h` / `l`             | Move left (article → article list → feeds) / right (feeds → article list → article) |
| `g g`                 | Go to first item                                                                    |
| `G`                   | Go to last item                                                                     |
| `space`               | Toggle a feed-tree node while the feed list is focused                              |
| `C-h` / `C-l`, `left` / `right` | Move left / right; in the feed list, collapse / expand the selected node |
| `C-f` / `C-b`   | Page down / page up                                                                 |
| `tab` / `backtab`     | Cycle through panels (forward / backward); `backtab` is Shift-Tab |
| `g f` / `g a` / `g c` | Jump directly to feeds / articles / content panel                                   |
| `C-j`                 | Move down in feeds list (from anywhere)                                             |
| `C-k`                 | Move up in feeds list (from anywhere)                                               |
| `J` / `K`             | Scroll article content down/up; when article content is focused, page down/up instead |
| `M-j`                 | Move down in article list (from anywhere)                                             |
| `M-k`                 | Move up in article list (from anywhere)                                             |

`J` and `K` have panel-specific behavior in article content. Their content-panel mappings override the global mappings and page through the article instead of scrolling it by a smaller amount.

---

## Resizing Panels

| Key                   | Action                                                                              |
| -----                 | --------                                                                            |
|`<` | decrease size of feeds by 5 columns |
|`>` | increase size of feeds by 5 columns |
| `\| <` | set size of feeds to 0%|
| `\| >` | set size of feeds to 100%|
| `\| 1` | set width of feeds to 10%|
| `\| 2` | set width of feeds to 20%|
| `\| 3` | set width of feeds to 30%|
| `\| 4` | set width of feeds to 40%|
| `\| 5` | set width of feeds to 50%|
| `\| 6` | set width of feeds to 60%|
| `\| 7` | set width of feeds to 70%|
| `\| 8` | set width of feeds to 80%|
| `\| 9` | set width of feeds to 90%|
| `\| 0` | set width of feeds to its default value|
| `[` | decrease size of article list by 1 row |
| `]` | increase size of article list by 1 row |
| `_ _` | set size of article list to 100%|
| `- -` | set size of article list to 0%|
| `- 1` | set height of article list to 10%|
| `- 2` | set height of article list to 20%|
| `- 3` | set height of article list to 30%|
| `- 4` | set height of article list to 40%|
| `- 5` | set height of article list to 50%|
| `- 6` | set height of article list to 60%|
| `- 7` | set height of article list to 70%|
| `- 8` | set height of article list to 80%|
| `- 9` | set height of article list to 90%|
| `- 0` | set height of article list its default value|


---
## Reading Articles

| Key | Action |
|-----|--------|
| `o` | Open article in browser, mark as read, and jump to next unread    |
| `O` | Open all unread articles in browser and mark all as read          |
| `C-o` | Open link to comments (if available)                         |
| `y` | Copy article URL to clipboard                                     |
| `x` | Scrape full article content from the web                          |
| `S` | Share article (opens command line with share targets)             |
| `e` | Open (default) enclosure                                          |
| `E` | Open enclosure (opens command line with enclosure type)           |
| `P` | Load and display all images which are currently visible            |

---

## Read/Unread Status

| Key | Action |
|-----|--------|
| `r` | Mark current article as read (and go to next unread article) |
| `R` | Mark **all** articles as read (asks for confirmation) |
| `u` | Mark current article as unread |
| `U` | Mark **all** articles as unread (asks for confirmation) |
| `M-r` | Open command line to set read with query (e.g., `:read unread today`) |
| `M-u` | Open command line to set unread status (e.g., `:unread marked`) |

**Note**: Lowercase status and marking commands are context-dependent! In the article list, they act on the *current article*. On the feed list/tree they act on the *current category/feed*.

**Panel scope**: The uppercase `R`, `U`, `M`, and `V` bulk-operation mappings, including the `0`/`$` above-and-below variants, are available while the article list is focused.

To mark all articles *above* (and including) the current article as read, press `0 r`; for all articles after (and including) `$ r`. This pattern also works for `u` (unread), `m` (mark), and `v` (unmark).

---
## Marking Articles

| Key | Action |
|-----|--------|
| `m` | Mark current article |
| `M` | Mark **all** articles (asks for confirmation) |
| `v` | Unmark current article |
| `V` | Unmark **all** articles (asks for confirmation) |
| `M-m` | Open command line to mark articles (e.g., `:mark unread today`) |
| `M-v` | Open command line to unmark articles (e.g., `:unmark flagged`) |

---
## Tags

| Key   | Action                                                                                      |
| ----- | --------                                                                                    |
| `t`   | Open command line to tag article (e.g., `:tag tech`), **TAB** to autocomplete tag names     |
| `T`   | Open command line to untag article (e.g., `:untag tech`), **TAB** to autocomplete tag names |

You can create new tags with `:add tag urgent red` (press **TAB** for autocomplete colors!). Once created, you can bulk-tag articles: `:tag tech unread` tags all unread articles as `tech`.

---

## Flagging Articles

You can flag (select) articles to execute bulk-operations like read, unread, mark, tag, etc. on them.


| Key | Action |
|-----|--------|
| `f` | Flag article and move down |
| `F` | Flag **all** articles |
| `d` | Unflag current article (*d*elete flag) and move down |
| `D` | Unflag **all** articles  |
| `i` | Invert flag of current article and move down |
| `I` | Invert flag **all** articles  |
| `M-f`/`M-d`/`M-i` | Open command line with `flag`/`unflag`/`flaginvert` with query (e.g., `:flag unread today`) |


**Note**: These commands only work for article list!

After flagging article, you can bulk-execute any of the above commands on them (`r` for `read`, `m` for `mark`, `t` for `tag`, you get it).

**Note**: To flag all articles *above* and including the current article, press `0 f`; for all articles after `$ f` etc. This also works for `d` and `i`.

## Scraping Articles 

| Key     | Action                                                                             |
| -----   | --------                                                                           |
| `x`     | Scrapes current article displayed in content                                       |
| `M-x` | Open command line with `in articles scrape` for scraping articles based on a query |


**Note**: To scrape all articles *above* and including the current article, press `0 x`; for all articles after `$ x` etc. 

---

## Zen Mode

| Key | Action |
|-----|--------|
| `z` | Toggle distraction-free mode (hides all panels except article content) |

---

## Opening Links in Articles with Hints

Eilmeldung shows *hints* for links/images in the article:

![Image showing several link/image hints in the article content display of eilmeldung](images/hints.png)

The "codes" (letters in this case, see setting `hint_type`) before the icons are called *(link) hints*. The following default keybindings are defined for hints:


| Key   | Action                                                                                   |
| ----- | --------                                                                                 |
| `; ;` | Open a hint in the webbrowser by entering the hint (see also command `open hint <hint>`)               |
| `; s` | Share a hinted URL: enter a share target and then the hint (see also `share <target> hint <hint>`)      |
| `; y` | Copy a hinted URL to the clipboard (see also `share clipboard hint <hint>`)                             |
| `; p` | Load (and display) image of hint                                                         |

## Article Views

| Key | Action |
|-----|--------|
| `1` | Show all articles |
| `2` | Show only unread articles |
| `3` | Show only marked articles |

---

## Searching & Filtering

| Key | Action |
|-----|--------|
| `/` | Open a search prompt for the current panel or dialog |
| `n` / `N` | Jump to next / previous match |
| `=` | Open command line to filter articles |
| `+ +` | Apply current filter |
| `+ r` | Clear filter and show all articles |

See [Article Queries](queries.md) for how to craft powerful queries.

**Note**: `=` opens `filter by`, which creates a *non-sticky* filter: when you change the selected entry in the feed tree, it is not applied automatically. If you want to apply a *sticky* filter, use `filter sticky <query>`, i.e., re-map `=` to `cmd filter sticky`.

---

## Sorting Articles

| Key | Action |
|-----|--------|
| `\` | Open command line to set sort order |
| `\| \|` | Reverse current sort order |
| `\| r` | Clear sort order and restore default |

Articles can be sorted by multiple criteria: `feed`, `date`, `synced`, `title`, or `author`. The sort order is displayed in the article list header with an icon (󰌼 for normal, 󰒿 for reversed).

**Examples:**
```
:sort by date                    # Sort by date (newest first)
:sort by >date                   # Sort by date (oldest first)
:sort by feed title              # Sort by feed name, then by title
:sort by feed date               # Sort by feed (A-Z), then by date (newest first)
```

For complete sorting documentation, see [Commands](commands.md#sorting-articles).

---

## Feed List Management

These bindings are available while the feed list is focused. They start with `c` for *change*.

| Key   | Action                                                                               |
| ----- | --------                                                                             |
| `c w` | Rename selected element                                                              |
| `c d` | Remove selected element (move children/subentries up)                                |
| `c x` | Remove selected element and all its children/subentries                              |
| `c f` | Add a feed (opens command line)                                                      |
| `c e` | Add the eilmeldung releases feed (asks for confirmation) |
| `c a` | Add a category (opens command line)                                                  |
| `c u` | Change URL of feed (opens command line)                                              |
| `c y` | *Yank* selected element for move operation (feed or category)                        |
| `c p` | *Paste* yanked element *after* selected element (or *into* if category is selected)  |
| `c P` | *Paste* yanked element *before* selected element (or *into* if category is selected) |
| `c c` | Change color of selected tag                                                         |
| `c s` | Sorts feeds alphabetically                                                           |

## Command Line, Prompts, and Popups

Press `:` to open the command line. The following default controls are defined in `[input_config.input_prompt_mappings]`:

| Key | Context | Action |
|-----|---------|--------|
| `enter` | Prompts and selections | Submit input or accept the selection |
| `esc` or `C-g` | Prompts and dialogs | Cancel input or close the dialog |
| `C-u` | Text input | Clear the current input |
| `up` / `down` | Command line | Navigate command history |
| `up` / `down` | Selection popups | Select the previous/next item |
| `tab` / `backtab` | Command line | Trigger completion and cycle forward/backward |

---

## Customizing Key Bindings

All key bindings can be customized in your configuration file. See the [Input Configuration](configuration.md#keyboard-input-configuration) section for details on:

- How to remap existing keys
- How to create multi-key sequences (like `g g`)
- How to bind multiple commands to a single key
- How to unbind keys

**Example custom bindings:**
```toml
[input_config.mappings]
# Vim-style save and quit
"Z Z" = ["confirm quit"]

# Quick tagging
"t i" = ["tag important"]
"t u" = ["tag urgent"]

# Using modifiers
"C-j" = ["move pagedown"]      # Ctrl
"M-g" = ["focus panel feeds"]  # Meta (Alt)
"S-f1" = ["helpinput"]         # Shift and F1
"S-down" = ["move last"]       # Shift and down arrow key
```

### Understanding Direct Commands vs Command-Line Commands

When creating custom keybindings, it's important to understand the difference between:

- **Direct commands**: Execute immediately with all parameters specified
- **Command-line commands**: Open the command line for interactive input (use `cmd` prefix)

**Example - Opening hints:**
```toml
[input_config.mappings]
# This will NOT work as open hint expects an argument
# "; f" = ["open hint"]

# This works - opens command line to enter hint
"; f" = ["cmd open hint"]

# This also works if you know the hint in advance
# "; f" = ["open hint a"]
```

**Example - Filtering articles:**
```toml
# Opens command line to type filter query
"=" = ["cmd filter by"]

# Alternatively, applies a specific filter immediately
# "=" = ["filter by unread today"]
```

**When to use `cmd`:**
- Commands expecting user input, such as `open hint`, `share <target> hint <hint>`, `tag`, `filter by`, `sort by`, or `change name`
- When you want Tab completion for suggestions
- When you want to see/edit before executing

**When NOT to use `cmd`:**
- Commands that work standalone: `sync`, `quit`, `zen`, `read`, `mark`
- Multi-command sequences: `["open", "read", "move nextunread"]`

See [Commands Reference](commands.md#using-commands-in-key-bindings) for more details.

---

See the [default configuration](../examples/default-config.toml) for the complete list of default key bindings.

## Mouse Input

### Feeds Panel

- left: focus panel and select item, click again for closing/opening tree
- right click: mark item as read (asks for confirmation)
- scrolling selects next/previous item

### Article List

- left click: focus panel and select article
- right click: mark article as read
- middle: open article in browser and mark as read
- C-left: open article in browser and mark as read (same as middle click)
- scrolling select next/previous item

### Content Panel

- left: focus content panel
- middle: scrape article (without focusing panel)
- scrolling works as expected

### Resizing the Panels

Click and drag
- the vertical bar between feed list and the rest to resize it
- horizontal bar between article list and content to resize it

### Customization

As with keyboard input, mouse input can be completely customized:

- [Mouse Input Configuration](configuration.md#mouse-input-configuration)
- see `examples/default-config.toml` for the default mappings above 
