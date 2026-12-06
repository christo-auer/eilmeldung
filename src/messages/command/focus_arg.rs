use strum::EnumMessage;

use crate::prelude::*;
#[derive(
    Debug, Default, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString,
)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=focus_arg_expected)]
pub enum FocusArg {
    #[default]
    #[strum(message = "next", detailed_message = "next panel")]
    Next,

    #[strum(message = "prev", detailed_message = "previous panel")]
    Prev,

    #[strum(
        serialize = "nextc",
        message = "nextc",
        detailed_message = "next panel (cyclic)"
    )]
    NextCyclic,

    #[strum(
        serialize = "prevc",
        message = "prevc",
        detailed_message = "previous panel (cyclic)"
    )]
    PrevCyclic,

    #[strum(message = "panel", detailed_message = "panel")]
    Panel(Panel),
}

fn focus_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::FocusArgExpected
}

impl std::fmt::Display for FocusArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Panel(panel) => write!(f, "{panel} panel")?,
            arg => write!(f, "{}", arg.get_detailed_message().unwrap())?,
        }
        Ok(())
    }
}
