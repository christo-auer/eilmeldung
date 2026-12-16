use std::fmt::Display;

use crate::prelude::*;

#[derive(
    Debug, Default, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString,
)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=search_arg_expected)]
pub enum SearchArg {
    #[default]
    #[strum(
        message = "prompt",
        detailed_message = "opens a search prompt (dependent on context)"
    )]
    Prompt,

    #[strum(message = "next", detailed_message = "search next element")]
    Next,

    #[strum(
        message = "articles <query>",
        detailed_message = "search articles (e.g., unread, #tag, etc.)"
    )]
    Articles(ArticleQuery),

    #[strum(
        message = "feeds <search-term>",
        detailed_message = "search feeds (e.g. \"rust\", /regex/)"
    )]
    Feeds(Option<SearchTerm>),

    #[strum(message = "prev", detailed_message = "search previous element")]
    Prev,
}

fn search_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::SearchArgExpected
}

impl Display for SearchArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Prompt => Ok(()),
            Self::Articles(query) => write!(f, "articles by {}", query.query_string()),
            Self::Feeds(Some(search_term)) => write!(f, "feeds by {search_term}"),
            Self::Feeds(None) => write!(f, "feeds"),
            Self::Next => write!(f, "next"),
            Self::Prev => write!(f, "previous"),
        }
    }
}
