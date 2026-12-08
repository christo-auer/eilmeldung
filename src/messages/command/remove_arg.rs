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
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=remove_arg_expected)]
pub enum RemoveArg {
    #[default]
    #[strum(message = "current", detailed_message = "only currently selected item")]
    Current,

    #[strum(
        message = "all",
        detailed_message = "current selected item and its children"
    )]
    All,
}

fn remove_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::RemoveArgExpected
}

impl Display for RemoveArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get_message().unwrap().fmt(f) // <- if this fails, it must fail hard
    }
}
