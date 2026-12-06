use std::fmt::Display;

use crate::prelude::*;

#[derive(Debug, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=open_target_expected)]
pub enum OpenTarget {
    #[strum(
        message = "article [<scope>]",
        detailed_message = "currently selected article"
    )]
    Article(ActionScope),

    #[strum(message = "comments [<scope>]", detailed_message = "article comments")]
    Comments(ActionScope),

    #[strum(
        message = "enclosure [<enclosure-type>]",
        detailed_message = "enclosure of given type (audio, video, image; leave out for default)"
    )]
    Enclosure(Option<EnclosureType>),

    #[strum(message = "hint <hint>", detailed_message = "URL of hint")]
    Hint(String),
}

fn open_target_expected(_: &str) -> CommandParseError {
    CommandParseError::OpenTargetExpected
}

impl Display for OpenTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Article(scope) => write!(f, "{scope}"),
            Self::Comments(scope) => write!(f, "comments of {scope}"),
            Self::Enclosure(None) => write!(f, "default enclosure"),
            Self::Enclosure(Some(enclosure)) => write!(f, "{enclosure}"),
            Self::Hint(hint) => write!(f, "hint {hint}"),
        }
    }
}

impl Default for OpenTarget {
    fn default() -> Self {
        Self::Article(ActionScope::Current)
    }
}
