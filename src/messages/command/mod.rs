mod action_scope;
mod add_arg;
mod command_sequence;
mod enclosure_type;
mod filter_arg;
mod image_load_arg;
mod open_target;
mod panel;
mod parse;
mod paste_position;
mod pipe_target;
mod resize_arg;
mod search_arg;
mod sort_arg;
mod sync_arg;

use news_flash::models::Url;
use ratatui::style::Color;
use std::fmt::Display;
use strum::EnumMessage;

pub mod prelude {
    pub use super::Command;
    pub use super::action_scope::ActionScope;
    pub use super::add_arg::AddArg;
    pub use super::command_sequence::CommandSequence;
    pub use super::enclosure_type::EnclosureType;
    pub use super::filter_arg::FilterArg;
    pub use super::image_load_arg::ImageLoadArg;
    pub use super::open_target::OpenTarget;
    pub use super::panel::Panel;
    pub use super::parse::CommandParseError;
    pub use super::paste_position::PastePosition;
    pub use super::pipe_target::PipeTarget;
    pub use super::resize_arg::ResizeArg;
    pub use super::search_arg::SearchArg;
    pub use super::sort_arg::SortArg;
    pub use super::sync_arg::SyncArg;
}

use crate::{messages::command::image_load_arg::ImageLoadArg, prelude::*};

