use std::fmt::Display;

use crate::prelude::*;

#[derive(Debug, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=sort_arg_expected)]
pub enum SortArg {
    #[strum(message = "by <sort-order>", detailed_message = "sort by sort order")]
    By(SortOrder),

    #[strum(message = "reverse", detailed_message = "reverse sort order")]
    Reverse,

    #[strum(message = "clear", detailed_message = "clear sort order")]
    Clear,

    #[strum(message = "feeds", detailed_message = "sort feeds (cannot be undone!)")]
    Feeds,
}

fn sort_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::SortArgExpected
}

impl Display for SortArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::By(order) => write!(f, "by {order}"),
            Self::Reverse => write!(f, "reverse"),
            Self::Clear => write!(f, "clear"),
            Self::Feeds => write!(f, "feeds"),
        }
    }
}

impl Default for SortArg {
    fn default() -> Self {
        Self::By(Default::default())
    }
}
