#[derive(Debug, Clone, Copy, serde::Deserialize, strum::EnumString)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum InputPromptAction {
    Abort,
    Submit,
    Clear,
    Prev,
    Next,
    Complete,
    CompleteBack,
}
