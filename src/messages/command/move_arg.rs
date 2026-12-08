use crate::prelude::*;
use std::fmt::Display;

use strum::EnumMessage;

#[derive(Debug, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=move_arg_expected)]
pub enum MoveArg {
    #[strum(message = "up", detailed_message = "up")]
    Up(Option<u16>),

    #[strum(message = "down", detailed_message = "up")]
    Down(Option<u16>),

    #[strum(message = "left", detailed_message = "left")]
    Left,

    #[strum(message = "right", detailed_message = "right")]
    Right,

    #[strum(message = "pageup", detailed_message = "page up")]
    PageUp,

    #[strum(message = "pagedown", detailed_message = "page down")]
    PageDown,

    #[strum(message = "first", detailed_message = "first element/top")]
    First,

    #[strum(message = "last", detailed_message = "last element/bottom")]
    Last,

    #[strum(message = "nextunread", detailed_message = "next unread element")]
    NextUnread,
}

fn move_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::MoveArgExpected
}

impl Display for MoveArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_message().unwrap())
    }
}

impl Default for MoveArg {
    fn default() -> Self {
        MoveArg::Down(Some(1))
    }
}
