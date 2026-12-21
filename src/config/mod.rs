mod base16_theme;
mod border_theme;
mod config_file_manager;
mod dimension;
mod feed_list_content_identfier;
mod icon_set;
mod input_config;
mod login_configuration;
mod mouse;
mod paths;
mod secret_store;
mod share_target;
mod sync_stats;
mod theme;

use std::{path::Path, sync::LazyLock};

use crate::prelude::*;

// a macro for pleasure for defining mappings in TOML syntax
macro_rules! toml_mappings {
    [$($key_seq:literal = [$($command_seq:literal),*])*] => {
        vec![$(($key_seq.into(), [$(Command::parse($command_seq, false).map_err(|_| color_eyre::eyre::eyre!("unable to parse mapping {} = {}", $key_seq, $command_seq)).unwrap()),*].into()),)*].into_iter().collect()
    };
}
use bytesize::ByteSize;
pub(crate) use toml_mappings;

pub mod prelude {
    pub use super::base16_theme::{
        Base16Theme, Base16ThemeEntry, Base16ThemePolarity, Base16ToColorPaletteMapping,
    };
    pub use super::border_theme::BorderTheme;
    pub use super::config_file_manager::ConfigFileManager;
    pub use super::dimension::Dimension;
    pub use super::feed_list_content_identfier::{
        FeedListContentIdentifier, FeedListItemType, LabeledQuery,
    };
    pub use super::icon_set::IconSet;
    pub use super::input_config::InputConfig;
    pub use super::login_configuration::LoginConfiguration;
    pub use super::login_configuration::Secret;
    pub use super::mouse::MouseConfig;
    pub use super::paths::{CONFIG_FILE, PROJECT_DIRS};
    pub use super::share_target::ShareTarget;
    pub use super::sync_stats::SyncStatsOutputFormat;
    pub use super::theme::Theme;
    pub use super::{ArticleListView, ArticleScope, Config, ConfigError};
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
    #[default]
    #[strum(serialize = "all", message = "all", detailed_message = "all articles")]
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

/// How the article list presents its articles.
#[derive(Debug, Copy, Clone, Default, serde::Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ArticleListView {
    /// one line per article
    #[default]
    Table,
    /// a grid of cards, each with the article's thumbnail
    Cards,
}

impl ArticleListView {
    pub fn toggled(self) -> Self {
        match self {
            ArticleListView::Table => ArticleListView::Cards,
            ArticleListView::Cards => ArticleListView::Table,
        }
    }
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
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub input_config: InputConfig,
    pub mouse_config: MouseConfig,
    pub theme: Theme,
    pub icon_set: IconSet,
    pub border_theme: BorderTheme,
    pub refresh_fps: u64,
    pub network_timeout_seconds: u64,
    pub keep_articles_days: u16,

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
    pub article_list_view: ArticleListView,
    pub article_card_width: u16,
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

impl Default for Config {
    fn default() -> Self {
        Self {
            refresh_fps: 10,
            network_timeout_seconds: 60,
            keep_articles_days: 30,

            startup_commands: Default::default(),
            sync_every_minutes: None,

            after_sync_commands: Default::default(),
            notify_after_sync: true,
            notify_after_sync_cmd: None,
            notify_after_sync_stats_format: SyncStatsOutputFormat::notify_default(),
            cli_sync_stats_format: SyncStatsOutputFormat::cli_default(),

            auto_reload_config: true,

            article_images_auto_load: true,
            article_images_height: Dimension::Percentage(30),
            article_images_rounded_corners: true,
            article_images_drop_shadow: true,
            article_images_cache_size: ByteSize::mib(512),

            feeds_label: "{icon} All {unread_count}".into(),
            feed_label: "{icon} {label} {unread_count}".into(),
            last_synced_label: "{icon} Last Synced".into(),
            category_label: "{icon} {label} {unread_count}".into(),
            categories_label: "{icon} Categories {unread_count}".into(),
            tags_label: "{icon} Tags {unread_count}".into(),
            tag_label: "{icon} {label} {unread_count/}{count:0}".into(),
            query_label: "{icon} {label} {unread_count/}{count:0}".into(),
            article_table: "{flagged},{read},{marked},{tag_icons},{age},{title}".into(),
            article_list_view: ArticleListView::Table,
            article_card_width: 32,
            date_format: "%m/%d %H:%M".into(),
            theme: Default::default(),
            icon_set: Default::default(),
            border_theme: Default::default(),
            input_config: Default::default(),
            mouse_config: Default::default(),
            article_scope: ArticleScope::Unread,
            feed_list_scope: ArticleScope::All,

            shadows: true,
            article_list_show_position: true,
            content_show_position: true,
            articles_after_selection: 3,
            auto_scrape: true,
            thumbnail_show: true,
            thumbnail_width: Dimension::Length(14),
            thumbnail_height: Dimension::Length(5),
            thumbnail_resize: None,
            thumbnail_fetch_debounce_millis: 500,
            text_max_width: 66,
            content_preferred_type: None,
            zen_mode_show_header: false,
            content_show_urls: false,
            hint_type: HintType::Letters,

            feed_list_focused_width: Dimension::Percentage(25),
            article_list_focused_width: Dimension::Percentage(75),
            article_list_focused_height: Dimension::Percentage(20),
            article_content_focused_height: Dimension::Percentage(80),

            default_sort_order: SortOrder::new(vec![SortKey::Date(SortDirection::Ascending)]),
            hide_default_sort_order: true,

            #[cfg(target_os = "macos")]
            enclosure_command: "open {url}".into(),

            #[cfg(any(target_os = "linux", target_os = "netbsd", target_os = "openbsd"))]
            enclosure_command: "xdg-open {url}".into(),

            #[cfg(target_os = "windows")]
            enclosure_command: "cmd /c start {url}".into(),

            video_enclosure_command: None,
            audio_enclosure_command: None,
            image_enclosure_command: None,

            feed_list: vec![
                FeedListContentIdentifier::Query(LabeledQuery {
                    label: "Today Unread".to_owned(),
                    query: "today unread".to_owned(),
                }),
                FeedListContentIdentifier::Query(LabeledQuery {
                    label: "Today Marked".to_owned(),
                    query: "today marked".to_owned(),
                }),
                FeedListContentIdentifier::Feeds(FeedListItemType::Tree),
                FeedListContentIdentifier::Categories(FeedListItemType::List),
                FeedListContentIdentifier::Tags(FeedListItemType::Tree),
            ],

            feed_list_query_compute_unread: true,
            tag_force_scope: None,

            share_targets: vec![
                ShareTarget::Clipboard,
                ShareTarget::Reddit,
                ShareTarget::Mastodon,
                ShareTarget::Instapaper,
                ShareTarget::Telegram,
            ],
            login_setup: None,

            // DEPRECATED
            mouse_support: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::Config;

    #[test]
    fn example_config_is_valid() {
        let toml = include_str!("../../examples/default-config.toml");
        let _: Config = toml::de::from_str(toml).expect("couldn't parse default-config.toml");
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
    fn partial_mouse_config_is_valid(#[case] toml: &str) {
        assert!(toml::de::from_str::<Config>(toml).is_ok())
    }
}
