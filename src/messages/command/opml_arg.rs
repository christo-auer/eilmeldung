use crate::prelude::*;
use std::fmt::Display;
use strum::EnumMessage;

#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    strum::EnumString,
    strum::EnumIter,
    strum::EnumMessage,
    strum::AsRefStr,
)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=opml_arg_expected)]
pub enum OpmlArg {
    #[default]
    #[strum(message = "import <file-path>", detailed_message = "import OPML file")]
    Import,

    #[strum(message = "export <file-path>", detailed_message = "export OPML file")]
    Export,
}

fn opml_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::OpmlArgExpected
}

impl Display for OpmlArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get_message().unwrap().fmt(f) // <- if this fails, it must fail hard
    }
}
