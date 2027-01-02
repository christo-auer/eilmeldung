mod base16_theme;
mod border_theme;
mod config_file_manager;
mod constants;
mod dimension;
mod feed_list_content_identfier;
mod icon_set;
mod input_config;
mod login_configuration;
mod mouse;
mod share_target;
mod sync_stats;
mod theme;

use std::{path::Path, sync::LazyLock};

use crate::prelude::*;

use bytesize::ByteSize;

pub mod prelude {
    pub use super::base16_theme::{
        Base16Theme, Base16ThemeEntry, Base16ThemePolarity, Base16ToColorPaletteMapping,
    };
    pub use super::border_theme::BorderTheme;
    pub use super::config_file_manager::ConfigFileManager;
    pub use super::constants::{
        CONFIG_FILE, DEFAULT_CONFIG_ENCLOSURE_COMMAND, DEFAULT_CONFIG_TOML, PROJECT_DIRS,
    };
    pub use super::dimension::Dimension;
    pub use super::feed_list_content_identfier::{
        FeedListContentIdentifier, FeedListItemType, LabeledQuery,
    };
    pub use super::icon_set::IconSet;
    pub use super::input_config::InputConfig;
    pub use super::login_configuration::LoginConfiguration;
    pub use super::mouse::MouseConfig;
    pub use super::share_target::ShareTarget;
    pub use super::sync_stats::SyncStatsOutputFormat;
    pub use super::theme::Theme;
    pub use super::{ArticleScope, Config, ConfigError};
}

static HINT_CHARS: LazyLock<Vec<char>> = LazyLock::new(|| vec!['F', 'J', 'G', 'H', 'D', 'K']);
static HINT_NUMBERS: LazyLock<Vec<char>> =
    LazyLock::new(|| vec!['0', '1', '2', '3', '4', '5', '6', '7', '8', '9']);

#[derive(thiserror::Error, Debug)]
pub enum ConfigError {
    #[error("configuration could not be validated: {0}")]
    ValidationError(String),
    #[error("feed list content identifier could not be parsed: {0}")]
    FeedListContentIdentifierParseError(String),
    #[error("share target could not be parsed: {0}")]
    ShareTargetParseError(String),
    #[error("dimension could not be parsed: {0}")]
    DimensionParseError(String),
    #[error("invalid URL template for share target: {0}")]
    ShareTargetInvalidUrlError(#[from] url::ParseError),
    #[error("invalid target")]
    ShareTargetInvalid,
    #[error("invalid share command: {0}")]
    ShareTargetInvalidCommand(#[from] shell_words::ParseError),
    #[error("invalid secret or secret command")]
    SecretParseError,
    #[error("invalid secret command: {0}")]
    SecretCommandParseError(String),
    #[error("unable to execute secret command: {0}")]
    SecretCommandExecutionError(String),
    #[error("invalid login configuration: {0}")]
    LoginConfigurationInvalid(String),
}

#[derive(Debug, Clone, serde::Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ArticleContentType {
    PlainText,
    Markdown,
}

#[derive(Debug, Copy, Clone, serde::Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HintType {
    Letters,
    Numbers,
}

impl HintType {
    pub fn iter(self) -> impl Iterator<Item = String> {
        match self {
            HintType::Letters => lex_ordering(HINT_CHARS.to_owned()).unwrap(),
            HintType::Numbers => lex_ordering(HINT_NUMBERS.to_owned()).unwrap(),
        }
    }
}

#[derive(
    Copy,
    Clone,
    Eq,
    PartialEq,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    Default,
    strum::EnumIter,
    strum::EnumString,
    strum::EnumMessage,
    strum::AsRefStr,
    strum::Display,
)]
#[serde(rename_all = "snake_case")]
pub enum ArticleScope {
    #[strum(serialize = "all", message = "all", detailed_message = "all articles")]
    #[default]
    All,
    #[strum(
        serialize = "unread",
        message = "unread",
        detailed_message = "only unread articles"
    )]
    Unread,
    #[strum(
        serialize = "marked",
        message = "marked",
        detailed_message = "only marked articles"
    )]
    Marked,
}

