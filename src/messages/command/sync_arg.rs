use std::fmt::Display;

use strum::EnumMessage;

#[derive(
    Debug, Default, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum SyncArg {
    #[default]
    #[strum(message = "new", detailed_message = "sync only new message")]
    New,

    #[strum(message = "unread", detailed_message = "sync all unread messages")]
    Unread,
}

impl Display for SyncArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_message().unwrap())
    }
}
