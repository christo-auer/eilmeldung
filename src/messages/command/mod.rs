mod action_scope;
mod add_arg;
mod change_arg;
mod collapse_arg;
mod command_sequence;
mod enclosure_type;
mod expand_arg;
mod filter_arg;
mod focus_arg;
mod image_load_arg;
mod move_arg;
mod open_target;
mod opml_arg;
mod panel;
mod parse;
mod parse_error;
mod paste_position;
mod pipe_target;
mod remove_arg;
mod resize_arg;
mod search_arg;
mod sort_arg;
mod sync_arg;

use news_flash::models::Url;
use std::fmt::Display;
use strum::EnumMessage;

pub mod prelude {
    pub use super::Command;
    pub use super::action_scope::ActionScope;
    pub use super::add_arg::AddArg;
    pub use super::change_arg::ChangeArg;
    pub use super::collapse_arg::CollapseArg;
    pub use super::command_sequence::CommandSequence;
    pub use super::enclosure_type::EnclosureType;
    pub use super::expand_arg::ExpandArg;
    pub use super::filter_arg::FilterArg;
    pub use super::focus_arg::FocusArg;
    pub use super::image_load_arg::ImageLoadArg;
    pub use super::move_arg::MoveArg;
    pub use super::open_target::OpenTarget;
    pub use super::opml_arg::OpmlArg;
    pub use super::panel::Panel;
    pub use super::parse_error::CommandParseError;
    pub use super::paste_position::PastePosition;
    pub use super::pipe_target::PipeTarget;
    pub use super::remove_arg::RemoveArg;
    pub use super::resize_arg::ResizeArg;
    pub use super::search_arg::SearchArg;
    pub use super::sort_arg::SortArg;
    pub use super::sync_arg::SyncArg;
}

