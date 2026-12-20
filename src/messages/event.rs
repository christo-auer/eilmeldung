use std::{collections::HashMap, process::ExitStatus, sync::Arc};

use image::DynamicImage;
use news_flash::{
    DiscoverResult,
    error::NewsFlashError,
    models::{ArticleID, Category, FatArticle, Feed, FeedID, Tag, Thumbnail},
};
use ratatui_image::picker::Picker;

use crate::prelude::*;

#[derive(thiserror::Error, Debug)]
pub enum AsyncOperationError {
    #[error("news flash error: {0}")]
    NewsFlashError(#[from] NewsFlashError),

    #[error("error report: {0}")]
    Report(#[from] color_eyre::Report),

    #[error("image fetch error: {0}")]
    ImageFetchError(String),

    #[error("feed parse error: {0}")]
    FeedParseError(#[from] news_flash::error::FeedParserError),

    #[error("reqwest or middleware error: {0}")]
    ReqwestError(#[from] reqwest::Error),
}

#[derive(Debug)]
pub enum Event {
    ArticlesSelected(AugmentedArticleFilter),
    ArticleSelected(Option<ArticleID>),

    AsyncSync,
    AsyncSyncFinished(HashMap<FeedID, Vec<ArticleID>>),

    AsyncSyncUnread,
    AsyncSyncUnreadFinished(HashMap<FeedID, Vec<ArticleID>>),

    AsyncArticleThumbnailFetch(ArticleID),
    AsyncArticleThumbnailFetchFinished(ArticleID, Option<Thumbnail>),

    AsyncImageFetch(String),
    AsyncImageFetchFinished(String, DynamicImage),

    AsyncArticleFatFetch,
    AsyncArticleFatFetchFinished(FatArticle),

    AsyncScrapeArticles,
    AsyncScrapeArticlesFinished(Vec<ArticleID>),

    AsyncPipeArticle,
    AsyncPipeArticleFinished(ArticleID, ExitStatus, Option<String>, Option<String>),

    AsyncArticlesMark,
    AsyncArticlesMarkFinished,

    AsyncArticleTag,
    AsyncArticleTagFinished,

    AsyncArticleUntag,
    AsyncArticleUntagFinished,

    AsyncTagAdd,
    AsyncTagAddFinished(Tag),

    AsyncTagRemove,
    AsyncTagRemoveFinished,

    AsyncFeedAdd,
    AsyncFeedAddFinished(Feed),

    AsyncDiscoverFeeds,
    AsyncDiscoverFeedsFinished(Option<String>, DiscoverResult),

    FeedSelected(Option<String>, Feed),

    AsyncFeedFetch,
    AsyncFeedFetchFinished(FeedID, Vec<ArticleID>),

    AsyncCategoryAdd,
    AsyncCategoryAddFinished(Category),

    AsyncFeedRename,
    AsyncRenameFeedFinished(Feed),

    AsyncCategoryRename,
    AsyncCategoryRenameFinished(Category),

    AsyncCategoryRemove,
    AsyncCategoryRemoveFinished,

    AsyncFeedRemove,
    AsyncFeedRemoveFinished,

    AsyncFeedUrlChange,
    AsyncFeedUrlChangeFinished,

    AsyncTagEdit,
    AsyncTagEditFinished(Tag),

    AsyncOperationFailed(AsyncOperationError, Box<Event>),

    AsyncSetOffline,
    AsyncSetOfflineFinished(bool),

    AsyncSetAllRead,
    AsyncSetAllReadFinished,

    AsyncFeedSetRead,
    AsyncFeedSetReadFinished,

    AsyncCategorySetRead,
    AsyncCategorySetReadFinished,

    AsyncTagSetRead,
    AsyncTagSetReadFinished,

    AsyncArticlesSetRead,
    AsyncArticlesSetReadFinished,

    AsyncFeedMove,
    AsyncFeedMoveFinished,

    AsyncCategoryMove,
    AsyncCategoryMoveFinished,

    AsyncImportOpml,
    AsyncImportOpmlFinished,

    AsyncLogout,
    AsyncLogoutFinished,

    ConfigFileChanged,
    ConfigReloaded(Arc<Config>),

    Tick, // general tick for animations and regular updates

    // messaging/status
    Tooltip(Tooltip<'static>),

    // popup related events
    Popup(PopupEvent),

    // application
    ApplicationStarted,
    ApplicationStateChanged(AppState),

    // panel areas changed
    PanelAreasChanged(PanelAreas),

    // mouse click on article list at screen column and row offset from top of inner area
    MouseArticleSelect(u16, u16),

    // mouse click on feed list at screen position (col, row)
    MouseFeedSelect(u16, u16),

    // terminal resized
    Resized(u16, u16),

    // new image protocol picker
    ImageProtocolPickerUpdated(Picker),

    // connectivity
    ConnectionAvailable,
    ConnectionLost(ConnectionLostReason),
}

impl Event {
    pub fn caused_model_update(&self) -> bool {
        use Event::*;

        matches!(
            self,
            AsyncSyncFinished(_)
                | AsyncFeedAddFinished(_)
                | AsyncFeedFetchFinished(..)
                | AsyncPipeArticleFinished(..)
                | AsyncRenameFeedFinished(_)
                | AsyncCategoryRenameFinished(_)
                | AsyncArticleFatFetchFinished(_)
                | AsyncArticlesMarkFinished
                | AsyncArticleTagFinished
                | AsyncArticleUntagFinished
                | AsyncTagAddFinished(_)
                | AsyncTagRemoveFinished
                | AsyncTagEditFinished(_)
                | AsyncOperationFailed(..)
                | AsyncSetOfflineFinished(_)
                | AsyncSetAllReadFinished
                | AsyncFeedSetReadFinished
                | AsyncCategorySetReadFinished
                | AsyncTagSetReadFinished
                | AsyncArticlesSetReadFinished
                | AsyncImportOpmlFinished,
        )
    }
}
