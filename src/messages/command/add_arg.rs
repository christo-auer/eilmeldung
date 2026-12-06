use std::fmt::Display;

use news_flash::models::Url;

use crate::prelude::*;

#[derive(Debug, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=add_arg_expected)]
pub enum AddArg {
    #[strum(
        message = "feed <feed URL> [<label>]",
        detailed_message = "add a new feed with the given URL and optional label"
    )]
    Feed(Option<Url>, Option<String>),

    #[strum(
        message = "category <category name>",
        detailed_message = "add a new category with the given name (feed list)"
    )]
    Category(String),

    #[strum(
        message = "tag <tag name> [<color>]",
        detailed_message = "adds a new tag with the given name and optional color (feed list)"
    )]
    Tag(String, Option<Color>),
}

fn add_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::AddArgExpected
}

impl Display for AddArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Feed(Some(url), None) => write!(f, "feed {url} (automatic label)"),
            Self::Feed(Some(url), Some(label)) => write!(f, "feed {url} with label \"{label}\""),
            Self::Feed(None, _) => write!(f, "feed"),
            Self::Category(label) => write!(f, "category \"{label}\""),
            Self::Tag(name, Some(color)) => write!(f, "tag #{name} with color {color}"),
            Self::Tag(name, None) => write!(f, "tag #{name}"),
        }
    }
}