#[derive(
    Clone, Debug, Default, strum::AsRefStr, strum::EnumString, strum::EnumIter, strum::EnumMessage,
)]
pub enum Command {
    #[default]
    #[strum(
        serialize = "nop",
        message = "nop",
        detailed_message = "no operation (for unmapping key bindings)"
    )]
    NoOperation,

    // general navigation
    #[strum(
        serialize = "up",
        message = "up [<amount>]",
        detailed_message = "navigates up in the current context (by amount) (all)"
    )]
    NavigateUp(Option<u16>),

    #[strum(
        serialize = "down",
        message = "down [<amount>]",
        detailed_message = "navigates down in the current context (by amount) (all)"
    )]
    NavigateDown(Option<u16>),

    #[strum(
        serialize = "pageup",
        message = "pageup",
        detailed_message = "navigates up by several items (all)"
    )]
    NavigatePageUp,
    #[strum(
        serialize = "pagedown",
        message = "pagedown",
        detailed_message = "navigates down by several items (all)"
    )]
    NavigatePageDown,

    #[strum(
        serialize = "gotofirst",
        message = "gotofirst",
        detailed_message = "navigate to first element (all)"
    )]
    NavigateFirst,

    #[strum(
        serialize = "gotolast",
        message = "gotolast",
        detailed_message = "navigate to last element (all)"
    )]
    NavigateLast,

    #[strum(
        serialize = "left",
        message = "left",
        detailed_message = "nagivate left in the current context (all)"
    )]
    NavigateLeft,

    #[strum(
        serialize = "right",
        message = "right",
        detailed_message = "nagivate right in the current context (all)"
    )]
    NavigateRight,

    #[strum(
        serialize = "nextunread",
        message = "nextunread",
        detailed_message = "select next unread item (feed list, article list)"
    )]
    SelectNextUnread,

    #[strum(
        serialize = "_search",
        message = "_search",
        detailed_message = "open prompt to search"
    )]
    InputSearch,

    #[strum(
        serialize = "_abort",
        message = "abort",
        detailed_message = "abort current dialog"
    )]
    InputAbort,

    #[strum(
        serialize = "_submit",
        message = "submit",
        detailed_message = "submit current input"
    )]
    InputSubmit,

    #[strum(
        serialize = "_clear",
        message = "clear",
        detailed_message = "clear current input"
    )]
    InputClear,

    // Panels
    #[strum(
        serialize = "next",
        message = "next",
        detailed_message = "focus next panel until article content (all)"
    )]
    PanelFocusNext,
    #[strum(
        serialize = "prev",
        message = "prev",
        detailed_message = "focus previous panel until feed list (all)"
    )]
    PanelFocusPrevious,
    #[strum(
        serialize = "nextc",
        message = "nextc",
        detailed_message = "focus next panel, cycling back to feed list (all)"
    )]
    PanelFocusNextCyclic,
    #[strum(
        serialize = "prevc",
        message = "prevc",
        detailed_message = "focus previous panel, cycling back to article content (all)"
    )]
    PanelFocusPreviousCyclic,

    #[strum(
        serialize = "focus",
        message = "focus <panel>",
        detailed_message = "focuses the given panel (all)"
    )]
    PanelFocus(Panel),

    #[strum(
        serialize = "zen",
        message = "zen",
        detailed_message = "toggle distraction-free mode (article content)"
    )]
    ToggleDistractionFreeMode,

    #[strum(
        serialize = "resize",
        message = "resize [<resize-value>]",
        detailed_message = "resize panel by absolute or relative amount; no arg restores default"
    )]
    PanelResize(ResizeArg),

    // feed list
    #[strum(
        serialize = "sync",
        message = "sync [<sync-arg>]",
        detailed_message = "sync feeds (feed list)"
    )]
    FeedListSync(SyncArg),

    #[strum(
        serialize = "tagchangecolor",
        message = "tagchangecolor <color>",
        detailed_message = "change the color of the selected tag (feed list)"
    )]
    FeedListTagChangeColor(Color),

    #[strum(
        serialize = "rename",
        message = "rename <new name>",
        detailed_message = "rename the selected item (feed list)"
    )]
    FeedListRenameEntity(String),

    #[strum(
        serialize = "remove",
        message = "remove",
        detailed_message = "remove the selected childless item (feed list)"
    )]
    FeedListRemoveEntity,

    #[strum(
        serialize = "removeall",
        message = "removeall",
        detailed_message = "remove the selected item with children (feed list)"
    )]
    FeedListRemoveEntityWithChildren,

    #[strum(
        serialize = "feedchangeurl",
        message = "feedchangeurl",
        detailed_message = "change URL of the selected feed (feed list)"
    )]
    FeedListFeedChangeUrl(Option<Url>),

    #[strum(
        serialize = "yank",
        message = "yank",
        detailed_message = "yank the selected item (feed or category) for moving (feed list)"
    )]
    FeedListYankFeedOrCategory,

    #[strum(
        serialize = "paste",
        message = "paste <paste position>",
        detailed_message = "paste the yanked item before/after selected item (feed list)"
    )]
    FeedListPasteFeedOrCategory(PastePosition),

    #[strum(
        serialize = "toggle",
        message = "toggle",
        detailed_message = "toggle selected item open/closed (feed list)"
    )]
    FeedListToggleExpand,

    #[strum(
        serialize = "expandcategories",
        message = "expandcategories <scope>",
        detailed_message = "expands current selected item or all categories belonging to scope (feed list)"
    )]
    FeedListExpandCategories(ArticleScope),

    #[strum(
        serialize = "expand",
        message = "expand",
        detailed_message = "expands current selected item (feed list)"
    )]
    FeedListExpand,

    #[strum(
        serialize = "collapse",
        message = "collapse",
        detailed_message = "collapses the currently selected item (feed list)"
    )]
    FeedListCollapse,

    #[strum(
        serialize = "collapseall",
        message = "collapseall",
        detailed_message = "collapses all items (feed list)"
    )]
    FeedListCollapseAll,

    #[strum(
        serialize = "read",
        message = "read [<scope>]",
        detailed_message = "set all articles matching the scope in the target to read (feed list, article list)"
    )]
    ActionSetRead(ActionScope),

    #[strum(
        serialize = "unread",
        message = "unread <scope>",
        detailed_message = "set all articles matching the scope to unread (feed list, article list)"
    )]
    ActionSetUnread(ActionScope),

    #[strum(
        serialize = "mark",
        message = "mark <scope>",
        detailed_message = "marks all articles matching the scope (article list)"
    )]
    ActionSetMarked(ActionScope),

    #[strum(
        serialize = "unmark",
        message = "unmark <scope>",
        detailed_message = "unmarks all articles matching the scope (article list)"
    )]
    ActionSetUnmarked(ActionScope),

    #[strum(
        serialize = "flag",
        message = "flag <scope>",
        detailed_message = "flags all articles matching the scope (article list)"
    )]
    ActionSetFlagged(ActionScope),

    #[strum(
        serialize = "unflag",
        message = "unflag <scope>",
        detailed_message = "unflags all articles matching the scope (article list)"
    )]
    ActionSetUnflagged(ActionScope),

    #[strum(
        serialize = "flaginvert",
        message = "flaginvert <scope>",
        detailed_message = "inverts flagged articles (article list)"
    )]
    ActionFlagInvert(ActionScope),

    #[strum(
        serialize = "open",
        message = "open [<target>]",
        detailed_message = "opens a target (article, enclosure, comments, hint)"
    )]
    Open(OpenTarget),

    #[strum(
        serialize = "add",
        message = "add <target>",
        detailed_message = "add feed, category, tag (feeds, articles)"
    )]
    Add(Option<AddArg>),

    #[strum(
        serialize = "share",
        message = "share <share-target> [<share-arg>]",
        detailed_message = "share arg (article, enclosure, comments, hint)"
    )]
    Share(String, OpenTarget),

    #[strum(
        serialize = "sort",
        message = "sort [<sort-arg>]",
        detailed_message = "sort commands (by, reverse, clear, feeds)"
    )]
    Sort(SortArg),

    #[strum(
        serialize = "filter",
        message = "filter [<filter-arg>]",
        detailed_message = "filter commands (by, sticky, apply, clear)"
    )]
    Filter(FilterArg),

    #[strum(
        serialize = "tag",
        message = "tag <tag name> [<scope>]",
        detailed_message = "adds the tag to all articles matching the scope (article list)"
    )]
    ActionTagArticles(ActionScope, String),

    #[strum(
        serialize = "untag",
        message = "untag <tag name> [<scope>]",
        detailed_message = "removes the tag from all articles matching the scope (article list)"
    )]
    ActionUntagArticles(ActionScope, String),

    #[strum(
        serialize = "undo",
        message = "undo",
        detailed_message = "undos the last read/unread operation (all)"
    )]
    Undo,

    // article list commands
    #[strum(
        serialize = "show",
        message = "show <article scope>",
        detailed_message = "show only articles in the article scope (feed list, article list)"
    )]
    Show(ArticleScope),

    #[strum(
        serialize = "scrape",
        message = "scrape <article scope>",
        detailed_message = "scrape articles (article list, article content)"
    )]
    ActionScrape(ActionScope),

    // article list searching
    #[strum(
        serialize = "search",
        message = "search <search arg>",
        detailed_message = "search (articles, feeds, prev, next)"
    )]
    Search(SearchArg),

    #[strum(
        serialize = "imageload",
        message = "imageload <image load arg>",
        detailed_message = "load `visible` images or image for `hint <url hint>` (article content)"
    )]
    ContentImageLoad(ImageLoadArg),

    #[strum(
        serialize = "pipe",
        message = "pipe <in> <out> <command>",
        detailed_message = "pipes the article content through an exernal command (article content)"
    )]
    Pipe(PipeTarget, PipeTarget, String),

    #[strum(
        serialize = "query",
        message = "query <article query>",
        detailed_message = "executes a query on all articles (article list)"
    )]
    ArticleListQuery(ArticleQuery),

    #[strum(
        serialize = "importopml",
        message = "importopml <path>",
        detailed_message = "imports an OPML file from the given path (all)"
    )]
    ImportOpml(String),

    #[strum(
        serialize = "exportopml",
        message = "exportopml <path>",
        detailed_message = "exports an OPML file to the given path (all)"
    )]
    ExportOpml(String),

    // application
    #[strum(
        serialize = "quit",
        message = "quit",
        detailed_message = "quit eilmeldung (all)"
    )]
    ApplicationQuit,

    // command line
    #[strum(
        serialize = "cmd",
        message = "cmd [<command line content>]",
        detailed_message = "open command line with optional content (all)"
    )]
    #[allow(clippy::enum_variant_names)]
    CommandLineOpen(Option<String>),

    #[strum(
        serialize = "LOGOUT",
        message = "LOGOUT <confirmation>",
        detailed_message = "logout, NOTE: this will remove ALL LOCAL DATA! Pass `NOW` as parameter to confirm."
    )]
    Logout(String),

    #[strum(
        serialize = "helpinput",
        message = "helpinput",
        detailed_message = "show all input mappings (all)"
    )]
    HelpInput,

    #[strum(
        serialize = "confirm",
        message = "confirm <command>",
        detailed_message = "ask user for confirmation to execute command and, if positive, execute command (all)"
    )]
    #[allow(clippy::enum_variant_names)]
    CommandConfirm(Box<Command>),

    #[strum(
        serialize = "in",
        message = "in <panel> <command>",
        detailed_message = "execute command in the panel"
    )]
    In(Panel, Box<Command>),

    // redraw command
    #[strum(
        serialize = "redraw",
        message = "redraw",
        detailed_message = "redraw screen (all)"
    )]
    Redraw,

    #[strum(
        serialize = "clear",
        message = "clear",
        detailed_message = "clears the whole terminal screen (all)"
    )]
    Clear,

    #[strum(
        serialize = "refresh",
        message = "refresh",
        detailed_message = "refreshes contents of all panels according to selections (all)"
    )]
    Refresh,

    #[strum(
        serialize = "reloadconfig",
        message = "reloadconfig",
        detailed_message = "reload configuration file"
    )]
    ReloadConfig,

    #[strum(
        serialize = "theme",
        message = "theme [<theme-name>]",
        detailed_message = "changes to the given color theme (leave empty to unset theme)"
    )]
    ChangeTheme(Option<String>),

    // DEPRECATED
    #[strum(
        serialize = "feedadd",
        message = "deprecated",
        detailed_message = "use `add feed` instead"
    )]
    FeedListFeedAdd(Option<Url>, Option<String>),

    #[strum(
        serialize = "categoryadd",
        message = "deprecated",
        detailed_message = "use `add category` instead"
    )]
    FeedListCategoryAdd(String),

    #[strum(
        serialize = "tagadd",
        message = "deprecated",
        detailed_message = "use `add tag instead`"
    )]
    TagAdd(String, Option<Color>),

    #[strum(
        serialize = "openenclosure",
        message = "deprecated",
        detailed_message = "use `open enclosure [<enclosure type>] instead`"
    )]
    ArticleOpenEnclosure,

    #[strum(
        serialize = "sortreverse",
        message = "deprecated",
        detailed_message = "use `sort reverse` instead"
    )]
    ArticleListSortReverse,

    #[strum(
        serialize = "sortclear",
        message = "deprecated",
        detailed_message = "use `sort clear` instead"
    )]
    ArticleListSortClear,

    #[strum(
        serialize = "sortfeeds",
        message = "deprecated",
        detailed_message = "use `sort feeds` instead"
    )]
    FeedListSort,

    #[strum(
        serialize = "hintfollow",
        message = "deprecated",
        detailed_message = "use `open hint <url hint> instead`"
    )]
    ContentFollowHint,

    #[strum(
        serialize = "filtersticky",
        message = "deprecated",
        detailed_message = "use `filter sticky <query>` instead"
    )]
    ArticleListFilterSetSticky,

    #[strum(
        serialize = "filterapply",
        message = "deprecated",
        detailed_message = "use `filter apply` instead"
    )]
    ArticleListFilterApply,

    #[strum(
        serialize = "filterclear",
        message = "deprecated",
        detailed_message = "use `filter clear` instead"
    )]
    ArticleListFilterClear,

    #[strum(
        serialize = "searcharticles",
        message = "deprecated",
        detailed_message = "use `search articles` instead"
    )]
    ArticleListSearch(ArticleQuery),

    #[strum(
        serialize = "searchnext",
        message = "deprecated",
        detailed_message = "use `search next` instead"
    )]
    SearchNext,

    #[strum(
        serialize = "searchprev",
        message = "deprecated",
        detailed_message = "use `search prev` instead"
    )]
    SearchPrevious,

    #[strum(
        serialize = "hintshare",
        message = "deprecated",
        detailed_message = "use `share hint` instead"
    )]
    ContentShareHint(String, String),
}