impl ArticleScope {
    pub fn to_icon(self, config: &Config) -> char {
        use ArticleScope as A;
        match self {
            A::All => config.icon_set.all_icon(),
            A::Unread => config.icon_set.unread_icon(),
            A::Marked => config.icon_set.marked_icon(),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub input_config: InputConfig,
    pub mouse_config: MouseConfig,
    pub theme: Theme,
    pub icon_set: IconSet,
    pub border_theme: BorderTheme,
    pub refresh_fps: u64,
    pub network_timeout_seconds: u64,
    pub keep_articles_days: u16,
    pub welcome_popup: bool,

    pub startup_commands: Vec<Command>,

    pub sync_every_minutes: Option<u64>,

    pub after_sync_commands: Vec<Command>,

    pub notify_after_sync: bool,
    pub notify_after_sync_cmd: Option<String>,
    pub notify_after_sync_stats_format: SyncStatsOutputFormat,

    pub auto_reload_config: bool,

    pub article_images_auto_load: bool,
    pub article_images_height: Dimension,
    pub article_images_rounded_corners: bool,
    pub article_images_drop_shadow: bool,

    pub article_images_cache_size: ByteSize,

    pub feeds_label: String,
    pub last_synced_label: String,
    pub feed_label: String,
    pub category_label: String,
    pub categories_label: String,
    pub tags_label: String,
    pub tag_label: String,
    pub query_label: String,
    pub article_table: String,
    pub date_format: String,
    pub article_scope: ArticleScope,
    pub feed_list_scope: ArticleScope,

    pub article_list_show_position: bool,
    pub content_show_position: bool,

    pub shadows: bool,
    pub articles_after_selection: usize,
    pub auto_scrape: bool,
    pub thumbnail_show: bool,
    pub thumbnail_width: Dimension,
    pub thumbnail_height: Dimension,
    pub thumbnail_resize: Option<bool>,
    pub thumbnail_fetch_debounce_millis: u64,
    pub text_max_width: u16,
    pub content_preferred_type: Option<ArticleContentType>,
    pub hide_default_sort_order: bool,
    pub default_sort_order: SortOrder,
    pub zen_mode_show_header: bool,
    pub content_show_urls: bool,
    pub hint_type: HintType,

    pub feed_list_focused_width: Dimension,
    pub article_list_focused_width: Dimension,
    pub article_list_focused_height: Dimension,
    pub article_content_focused_height: Dimension,

    pub enclosure_command: String,
    pub video_enclosure_command: Option<String>,
    pub audio_enclosure_command: Option<String>,
    pub image_enclosure_command: Option<String>,

    pub feed_list: Vec<FeedListContentIdentifier>,
    pub feed_list_query_compute_unread: bool,

    pub tag_force_scope: Option<ArticleScope>,

    pub share_targets: Vec<ShareTarget>,

    pub login_setup: Option<LoginConfiguration>,

    pub cli_sync_stats_format: SyncStatsOutputFormat,

    pub cli_stats_format: SyncStatsOutputFormat,

    // DEPRECATED
    pub mouse_support: Option<bool>,
}

macro_rules! deprecated {
    ($name:expr) => {
        if $name.is_some() {
            log::warn!(
                "configuration setting {} is deprecated and will be removed in future versions",
                stringify!($name).strip_prefix("self.").unwrap() // for this I should burn in hell
            )
        }
    };
}

impl Config {
    pub async fn on_after_load(&mut self, config_dir: &Path) -> color_eyre::Result<()> {
        self.input_config.on_after_load()?;
        self.mouse_config.on_after_load()?;

        if let Some(sync_interval) = self.sync_every_minutes
            && sync_interval == 0
        {
            return Err(color_eyre::eyre::eyre!(
                "sync_every_minutes must at least be 1"
            ));
        }

        self.theme
            .on_after_load(&config_dir.join("themes/"))
            .await?;

        deprecated!(self.mouse_support);
        deprecated!(self.content_preferred_type);
        deprecated!(self.thumbnail_resize);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;
    use std::str::FromStr;

    use crate::config::config_file_manager::ConfigFileManager;
    use crate::prelude::{KeySequence, MouseInput};

    #[test]
    fn unmap_empty_input_mapping() {
        let mut config = ConfigFileManager::load_default_config_with_overlay(
            config::File::from_str("input_config.mappings.x = []", config::FileFormat::Toml),
        )
        .unwrap();
        config.input_config.on_after_load().unwrap();
        assert!(
            !config
                .input_config
                .mappings
                .contains_key(&KeySequence::from_str("x").unwrap())
        );
    }

    #[test]
    fn unmap_empty_mouse_mapping() {
        let mut config =
            ConfigFileManager::load_default_config_with_overlay(config::File::from_str(
                "mouse_config.feeds_mappings.down = []",
                config::FileFormat::Toml,
            ))
            .unwrap();
        config.mouse_config.on_after_load().unwrap();
        assert!(
            !config
                .mouse_config
                .feeds_mappings
                .contains_key(&MouseInput::Just(
                    ratatui::crossterm::event::MouseEventKind::ScrollDown
                ))
        );
    }

    #[rstest]
    #[case(r#""#)]
    #[case(
        r#"[mouse_config.articles_mappings]
           "middle" = ["open"]"#
    )]
    #[case(
        r#"[mouse_config]
           scroll_debounce_millis = 100"#
    )]
    #[case(
        r#"[input_config]
        scroll_amount = 10"#
    )]
    #[case(
        r#"[input_config.mappings]
        "up"        = ["move up"]"#
    )]
    #[case(
        r#"[theme]
        base16_theme = "uwunicorn""#
    )]
    fn valid_partial_config(#[case] toml: &str) {
        assert!(
            ConfigFileManager::load_default_config_with_overlay(config::File::from_str(
                toml,
                config::FileFormat::Toml
            ))
            .is_ok()
        )
    }
}
