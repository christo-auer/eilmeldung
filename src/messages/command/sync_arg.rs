use crate::prelude::*;
use std::fmt::Display;

use strum::EnumMessage;

#[derive(
    Debug, Default, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString,
)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=sync_arg_expected)]
pub enum SyncArg {
    #[default]
    #[strum(message = "new", detailed_message = "sync only new message")]
    New,

    #[strum(message = "unread", detailed_message = "sync all unread messages")]
    Unread,
}

fn sync_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::SyncArgExpected
}

impl Display for SyncArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_message().unwrap())
    }
}
