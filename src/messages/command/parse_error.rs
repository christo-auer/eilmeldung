use crate::prelude::*;
use ratatui::style::ParseColorError;

#[derive(thiserror::Error, Debug)]
pub enum CommandParseError {
    #[error("expecting command")]
    CommandExpected,

    #[error("expecting command name: {0}")]
    CommandNameExpected(#[from] strum::ParseError),

    #[error("amount expected")]
    AmountExpected,

    #[error("expecting tag")]
    TagExpected,

    #[error("article scope expected")]
    ArticleScopeExpected,

    #[error("expecting color: {0}")]
    ColorExpected(#[from] ParseColorError),

    #[error("expecting URL: {0}")]
    URLExpected(#[from] url::ParseError),

    #[error("expecting panel")]
    PanelExpected,

    #[error("expecting position")]
    PositionExpected,

    #[error("action scope expected")]
    ActionScopeExpected,

    #[error("expecting article search query: {0}")]
    ArticleQueryExpected(#[from] QueryParseError),

    #[error("expecting share target")]
    ShareTargetExpected,

    #[error("expecting pipe target")]
    PipeTargetExpected,

    #[error("shell command expected")]
    ShellCommandExpected,

    #[error("expecting file path")]
    FilePathExpected,

    #[error("sort order expected: {0}")]
    SortOrderExpected(#[from] SortOrderParseError),

    #[error("enclosure type expected")]
    EnclosureTypeExpected,

    #[error("expecting `NOW` as parameter for confirmation")]
    ConfirmationExpected,

    #[error("search term expected (quoted string, regex or single word)")]
    SearchTermExpected,

    #[error("URL hint expected")]
    UrlHintExpected,

    #[error("Valid theme name expected")]
    ThemeNameExpected,

    #[error("Resize argument expected")]
    ResizeArgExpected,

    #[error("visible or hint <URL-hint> expected: {0}")]
    LoadImageArgExpected(String),

    #[error("open target expected")]
    OpenTargetExpected,

    #[error("sort target expected")]
    SortArgExpected,

    #[error("expecting a word")]
    WordExpected(String),

    #[error("expecting something: {0}")]
    SomethingExpected(String),

    #[error("unexpected")]
    Unexpected(String),

    #[error("command is deprecated: {0}")]
    Deprecated(String),

    #[error("filter argument expected")]
    FilterArgExpected,

    #[error("search argument expected")]
    SearchArgExpected,

    #[error("add argument expected")]
    AddArgExpected,

    #[error("sync argument expected")]
    SyncArgExpected,

    #[error("expand argument expected")]
    ExpandArgExpected,

    #[error("collapse argument expected")]
    CollapseArgExpected,

    #[error("focus argument expected")]
    FocusArgExpected,

    #[error("paste position expected")]
    PastePositionExpected,

    #[error("opml argument expected")]
    OpmlArgExpected,

    #[error("move argument expected")]
    MoveArgExpected,

    #[error("change argument expected")]
    ChangeArgExpected,

    #[error("remove arg expected")]
    RemoveArgExpected,

    #[error("help argument expected")]
    HelpArgExpected,
}
