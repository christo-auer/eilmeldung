
# Breaking Changes and Migration Guides

Here you can find migration guides for breaking changes.

**IMPORTANT**: Don't copy `example/default-config.toml`. Start with an **empty** `config.toml` and just add the settings you want to be **different** from the `default-config.toml`! `default-config.toml` is for **reference purposes** only and is prone to break if used directly.

## With 2.0.1
### Sync Stats and Stats Format

- `{count}` is now replaced with the amount of *all* articles
- `{new}` is replaced with the amount of all *newly synced* articles
- `{marked}` and `{unread}` are replaced with the amount of *marked* and *unread* articles, respectively

If you use `{count}` in `[cli_sync_stats_format]` or `[notify_after_sync_stats_format]` to show newly synced articles, replace it with `{new}`.

## With 2.0.0

### Commands

Many commands have been consolidated into command families. Deprecated commands are still recognized so that eilmeldung can show a migration hint, but they no longer perform their former action. Update all uses in `[input_config.mappings]`, `[mouse_config.*_mappings]`, `startup_commands`, and `after_sync_commands`.

| Deprecated command | Replacement |
| --- | --- |
| `feedadd <URL> [<label>]` | `add feed <URL> [<label>]` |
| `categoryadd <name>` | `add category <name>` |
| `tagadd <name> [<color>]` | `add tag <name> [<color>]` |
| `openenclosure [<enclosure-type>]` | `open enclosure [<enclosure-type>]` |
| `sortreverse` | `sort reverse` |
| `sortclear` | `sort clear` |
| `sortfeeds` | `sort feeds` |
| `hintfollow <hint>` | `open hint <hint>` |
| `filtersticky <query>` | `filter sticky <query>` |
| `filterapply` | `filter apply` |
| `filterclear` | `filter clear` |
| `searcharticles <query>` | `search articles <query>` |
| `searchnext` | `search next` |
| `searchprev` | `search prev` |
| `hintshare <share-target> <hint>` | `share <share-target> hint <hint>` |
| `expandcategories <scope>` | `expand scope <scope>` |
| `collapseall` | `collapse all` |
| `next` | `focus next` |
| `prev` | `focus prev` |
| `nextc` | `focus nextc` |
| `prevc` | `focus prevc` |
| `importopml <path>` | `opml import <path>` |
| `exportopml <path>` | `opml export <path>` |
| `up [<amount>]` | `move up [<amount>]` |
| `down [<amount>]` | `move down [<amount>]` |
| `pageup` | `move pageup` |
| `pagedown` | `move pagedown` |
| `gotofirst` | `move first` |
| `gotolast` | `move last` |
| `left` | `move left` |
| `right` | `move right` |
| `nextunread` | `move nextunread` |
| `rename <name>` | `change name <name>` |
| `tagchangecolor <color>` | `change color <color>` |
| `feedchangeurl <URL>` | `change url <URL>` |
| `yank` | `change yank` |
| `paste <position>` | `change paste <position>` |
| `removeall` | `remove all` |

Other commands now use a more explicit argument syntax:

| Previous syntax | Current syntax |
| --- | --- |
| `syncunread` | `sync unread` |
| `focus feeds`, `focus articles`, `focus content` | `focus panel feeds`, `focus panel articles`, `focus panel content` |
| `search <search-term>` in the feed list | `search feeds <search-term>` |
| `filter <query>` | `filter by <query>` |
| `sort <sort-order>` | `sort by <sort-order>` |

See the [Commands Reference](commands.md) for the complete current syntax.

### Keyboard Input Mappings

The internal commands `_submit`, `_abort`, and `_clear` have been removed. Text input and popup behavior is now configured through `[input_config.input_prompt_mappings]`, whose values are action names rather than command arrays.

Replace mappings such as:

```toml
[input_config.mappings]
"enter" = ["_submit"]
"esc" = ["_abort"]
"C-g" = ["_abort"]
"C-u" = ["_clear"]
```

with:

```toml
[input_config.input_prompt_mappings]
"enter" = "submit"
"esc" = "abort"
"C-g" = "abort"
"C-u" = "clear"
```

The complete default prompt configuration is:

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

The `_search` command has also been removed. Replace it with the ordinary `search prompt` command:

```toml
[input_config.mappings]
"/" = ["search prompt"]
```

Other custom mappings in `[input_config.mappings]` remain valid. The new `feeds_mappings`, `articles_mappings`, and `content_mappings` tables are optional and allow mappings to be restricted to one panel. Panel-specific mappings override global mappings with the same key sequence.

The default bulk-operation mappings for the article list now live in `[input_config.articles_mappings]`, and feed-management mappings now live in `[input_config.feeds_mappings]`. Existing custom global mappings using commands such as `in articles read %` remain valid.

### Configuration options

The following options have been deprecated:

- `thumbnail_resize`
- `content_preferred_type`

## With 1.10.0

- *eilmeldung* now has no external dependencies anymore, i.e., it can be compiled with the standard rust toolchain without `libxml`, `sqlite3`, `openssl` dependencies or any build dependencies like `llvm` or `perl`
- with this, compilation on Windows is significantly easier and the installation and compilation scripts have been removed

## With 1.9.0
- with complete rewrite of mouse support, setting `mouse_support` is now deprecated, use `mouse_config.enable` instead (default is `true`)
- the settings `scrollbar_begin_symbol`, `scrollbar_end_symbol, `scrollbar_track_symbol`, `scrollbar_thumb_symbol` have been removed 

## With 1.7.3
- package and home-manager module from flake is now *depecrated*
    - if you are on NixOS unstable and/or home-manager unstable, you can now switch to the official versions (just remove the inputs and overlays)
    - the flake package and hm-module provided in this repository are now *deprecated* but will be updated until the next releases of NixOS and home-manager


## With 1.7.1
### Icon Set
- `icon_set.filter_reverse` has been renamed to `icon_set.sort_reversed`

## With 1.7.1
### `scoop` installation
- *eilmeldung* is now in `scoop main`, there is no external bucket for *eilmeldung* any more
- switch to `main` version with
```powershell
scoop uninstall eilmeldung
scoop bucket rm eilmeldung
scoop update
scoop install eilmeldung
```

## With 1.5.3
### `config.toml`


- configuration option `all_label` was renamed to `feeds_label`
- all `*_icon` config operations were moved into the subsection `[icon_set]` with the `_icon` suffix stripped. for instance, `unread_icon` is now `unread` in `[icon_set]` (or just `icon_set.unread`);  see [configuration.md#icons-set](here)
- some `_label` settings contained icons inline. there is a new placeholder `{icon}` and a corresponding icon which is defined in `[icon_set]`
- new option `preset` in `[icon_set]` which can either be `nerd` or `ascii` to predefine a set of icons; individual icons can be overwritten
