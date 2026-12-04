use std::fmt::Display;

use crate::prelude::*;

#[derive(Debug, Clone, strum::EnumIter, strum::EnumMessage, strum::AsRefStr, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum FilterArg {
    #[strum(
        serialize = "by",
        message = "by <query>",
        detailed_message = "filter by query (e.g., unread, #tag, etc.)"
    )]
    By(ArticleQuery),

    #[strum(
        serialize = "sticky",
        message = "sticky <query>",
        detailed_message = "filter sticky by query (e.g., unread, #tag, etc.)"
    )]
    Sticky(ArticleQuery),

    #[strum(
        serialize = "apply",
        message = "apply",
        detailed_message = "apply filter again"
    )]
    Apply,

    #[strum(
        serialize = "clear",
        message = "clear",
        detailed_message = "clear (deactivate) filter"
    )]
    Clear,
}

impl Display for FilterArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::By(query) => write!(f, "by {}", query.query_string()),
            Self::Sticky(query) => write!(f, "by {} (sticky)", query.query_string()),
            Self::Clear => write!(f, "clear"),
            Self::Apply => write!(f, "apply"),
        }
    }
}

impl Default for FilterArg {
    fn default() -> Self {
        Self::By(Default::default())
    }
}