use crate::prelude::*;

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
        serialize = "move",
        message = "move <move-arg>",
        detailed_message = "move, i.e., move current selection and/or position"
    )]
    Move(MoveArg),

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
        serialize = "focus",
        message = "focus <panel-arg>",
        detailed_message = "changes focus (next, prev, nextc, prevc, panel <panel>) (all)"
    )]
    Focus(FocusArg),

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
        serialize = "remove",
        message = "remove",
        detailed_message = "remove selected item (feed list)"
    )]
    Remove(RemoveArg),

    #[strum(
        serialize = "toggle",
        message = "toggle",
        detailed_message = "toggle selected item open/closed (feed list)"
    )]
    FeedListToggleExpand,

    #[strum(
        serialize = "change",
        message = "change",
        detailed_message = "change name, color or url of selected entity (feed list)"
    )]
    Change(ChangeArg),

    #[strum(
        serialize = "expand",
        message = "expand [<article-scope>]",
        detailed_message = "expand current node or scope all/unread/marked (feed list)"
    )]
    FeedListExpand(ExpandArg),

    #[strum(
        serialize = "collapse",
        message = "collapse [<collapse-arg>]",
        detailed_message = "collapses the current or all categories (feed list)"
    )]
    FeedListCollapse(CollapseArg),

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
        serialize = "opml",
        message = "opml <opml-arg> <path>",
        detailed_message = "import or export feeds from or to OPML file"
    )]
    Opml(OpmlArg, String),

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
        message = "feedadd",
        detailed_message = "use `add feed` instead"
    )]
    FeedListFeedAdd(Option<Url>, Option<String>),

    #[strum(
        serialize = "categoryadd",
        message = "categoryadd",
        detailed_message = "use `add category` instead"
    )]
    FeedListCategoryAdd(String),

    #[strum(
        serialize = "tagadd",
        message = "tagadd",
        detailed_message = "use `add tag` instead"
    )]
    TagAdd(String, Option<Color>),

    #[strum(
        serialize = "openenclosure",
        message = "openenclosure",
        detailed_message = "use `open enclosure [<enclosure type>]` instead"
    )]
    ArticleOpenEnclosure,

    #[strum(
        serialize = "sortreverse",
        message = "sortreverse",
        detailed_message = "use `sort reverse` instead"
    )]
    ArticleListSortReverse,

    #[strum(
        serialize = "sortclear",
        message = "sortclear",
        detailed_message = "use `sort clear` instead"
    )]
    ArticleListSortClear,

    #[strum(
        serialize = "sortfeeds",
        message = "sortfeeds",
        detailed_message = "use `sort feeds` instead"
    )]
    FeedListSort,

    #[strum(
        serialize = "hintfollow",
        message = "hintfollow",
        detailed_message = "use `open hint <url hint>` instead"
    )]
    ContentFollowHint,

    #[strum(
        serialize = "filtersticky",
        message = "filtersticky",
        detailed_message = "use `filter sticky <query>` instead"
    )]
    ArticleListFilterSetSticky,

    #[strum(
        serialize = "filterapply",
        message = "filterapply",
        detailed_message = "use `filter apply` instead"
    )]
    ArticleListFilterApply,

    #[strum(
        serialize = "filterclear",
        message = "filterclear",
        detailed_message = "use `filter clear` instead"
    )]
    ArticleListFilterClear,

    #[strum(
        serialize = "searcharticles",
        message = "searcharticles",
        detailed_message = "use `search articles` instead"
    )]
    ArticleListSearch(ArticleQuery),

    #[strum(
        serialize = "searchnext",
        message = "searchnext",
        detailed_message = "use `search next` instead"
    )]
    SearchNext,

    #[strum(
        serialize = "searchprev",
        message = "searchprev",
        detailed_message = "use `search prev` instead"
    )]
    SearchPrevious,

    #[strum(
        serialize = "hintshare",
        message = "hintshare",
        detailed_message = "use `share <share-target> hint <hint>` instead"
    )]
    ContentShareHint(String, String),

    #[strum(
        serialize = "expandcategories",
        message = "expandcategories",
        detailed_message = "use `expand scope <scope>` instead"
    )]
    FeedListExpandCategories(ArticleScope),

    #[strum(
        serialize = "collapseall",
        message = "collapseall",
        detailed_message = "use `collapse all` instead"
    )]
    FeedListCollapseAll,

    #[strum(
        serialize = "next",
        message = "next",
        detailed_message = "use `focus next` instead"
    )]
    PanelFocusNext,

    #[strum(
        serialize = "prev",
        message = "prev",
        detailed_message = "use `focus prev` instead"
    )]
    PanelFocusPrevious,

    #[strum(
        serialize = "nextc",
        message = "nextc",
        detailed_message = "use `focus nextc` instead"
    )]
    PanelFocusNextCyclic,

    #[strum(
        serialize = "prevc",
        message = "prevc",
        detailed_message = "use `focus prevc` instead"
    )]
    PanelFocusPreviousCyclic,

    #[strum(
        serialize = "importopml",
        message = "importopml",
        detailed_message = "use `opml import` instead"
    )]
    ImportOpml(String),

    #[strum(
        serialize = "exportopml",
        message = "exportopml",
        detailed_message = "use `opml export` instead"
    )]
    ExportOpml(String),

    #[strum(
        serialize = "up",
        message = "up",
        detailed_message = "use `move up` instead"
    )]
    NavigateUp(Option<u16>),

    #[strum(
        serialize = "down",
        message = "down",
        detailed_message = "use `move down` instead"
    )]
    NavigateDown(Option<u16>),

    #[strum(
        serialize = "pageup",
        message = "pageup",
        detailed_message = "use `move pageup` instead"
    )]
    NavigatePageUp,
    #[strum(
        serialize = "pagedown",
        message = "pagedown",
        detailed_message = "use `move pagedown` instead"
    )]
    NavigatePageDown,

    #[strum(
        serialize = "gotofirst",
        message = "gotofirst",
        detailed_message = "use `move first` instead"
    )]
    NavigateFirst,

    #[strum(
        serialize = "gotolast",
        message = "gotolast",
        detailed_message = "use `move last` instead"
    )]
    NavigateLast,

    #[strum(
        serialize = "left",
        message = "left",
        detailed_message = "use `move left` instead"
    )]
    NavigateLeft,

    #[strum(
        serialize = "right",
        message = "right",
        detailed_message = "use `move right` instead"
    )]
    NavigateRight,

    #[strum(
        serialize = "nextunread",
        message = "nextunread",
        detailed_message = "use `move nextunread` instead"
    )]
    SelectNextUnread,

    #[strum(
        serialize = "rename",
        message = "rename",
        detailed_message = "use `change name` instead"
    )]
    FeedListRenameEntity(String),

    #[strum(
        serialize = "tagchangecolor",
        message = "tagchangecolor",
        detailed_message = "use `change color` instead"
    )]
    FeedListTagChangeColor(Color),

    #[strum(
        serialize = "feedchangeurl",
        message = "feedchangeurl",
        detailed_message = "use `change url` instead"
    )]
    FeedListFeedChangeUrl(Option<Url>),

    #[strum(
        serialize = "yank",
        message = "yank",
        detailed_message = "use `change yank` instead"
    )]
    FeedListYankFeedOrCategory,

    #[strum(
        serialize = "paste",
        message = "paste <paste position>",
        detailed_message = "use `change paste` instead"
    )]
    FeedListPasteFeedOrCategory(PastePosition),

    #[strum(
        serialize = "removeall",
        message = "removeall",
        detailed_message = "use `remove all` instead"
    )]
    FeedListRemoveEntityWithChildren,

    #[strum(
        serialize = "_deprecated",
        message = "_deprecated",
        detailed_message = "deprecation warning for command"
    )]
    Deprecated(Box<Command>),
}

