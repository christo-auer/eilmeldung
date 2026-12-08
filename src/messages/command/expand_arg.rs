use crate::prelude::*;

#[derive(
    Debug, Default, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString,
)]
#[strum(serialize_all = "lowercase", parse_err_ty = CommandParseError, parse_err_fn=expand_arg_expected)]
pub enum ExpandArg {
    #[default]
    #[strum(message = "current", detailed_message = "current category")]
    Current,

    #[strum(
        message = "scope",
        detailed_message = "categories with articles in scope"
    )]
    Scope(ArticleScope),
}

fn expand_arg_expected(_: &str) -> CommandParseError {
    CommandParseError::ExpandArgExpected
}

impl std::fmt::Display for ExpandArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Current => write!(f, "expand current category"),
            Self::Scope(ArticleScope::All) => write!(f, "all categories"),
            Self::Scope(article_scope) => write!(f, "categories with {article_scope} articles"),
        }
    }
}
