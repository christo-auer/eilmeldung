
# Breaking Changes and Migration Guides

Here you can find migration guides for breaking changes.

**IMPORTANT**: Don't copy `example/default-config.toml`. Start with an **empty** `config.toml` and just add the settings you want to be **different** from the `default-config.toml`! `default-config.toml` is for **reference purposes** only and is prone to break if used directly.

## With 2.0.0

- the following commands have been depcreated and replaced
  - `feedadd`: use `add feed` instead
  - `categoryadd`: use `add category` instead
  - `tagadd`: use `add tag instead`
  - `openenclosure`: use `open enclosure [<enclosure type>] instead`
  - `sortreverse`: use `sort reverse` instead
  - `sortclear`: use `sort clear` instead
  - `sortfeeds`: use `sort feeds` instead
  - `hintfollow`: use `open hint <url hint> instead`
  - `filtersticky`: use `filter sticky <query>` instead
  - `filterapply`: use `filter apply` instead
  - `filterclear`: use `filter clear` instead
  - `searcharticles`: use `search articles` instead
  - `searchnext`: use `search next` instead
  - `searchprev`: use `search prev` instead
  - `hintshare`: use `share hint` instead
  - `expandcategories`: use `expand` instead
  - `collapseall`: use `collapse` instead
  - `next`: use `focus next` instead
  - `prev`: use `focus prev` instead
  - `nextc`: use `focus nextc` instead
  - `prevc`: use `focus prevc` instead
  - `importopml`: use `opml import` instead
  - `exportopml`: use `opml export` instead
  - `up`: use `move up` instead
  - `down`: use `move down` instead
  - `pageup`: use `move pageup` instead
  - `pagedown`: use `move pagedown` instead
  - `gotofirst`: use `move first` instead
  - `gotolast`: use `move last` instead
  - `left`: use `move left` instead
  - `right`: use `move right` instead
  - `nextunread`: use `move nextunread` instead
  - `rename`: use `change name` instead
  - `tagchangecolor`: use `change color` instead
  - `feedchangeurl`: use `change url` instead
  - `yank`: use `change yank` instead
  - `paste`: use `change paste` instead
  - `removeall`: use `remove all` instead
- the following options have been depcreated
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