impl Command {
    pub fn unwrap_in(&self, panel: Panel) -> Option<&Command> {
        if let Command::In(target_panel, command) = self {
            return (*target_panel == panel).then_some(command);
        }
        Some(self)
    }

    pub fn is_deprecated(&self) -> bool {
        use Command as C;
        matches!(
            self,
            C::FeedListFeedAdd(..)
                | C::FeedListCategoryAdd(..)
                | C::TagAdd(..)
                | C::ArticleOpenEnclosure
                | C::ArticleListSortReverse
                | C::ArticleListSortClear
                | C::FeedListSort
                | C::ContentFollowHint
                | C::ArticleListFilterSetSticky
                | C::ArticleListFilterApply
                | C::ArticleListFilterClear
                | C::ArticleListSearch(..)
                | C::SearchNext
                | C::SearchPrevious
                | C::ContentShareHint(..)
                | C::FeedListExpandCategories(..)
                | C::FeedListCollapseAll
                | C::PanelFocusNext
                | C::PanelFocusPrevious
                | C::PanelFocusNextCyclic
                | C::PanelFocusPreviousCyclic
                | C::ImportOpml(..)
                | C::ExportOpml(..)
                | C::NavigateUp(..)
                | C::NavigateDown(..)
                | C::NavigatePageUp
                | C::NavigatePageDown
                | C::NavigateFirst
                | C::NavigateLast
                | C::NavigateLeft
                | C::NavigateRight
                | C::SelectNextUnread
                | C::FeedListRenameEntity(..)
                | C::FeedListTagChangeColor(..)
                | C::FeedListFeedChangeUrl(..)
                | C::FeedListYankFeedOrCategory
                | C::FeedListPasteFeedOrCategory(..)
                | C::FeedListRemoveEntityWithChildren,
        )
    }
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Command as C;
        match self.clone() {
            C::NoOperation => write!(f, "no operation"),
            C::Move(MoveArg::Up(None)) => write!(f, "up"),
            C::Move(MoveArg::Up(Some(amount))) => write!(f, "up by {amount}"),
            C::Move(MoveArg::Down(None)) => write!(f, "down"),
            C::Move(MoveArg::Down(Some(amount))) => write!(f, "down by {amount}"),
            C::Move(MoveArg::PageUp) => write!(f, "page up"),
            C::Move(MoveArg::PageDown) => write!(f, "page down"),
            C::Move(MoveArg::First) => write!(f, "to first"),
            C::Move(MoveArg::Last) => write!(f, "to last"),
            C::Move(MoveArg::Left) => write!(f, "left"),
            C::Move(MoveArg::Right) => write!(f, "right"),
            C::Move(MoveArg::NextUnread) => write!(f, "select next unread"),
            C::InputSearch => write!(f, "open find prompt"),
            C::InputAbort => write!(f, "abort current input"),
            C::InputSubmit => write!(f, "submit current input"),
            C::InputClear => write!(f, "clear current input"),
            C::Focus(focus_arg) => write!(f, "focus {focus_arg}"),
            C::PanelResize(ResizeArg::Increase(amount)) => {
                write!(f, "increase size of panel by {amount}")
            }
            C::PanelResize(ResizeArg::Decrease(amount)) => {
                write!(f, "decrease size of panel by {amount}")
            }
            C::PanelResize(ResizeArg::Absolute(amount)) => {
                write!(f, "set size of panel to {amount}")
            }
            C::PanelResize(ResizeArg::Default) => write!(f, "restore default size of panel"),
            C::ToggleDistractionFreeMode => write!(f, "distraction free mode"),
            C::FeedListToggleExpand => write!(f, "toggle selected node"),
            C::FeedListExpand(ExpandArg::Current) => write!(f, "expand the selected node"),
            C::FeedListExpand(ExpandArg::Scope(ArticleScope::All)) => {
                write!(f, "expand all categories")
            }
            C::FeedListExpand(ExpandArg::Scope(article_scope)) => {
                write!(f, "expand categories with {article_scope} items")
            }
            C::FeedListCollapse(CollapseArg::All) => write!(f, "collapse all categories"),
            C::FeedListCollapse(CollapseArg::Current) => write!(f, "collapse current category"),
            C::Remove(remove_arg) => write!(f, "remove {remove_arg}"),
            C::Change(ChangeArg::Color(Some(color))) => {
                write!(f, "change color of selected tag to {}", color)
            }
            C::Change(ChangeArg::Url(Some(url))) => {
                write!(f, "change url of selected feed to {url}")
            }
            C::Change(ChangeArg::Name(name)) => write!(f, "rename selected item to {name}"),
            C::Change(ChangeArg::Yank) => write!(f, "yank selected feed or category"),
            C::Change(ChangeArg::Paste(position)) => {
                write!(
                    f,
                    "paste yanked feed or category {position} selected element"
                )
            }
            C::Show(ArticleScope::Marked) => write!(f, "show only marked"),
            C::Show(ArticleScope::Unread) => write!(f, "show only unread"),
            C::Show(ArticleScope::All) => write!(f, "show all"),
            C::Share(share_target, open_target) => {
                write!(f, "share {share_target} with {open_target}")
            }
            C::Pipe(in_target, out_target, command) => {
                write!(f, "pipe {in_target} to {out_target} using {command}")
            }

            C::ActionScrape(action_scope) => write!(f, "scrape {action_scope}"),

            C::Opml(OpmlArg::Import, path) => write!(f, "import OPML file from {path}"),
            C::Opml(OpmlArg::Export, path) => write!(f, "export OPML file to {path}"),

            C::ApplicationQuit => write!(f, "quit application"),
            C::Redraw => write!(f, "redraw UI"),
            C::Clear => write!(f, "clear terminal"),
            C::Refresh => write!(f, "refresh UI"),
            C::CommandLineOpen(input) => write!(f, ":{}", input.unwrap_or_default()),
            C::Search(search_arg) => write!(f, "search {search_arg}"),
            C::Filter(filter_arg) => write!(f, "filter {filter_arg}"),
            C::ContentImageLoad(ImageLoadArg::Hint(hint)) => write!(f, "load image at {hint}"),

            C::FeedListSync(SyncArg::New) => write!(f, "sync new articles"),
            C::FeedListSync(SyncArg::Unread) => write!(f, "sync unread articles"),

            C::ActionSetRead(action_scope) => {
                write!(f, "mark {action_scope} as read",)
            }
            C::ActionSetUnread(action_scope) => write!(f, "mark {} as unread", action_scope),
            C::ActionSetMarked(action_scope) => write!(f, "mark {}", action_scope),
            C::ActionSetUnmarked(action_scope) => write!(f, "unmark {}", action_scope),
            C::ActionSetFlagged(action_scope) => write!(f, "flag {}", action_scope),
            C::ActionSetUnflagged(action_scope) => write!(f, "unflag {}", action_scope),
            C::ActionFlagInvert(action_scope) => write!(f, "invert flags {}", action_scope),
            C::Open(open_target) => write!(f, "open {} in browser", open_target),
            C::Sort(sort_arg) => write!(f, "sort {sort_arg}"),
            C::Add(Some(add_arg)) => write!(f, "add {add_arg}"),
            C::ActionTagArticles(action_scope, tag) => {
                write!(f, "add #{} to {}", tag, action_scope)
            }
            C::ActionUntagArticles(action_scope, tag) => {
                write!(f, "remove #{} from {}", tag, action_scope)
            }
            C::Logout(_) => write!(
                f,
                "logout from provider, NOTE: this will remove ALL LOCAL DATA!"
            ),
            C::HelpInput => write!(f, "show help on input mappings"),
            C::Undo => write!(f, "undos the last read/unread operation"),
            C::ChangeTheme(Some(theme_name)) => write!(f, "change color theme to {theme_name}"),
            C::ChangeTheme(None) => write!(f, "unset theme"),
            C::ReloadConfig => write!(f, "reload configuration file"),
            C::CommandConfirm(command) => write!(f, "{}?", command),
            C::In(panel, command) => write!(f, "{command} in {panel}"),
            C::Deprecated(command) => write!(
                f,
                "{} is deprecated: {}",
                command.get_message().unwrap(),
                command.get_detailed_message().unwrap()
            ),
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
            | C::Remove(..)
            | C::FeedListRemoveEntityWithChildren
            | C::Change(..)
            | C::FeedListPasteFeedOrCategory(..)
            | C::Opml(..)
            | C::Logout(..) => true,
            C::CommandConfirm(command) => command.is_async(),
            C::In(_, command) => command.is_async(),
            _ => false,
        }
    }
}
