use crate::prelude::*;
#[derive(
    Debug,
    Default,
    Clone,
    strum::EnumIter,
    strum::EnumMessage,
    strum::AsRefStr,
    strum::EnumString,
    strum::Display,
)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=collapse_arg_expected)]
pub enum CollapseArg {
    #[default]
    #[strum(message = "current", detailed_message = "current category")]
    Current,

    #[strum(message = "all", detailed_message = "all categories")]
    All,
}

fn collapse_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::CollapseArgExpected
}
