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
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=help_arg_expected)]
pub enum HelpArg {
    #[default]
    #[strum(message = "input", detailed_message = "show key bindings")]
    Input,
    #[strum(
        message = "welcome",
        detailed_message = "shows the 'getting started' help popup"
    )]
    Welcome,
}

fn help_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::HelpArgExpected
}

impl Display for HelpArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get_message().unwrap().fmt(f) // <- if this fails, it must fail hard
    }
}
