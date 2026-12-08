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
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=paste_position_expected)]
pub enum PastePosition {
    #[default]
    #[strum(
        message = "after",
        detailed_message = "position after the current element"
    )]
    After,
    #[strum(
        message = "before",
        detailed_message = "position before the current element"
    )]
    Before,
}

fn paste_position_expected(_: &str) -> CommandParseError {
    CommandParseError::PastePositionExpected
}

impl Display for PastePosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get_message().unwrap().fmt(f) // <- if this fails, it must fail hard
    }
}