impl Command {
    pub fn unwrap_in(&self, panel: Panel) -> Option<&Command> {
        if let Command::In(target_panel, command) = self {
            return (*target_panel == panel).then_some(command);
        }
        Some(self)
    }

    pub fn is_deprecated(&self) -> bool {
        self.get_message()
            .is_some_and(|msg| msg.starts_with("deprecated"))
    }
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Command::*;
        match self.clone() {
            NoOperation => write!(f, "no operation"),
            NavigateUp(None) => write!(f, "up"),
            NavigateUp(Some(amount)) => write!(f, "up by {amount}"),
            NavigateDown(None) => write!(f, "down"),
            NavigateDown(Some(amount)) => write!(f, "down by {amount}"),
            NavigatePageUp => write!(f, "page up"),
            NavigatePageDown => write!(f, "page down"),
            NavigateFirst => write!(f, "to first"),
            NavigateLast => write!(f, "to last"),
            NavigateLeft => write!(f, "left"),
            NavigateRight => write!(f, "right"),
            InputSearch => write!(f, "open find prompt"),
            InputAbort => write!(f, "abort current input"),
            InputSubmit => write!(f, "submit current input"),
            InputClear => write!(f, "clear current input"),
            PanelFocusNext => write!(f, "focus next"),
            PanelFocus(panel) => write!(f, "focus {}", panel),
            PanelFocusPrevious => write!(f, "focus previous"),
            PanelFocusNextCyclic => write!(f, "focus previous (wrapping)"),
            PanelFocusPreviousCyclic => write!(f, "focus next (wrapping)"),
            PanelResize(ResizeArg::Increase(amount)) => {
                write!(f, "increase size of panel by {amount}")
            }
            PanelResize(ResizeArg::Decrease(amount)) => {
                write!(f, "decrease size of panel by {amount}")
            }
            PanelResize(ResizeArg::Absolute(amount)) => write!(f, "set size of panel to {amount}"),
            PanelResize(ResizeArg::Default) => write!(f, "restore default size of panel"),
            ToggleDistractionFreeMode => write!(f, "distraction free mode"),
            FeedListToggleExpand => write!(f, "toggle selected node"),
            FeedListExpand => write!(f, "expand the selected node"),
            FeedListCollapse => write!(f, "collapse the selected node"),
            FeedListCollapseAll => write!(f, "collapse the selected node"),
            FeedListExpandCategories(ArticleScope::All) => write!(f, "expand all nodes"),
            FeedListExpandCategories(ArticleScope::Unread) => {
                write!(f, "expand all categories with unread items")
            }
            FeedListExpandCategories(ArticleScope::Marked) => {
                write!(f, "expand all categories with marked items")
            }
            FeedListRenameEntity(name) => write!(f, "rename selected to {name}"),
            FeedListRemoveEntity => write!(f, "remove selected"),
            FeedListRemoveEntityWithChildren => write!(f, "remove selected and its children"),
            FeedListFeedChangeUrl(Some(url)) => write!(f, "change url of selected feed to {url}"),
            FeedListFeedChangeUrl(None) => unreachable!(),
            FeedListYankFeedOrCategory => write!(f, "yank selected feed or category"),
            FeedListPasteFeedOrCategory(position) => {
                write!(
                    f,
                    "paste yanked feed or category {position} selected element"
                )
            }
            FeedListTagChangeColor(color) => {
                write!(f, "change color of tag to {}", color)
            }
            SelectNextUnread => write!(f, "select next unread"),
            Show(ArticleScope::Marked) => write!(f, "show only marked"),
            Show(ArticleScope::Unread) => write!(f, "show only unread"),
            Show(ArticleScope::All) => write!(f, "show all"),
            Share(share_target, open_target) => {
                write!(f, "share {share_target} with {open_target}")
            }
            Pipe(in_target, out_target, command) => {
                write!(f, "pipe {in_target} to {out_target} using {command}")
            }

            ActionScrape(action_scope) => write!(f, "scrape {action_scope}"),

            ImportOpml(path) => write!(f, "import OPML file from {path}"),
            ExportOpml(path) => write!(f, "export OPML file to {path}"),

            ApplicationQuit => write!(f, "quit application"),
            Redraw => write!(f, "redraw UI"),
            Clear => write!(f, "clear terminal"),
            Refresh => write!(f, "refresh UI"),
            CommandLineOpen(input) => write!(f, ":{}", input.unwrap_or_default()),
            Search(search_arg) => write!(f, "search {search_arg}"),
            Filter(filter_arg) => write!(f, "filter {filter_arg}"),
            ContentImageLoad(ImageLoadArg::Hint(hint)) => write!(f, "load image at {hint}"),

            FeedListSync(SyncArg::New) => write!(f, "sync new articles"),
            FeedListSync(SyncArg::Unread) => write!(f, "sync unread articles"),

            ActionSetRead(action_scope) => {
                write!(f, "mark {action_scope} as read",)
            }
            ActionSetUnread(action_scope) => write!(f, "mark {} as unread", action_scope),
            ActionSetMarked(action_scope) => write!(f, "mark {}", action_scope),
            ActionSetUnmarked(action_scope) => write!(f, "unmark {}", action_scope),
            ActionSetFlagged(action_scope) => write!(f, "flag {}", action_scope),
            ActionSetUnflagged(action_scope) => write!(f, "unflag {}", action_scope),
            ActionFlagInvert(action_scope) => write!(f, "invert flags {}", action_scope),
            Open(open_target) => write!(f, "open {} in browser", open_target),
            Sort(sort_arg) => write!(f, "sort {sort_arg}"),
            Add(Some(add_arg)) => write!(f, "add {add_arg}"),
            ActionTagArticles(action_scope, tag) => {
                write!(f, "add #{} to {}", tag, action_scope)
            }
            ActionUntagArticles(action_scope, tag) => {
                write!(f, "remove #{} from {}", tag, action_scope)
            }
            Logout(_) => write!(
                f,
                "logout from provider, NOTE: this will remove ALL LOCAL DATA!"
            ),
            HelpInput => write!(f, "show help on input mappings"),
            Undo => write!(f, "undos the last read/unread operation"),
            ChangeTheme(Some(theme_name)) => write!(f, "change color theme to {theme_name}"),
            ChangeTheme(None) => write!(f, "unset theme"),
            ReloadConfig => write!(f, "reload configuration file"),
            CommandConfirm(command) => write!(f, "{}?", command),
            In(panel, command) => write!(f, "{command} in {panel}"),
            command => write!(f, "{}", command.get_message().unwrap()), // <- this must fail hard in
                                                                        // case of None
        }
    }
}

impl Command {
    pub(crate) fn is_async(&self) -> bool {
        use Command as C;
        match self {
            C::FeedListSync(..)
            | C::Add(..)
            | C::FeedListTagChangeColor(..)
            | C::FeedListRenameEntity(..)
            | C::FeedListRemoveEntity
            | C::FeedListRemoveEntityWithChildren
            | C::FeedListFeedChangeUrl(..)
            | C::FeedListPasteFeedOrCategory(..)
            | C::ImportOpml(..)
            | C::ExportOpml(..)
            | C::Logout(..) => true,
            C::CommandConfirm(command) => command.is_async(),
            C::In(_, command) => command.is_async(),
            _ => false,
        }
    }
}
