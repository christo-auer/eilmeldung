use crate::prelude::*;
use std::fmt::Display;
use strum::EnumMessage;

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    strum::EnumString,
    strum::EnumIter,
    strum::EnumMessage,
    strum::AsRefStr,
)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=pipe_target_expected)]
pub enum PipeTarget {
    #[strum(serialize = "null", message = "null", detailed_message = "null")]
    #[default]
    Null,

    #[strum(serialize = "html", message = "html", detailed_message = "HTML")]
    Html,

    #[strum(serialize = "md", message = "md", detailed_message = "markdown")]
    Markdown,
}

fn pipe_target_expected(_: &str) -> CommandParseError {
    CommandParseError::PipeTargetExpected
}

impl Display for PipeTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get_message().unwrap().fmt(f)
    }
}
