use crate::prelude::*;
use news_flash::models::Url;
use std::fmt::Display;
use strum::EnumMessage;

#[derive(Debug, Clone, strum::EnumString, strum::EnumIter, strum::EnumMessage, strum::AsRefStr)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=change_arg_expected)]
pub enum ChangeArg {
    #[strum(
        message = "name <name>",
        detailed_message = "name of selected item (feed, category, tag)"
    )]
    Name(String),

    #[strum(
        message = "color <color>",
        detailed_message = "color of selected item (tag)"
    )]
    Color(Option<Color>),

    #[strum(
        message = "url <url>",
        detailed_message = "URL of selected item (feed)"
    )]
    Url(Option<Url>),

    #[strum(
        message = "yank",
        detailed_message = "yank (mark copy moving) selected element (feed list)"
    )]
    Yank,

    #[strum(
        message = "paste <paste-position>",
        detailed_message = "yank (mark copy moving) selected element (feed list)"
    )]
    Paste(PastePosition),
}

fn change_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::ChangeArgExpected
}

impl Display for ChangeArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get_message().unwrap().fmt(f) // <- if this fails, it must fail hard
    }
}

impl Default for ChangeArg {
    fn default() -> Self {
        Self::Name("".to_owned())
    }
}
