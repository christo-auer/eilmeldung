# Commands

**eilmeldung** provides a command system that can be invoked in two ways:

- **Command line**: Press `:` to open the command line, then type a command and press Enter.
- **Key bindings**: Commands are bound to key sequences; see the [Key Bindings Reference](keybindings.md).

Commands may accept parameters such as scopes, queries, names, URLs, and colors. On the eilmeldung command line, press **Tab** to see autocomplete suggestions and usage hints. Some commands intended primarily for key bindings are hidden from autocomplete, but remain valid in mappings and are documented below.

## Table of Contents

- [Using Commands in Key Bindings](#using-commands-in-key-bindings)
- [Example Commands](#example-commands)
- [Application and Meta Commands](#application-and-meta-commands)
- [Navigation and Panels](#navigation-and-panels)
  - [Move](#move)
  - [Focus](#focus)
  - [Resize](#resize)
- [Feed Management](#feed-management)
  - [Adding and Changing Feeds, Categories, and Tags](#adding-and-changing-feeds-categories-and-tags)
  - [Expanding and Collapsing the Feed Tree](#expanding-and-collapsing-the-feed-tree)
  - [OPML Import and Export](#opml-import-and-export)
- [Searching, Filtering, and Article Views](#searching-filtering-and-article-views)
- [Sorting Articles](#sorting-articles)
- [Article Actions](#article-actions)
- [Opening and Sharing](#opening-and-sharing)
- [Undo](#undo)
- [Prompt and Popup Controls](#prompt-and-popup-controls)

---

## Using Commands in Key Bindings

Key bindings are defined in `[input_config.mappings]` in the configuration file. Understand the difference between direct commands and command-line commands when customizing them:

- **Direct commands** execute immediately with all required parameters specified:

  ```toml
  [input_config.mappings]
  "x" = ["open hint a"]       # Open hint 'a' immediately
  "s" = ["sync new"]          # Sync new articles immediately
  "f" = ["filter by unread"] # Apply a filter immediately
  ```

- **Command-line commands** use the `cmd` prefix to open the command line with pre-filled content. This lets you edit the command, enter parameters, and use autocomplete:

  ```toml
  [input_config.mappings]
  "x" = ["cmd open hint"]     # Enter the hint interactively
  "f" = ["cmd filter by"]     # Enter the filter query interactively
  "c w" = ["cmd change name"] # Enter the new name interactively
  ```

For example, this direct binding is incomplete because opening a hint requires a hint parameter:

```toml
"x" = ["open hint"]
```

Use either `cmd open hint` for interactive input or `open hint a` when the parameter is known in advance.

A key can also execute a sequence of commands:

```toml
"o" = ["open", "read", "move nextunread"]
```

Use `in <panel> <command>` to execute a command in a panel other than the currently focused one:

```toml
"C-j" = ["in feeds move down"]
"M-r" = ["in articles read all"]
```

## Example Commands

```text
:quit                                         # Quit the application
:sync new                                     # Sync new articles
:read                                         # Mark current article as read
:read %                                       # Mark all articles as read
:read unread today                            # Mark today's unread articles as read
:in feeds read %                              # Mark all articles in the selected feed as read
:add feed https://example.com/feed.xml        # Add a feed
:add feed https://news.site/rss News Site     # Add a feed with a custom label
:add category Technology                      # Add a category
:add tag urgent red                           # Add a red "urgent" tag
:change name Tech News Daily                  # Rename the selected feed/category/tag
:opml import feeds.opml                       # Import feeds from OPML
:opml export backup.opml                      # Export feeds to OPML
:focus panel articles                         # Focus the article list
:show unread                                  # Show only unread articles
:filter by title:breaking newer:"1 hour"      # Filter recent breaking news
:search articles author:john newer:"3 days"   # Search articles by John
:sort by date                                 # Sort by date, newest first
:sort by >date                                # Sort by date, oldest first
:sort reverse                                 # Reverse the current sort order
:sort clear                                   # Restore the default sort order
:tag important                                # Tag the current article
:tag tech unread                              # Tag all unread articles
:untag work %                                 # Remove the work tag from all articles
:share clipboard                              # Share the current article to the clipboard
:open hint f                                  # Open the URL with hint 'f'
:share clipboard hint f                       # Copy the hinted URL to the clipboard
```

## Application and Meta Commands

| Command | Syntax | Context | Description |
|---------|--------|---------|-------------|
| `quit` | `quit` | All | Quit eilmeldung. |
| `cmd` | `cmd [<content>]` | All | Open the command line with optional pre-filled content. |
| `confirm` | `confirm <command>` | All | Ask for confirmation before executing a command. |
| `in` | `in <panel> <command>` | All | Run a command in `feeds`, `articles`, or `content`. |
| `helpinput` | `helpinput` | All | Show all input mappings. |
| `nop` | `nop` | All | No operation; useful for disabling a mapping. |
| `clear` | `clear` | All | Clear the terminal and force a redraw. |
| `redraw` | `redraw` | All | Redraw the screen. |
| `refresh` | `refresh` | All | Refresh all panels according to the current selections. |
| `reloadconfig` | `reloadconfig` | All | Reload the configuration file; see [Reloading the Configuration](configuration.md#reloading-the-configuration). |
| `theme` | `theme [<theme>]` | All | Temporarily select a base16 theme; omit the parameter to unset it. See [Base16 Themes](configuration.md#base16-themes). |
| `LOGOUT` | `LOGOUT NOW` | All | Log out and remove **all local data**. `NOW` is required as confirmation. |

## Navigation and Panels

### Move

Use `move` for navigation within the current context, or combine it with `in` to navigate another panel.

| Syntax | Description |
|--------|-------------|
| `move up [<amount>]` | Move up by the optional amount, defaulting to one item/line. |
| `move down [<amount>]` | Move down by the optional amount, defaulting to one item/line. |
| `move left` | Move left in the current context (in the card view: to the previous article). |
| `move right` | Move right in the current context (in the card view: to the next article). |
| `move pageup` | Move up by one page. |
| `move pagedown` | Move down by one page. |
| `move first` | Move to the first item or top. |
| `move last` | Move to the last item or bottom. |
| `move nextunread` | Select the next unread article or feed-list item. |

In the [card view](configuration.md#card-view) of the article list, `move up` and `move down` move by a row of cards.

Examples:

```text
move down 5
in content move pageup
in feeds move first
in articles move nextunread
```

### Focus

| Syntax | Description |
|--------|-------------|
| `focus next` | Focus the next panel, stopping at article content. |
| `focus prev` | Focus the previous panel, stopping at the feed list. |
| `focus nextc` | Focus the next panel, cycling back to the feed list. |
| `focus prevc` | Focus the previous panel, cycling back to article content. |
| `focus panel feeds` | Focus the feed list. |
| `focus panel articles` | Focus the article list. |
| `focus panel content` | Focus article content. |

### Resize

`resize` resizes the current panel along its main axis: horizontally for the feed list and vertically for the article list/content.

```text
resize 10               # Set size to 10 units
resize +10              # Increase size by 10 units
resize -10              # Decrease size by 10 units
resize 30%              # Set size to 30% of the available space
resize +5%              # Increase size by 5% of the available space
resize -5%              # Decrease size by 5% of the available space
resize                  # Restore the default size
```

Use `in` to resize a particular panel:

```text
in articles resize 10
in feeds resize +5%
in content resize 100%
```

Panels can also be resized by dragging their borders; see [Resizing Panels](keybindings.md#resizing-panels).

### Distraction-Free Mode

`zen` toggles distraction-free mode, hiding all panels except article content.

## Feed Management

### Synchronizing

| Syntax | Description |
|--------|-------------|
| `sync` or `sync new` | Sync new articles. |
| `sync unread` | Sync all unread articles. |

### Adding and Changing Feeds, Categories, and Tags

| Command | Syntax | Description |
|---------|--------|-------------|
| `add` | `add feed <URL> [<label>]` | Add a feed, optionally with a custom label. The label may contain spaces. |
| | `add category <name>` | Add a category. |
| | `add tag <name> [<color>]` | Add a tag with an optional color such as `red` or `#ff0000`. |
| `change` | `change name <name>` | Rename the selected feed, category, or tag. |
| | `change url <URL>` | Change the URL of the selected feed. |
| | `change color <color>` | Change the color of the selected tag. |
| | `change yank` | Yank the selected feed or category for moving. |
| | `change paste before` | Paste the yanked item before the selected item. |
| | `change paste after` | Paste the yanked item after the selected item, or into a selected category. |
| `remove` | `remove` or `remove current` | Remove the selected item without removing its children. |
| | `remove all` | Remove the selected item and all its children. |
| `toggle` | `toggle` | Toggle the selected feed-tree node open/closed. |
| `sort` | `sort feeds` | Sort the feed list alphabetically. **This cannot be undone.** |

Examples:

```text
:add feed https://example.com/feed.xml
:add category Technology
:add tag important red
:change name Tech News
:change color #0088ff
:change yank
:change paste after
:confirm remove all
```

### Expanding and Collapsing the Feed Tree

| Syntax | Description |
|--------|-------------|
| `expand` or `expand current` | Expand the current category. |
| `expand scope all` | Expand all categories. |
| `expand scope unread` | Expand categories containing unread articles. |
| `expand scope marked` | Expand categories containing marked articles. |
| `collapse` or `collapse current` | Collapse the current category. |
| `collapse all` | Collapse all categories. |

### OPML Import and Export

| Syntax | Description |
|--------|-------------|
| `opml import <path>` | Import feeds from an OPML file. |
| `opml export <path>` | Export all feeds to an OPML file. |

```text
:opml import feeds.opml
:opml export backup-feeds.opml
```

## Searching, Filtering, and Article Views

### Searching

| Syntax | Description |
|--------|-------------|
| `search prompt` | Open a search prompt appropriate to the current context: feed search in the feed list, article search in the article list, or help search in the help dialog. |
| `search articles <query>` | Search articles using an [Article Query](queries.md). |
| `search feeds <search-term>` | Search feed-list items using a word, quoted phrase, or regular expression. |
| `search next` | Jump to the next search match. |
| `search prev` | Jump to the previous search match. |

```text
:search articles title:security newer:"1 week"
:search feeds rust
:search next
:search prev
```

### Filtering

| Syntax | Description |
|--------|-------------|
| `filter by <query>` | Filter the article list by query. A non-sticky filter is not automatically reapplied when selecting another feed-list item. |
| `filter sticky <query>` | Apply a sticky filter that remains active when navigating the feed list. |
| `filter apply` | Apply the current filter again. |
| `filter clear` | Clear the current filter. |

```text
:filter by unread author:john
:filter sticky unread today
:filter apply
:filter clear
```

### Article Views and Queries

| Command | Syntax | Description |
|---------|--------|-------------|
| `show` | `show all` | Show all articles/feed-list items. |
| | `show unread` | Show only unread articles/feed-list items. |
| | `show marked` | Show only marked articles/feed-list items. |
| `query` | `query <query>` | Query **all** articles and display the result in the article list. |
| `cards` | `cards` | Toggle the article list between table and card view; see [Card View](configuration.md#card-view). |

By default, `show` acts on the currently focused feed or article panel. Use `in feeds show ...` or `in articles show ...` to select the target explicitly.

## Sorting Articles

Articles can be sorted by one or more criteria with `sort by`:

| Syntax | Description |
|--------|-------------|
| `sort by <sort-order>` | Apply the specified article sort order. |
| `sort reverse` | Reverse the current article sort order. |
| `sort clear` | Restore the default article sort order. |
| `sort feeds` | Sort feeds alphabetically in the feed list; this cannot be undone. |

The [configuration](configuration.md#default-sort-order) option `default_sort_order = "..."` defines the default article sorting order. A sort order in an [Article Query](queries.md) takes precedence over that default, while `sort by` takes precedence over both:

1. Sort order from `sort by`.
2. Sort order from `query`.
3. Default sort order from the configuration.

### Sort Keys

| Key | Description |
|-----|-------------|
| `date` | Article publication date/age. |
| `synced` | When the article was synced/fetched. |
| `title` | Article title, case-insensitive. |
| `author` | Article author, case-insensitive. |
| `feed` | Feed name, case-insensitive. |

### Sort Direction

| Symbol | Direction | Behavior |
|--------|-----------|----------|
| `<` or omitted | Ascending | A-Z for text; newest-first for dates. |
| `>` | Descending | Z-A for text; oldest-first for dates. |

For date-based sorting, the natural display order is newest-first. Therefore `date` or `<date` shows newest articles first, while `>date` shows oldest articles first. Multiple keys can be combined to break ties.

```text
:sort by date                 # Date, newest first
:sort by <date                # Date, newest first (explicit)
:sort by >date                # Date, oldest first
:sort by feed                 # Feed name, A-Z
:sort by >feed                # Feed name, Z-A
:sort by feed date            # Feed A-Z, then newest first
:sort by feed >date           # Feed A-Z, then oldest first
:sort by date title           # Newest first, then title A-Z
:sort by feed date author     # Feed, date, then author
```

## Article Actions

Article-action commands accept a **scope parameter**:

- `.`, `current`, or omitted: currently selected item only.
- `%` or `all`: all items.
- `below`: the current article and all articles below it (article list only).
- `above`: the current article and all articles above it (article list only).
- Any article query: all articles matching the query (article list only).

| Command | Syntax | Context | Description |
|---------|--------|---------|-------------|
| `read` | `read [<scope>]` | Feed List, Article List | Mark matching articles as read. |
| `unread` | `unread [<scope>]` | Feed List, Article List | Mark matching articles as unread. |
| `mark` | `mark [<scope>]` | Article List | Mark/star matching articles. |
| `unmark` | `unmark [<scope>]` | Article List | Unmark matching articles. |
| `flag` | `flag [<scope>]` | Article List | Flag matching articles for bulk operations. |
| `unflag` | `unflag [<scope>]` | Article List | Remove flags from matching articles. |
| `flaginvert` | `flaginvert [<scope>]` | Article List | Invert flags on matching articles. |
| `tag` | `tag <tag-name> [<scope>]` | Article List | Add a tag to matching articles. |
| `untag` | `untag <tag-name> [<scope>]` | Article List | Remove a tag from matching articles. |
| `scrape` | `scrape [<scope>]` | Article List, Article Content | Scrape full content for matching articles. |

Examples:

```text
:read                            # Current article
:read %                          # All articles
:in feeds read current           # Articles in the selected feed/category
:read unread today               # Today's unread articles
:unread marked                   # All marked articles
:mark unread                     # Mark all unread articles
:flag newer:"1 hour"             # Flag recent articles
:tag tech unread                 # Tag all unread articles as tech
:untag work %                    # Remove work tag from all articles
:scrape below                    # Scrape current and following articles
```

By default, `read`, `unread`, and `show` execute in the currently focused feed or article panel. Use `in` to be explicit, for example `in articles read %` or `in feeds show all`.

## Opening and Sharing

### Opening Targets

| Syntax | Description |
|--------|-------------|
| `open` or `open article` | Open the current article in the browser. |
| `open article <scope>` | Open all articles matching the scope. |
| `open comments [<scope>]` | Open article comments in the browser. |
| `open enclosure` | Open the default enclosure of the current article. |
| `open enclosure audio` | Open the audio enclosure. |
| `open enclosure video` | Open the video enclosure. |
| `open enclosure image` | Open the image enclosure. |
| `open hint <hint>` | Open the URL identified by an article-content hint. |

See [Opening Enclosures](configuration.md#opening-enclosures) for enclosure command customization.

### Sharing Targets

The general syntax is:

```text
share <share-target> [<open-target>]
```

Without an explicit open target, `share` shares the current article. Built-in share targets include `clipboard`, `reddit`, `mastodon`, `telegram`, and `instapaper`; custom targets can be defined in the [configuration](configuration.md#share-target-configuration).

```text
:share clipboard                       # Share the current article
:share mastodon article unread         # Share unread articles
:share clipboard comments              # Share the current article's comments
:share clipboard hint h                # Copy the URL with hint 'h'
```

### Article Content

| Command | Syntax | Description |
|---------|--------|-------------|
| `imageload` | `imageload visible` | Load all currently visible article images. |
| | `imageload hint <hint>` | Load the image identified by a URL hint. |
| `pipe` | `pipe <in> <out> <command>` | Pipe article content through an external command; see the [Pipe Command](pipe.md) guide. |

## Undo

`undo` undoes the last supported operation. It can be called multiple times. Supported operations include:

- `read` and `unread`
- `mark` and `unmark`
- `tag` and `untag`

## Prompt and Popup Controls

Keyboard behavior for command input, text prompts, command history, completion, and selection popups is configured separately through [Input Prompt Mappings](configuration.md#input-prompt-mappings).
