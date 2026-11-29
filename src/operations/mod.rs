use std::{
    collections::HashMap,
    io::Cursor,
    process::{ExitStatus, Stdio},
    sync::Arc,
};

use image::{DynamicImage, ImageReader, imageops};
use log::error;
use news_flash::NewsFlash;
use news_flash::{
    DiscoverResult,
    models::{
        Article, ArticleFilter, ArticleID, Category, CategoryID, CategoryMapping, FatArticle, Feed,
        FeedID, FeedMapping, Marked, Read, Tag, TagID, Thumbnail, Url,
    },
};
use ratatui::style::Color;
use reqwest::Client;
use tokio::sync::{
    Mutex, OwnedSemaphorePermit, RwLock, RwLockReadGuard, RwLockWriteGuard, Semaphore,
    mpsc::UnboundedSender,
};
use tokio::task::spawn_blocking;

use crate::{
    messages::{
        Message,
        event::{AsyncOperationError, Event},
    },
    prelude::{PipeTarget, add_drop_shadow},
    undo::UndoOperation,
    utils::prepare_command,
};

type Result<T> = std::result::Result<T, AsyncOperationError>;

pub trait AsyncOperation: Send + std::marker::Sync + 'static {
    type Value: Send + std::marker::Sync;

    fn start_event(&self) -> Event;

    fn success_event(&self, value: Self::Value) -> Event;

    fn fail_event(&self, error: AsyncOperationError) -> Event {
        Event::AsyncOperationFailed(error, Box::new(self.start_event()))
    }

    fn operation(
        &self,
        ctx: &OperationContext,
    ) -> impl std::future::Future<Output = Result<Self::Value>> + Send;
}

#[derive(Clone)]
pub struct OperationContext {
    async_operation_mutex: Arc<Mutex<()>>,

    news_flash_lock: Arc<RwLock<NewsFlash>>,
    client_lock: Arc<RwLock<Client>>,
    client_get_request_semaphore: Arc<Semaphore>,
    undo_stack_lock: Arc<RwLock<Vec<UndoOperation>>>,
    message_sender: UnboundedSender<Message>,

    image_cache: Arc<RwLock<mini_moka::sync::Cache<String, Arc<image::DynamicImage>>>>,
}

pub struct OperationResources<'a> {
    pub news_flash: RwLockReadGuard<'a, NewsFlash>,
    pub client: RwLockReadGuard<'a, Client>,
    pub undo_stack: RwLockWriteGuard<'a, Vec<UndoOperation>>,
}

pub struct OperationResourcesMut<'a> {
    pub news_flash: RwLockWriteGuard<'a, NewsFlash>,
    pub client: RwLockReadGuard<'a, Client>,
    // pub undo_stack: RwLockWriteGuard<'a, Vec<UndoOperation>>,
}

impl OperationContext {
    pub fn new(
        message_sender: UnboundedSender<Message>,
        async_operation_mutex: Arc<Mutex<()>>,
        news_flash_lock: Arc<RwLock<NewsFlash>>,
        client_lock: Arc<RwLock<Client>>,
        client_get_request_semaphore: Arc<Semaphore>,
        undo_stack_lock: Arc<RwLock<Vec<UndoOperation>>>,
        image_cache: Arc<RwLock<mini_moka::sync::Cache<String, Arc<image::DynamicImage>>>>,
    ) -> Self {
        Self {
            message_sender,
            async_operation_mutex,
            news_flash_lock,
            client_lock,
            client_get_request_semaphore,
            undo_stack_lock,
            image_cache,
        }
    }
    pub async fn lock(&self) -> OperationResources<'_> {
        OperationResources {
            news_flash: self.news_flash_lock.read().await,
            client: self.client_lock.read().await,
            undo_stack: self.undo_stack_lock.write().await,
        }
    }

    pub async fn lock_mut(&self) -> OperationResourcesMut<'_> {
        OperationResourcesMut {
            news_flash: self.news_flash_lock.write().await,
            client: self.client_lock.read().await,
            // undo_stack: self.undo_stack_lock.write().await,
        }
    }

    pub async fn acquire_client_permit(&self) -> Result<OwnedSemaphorePermit> {
        Ok(Arc::clone(&self.client_get_request_semaphore)
            .acquire_owned()
            .await
            .map_err(|error| color_eyre::eyre::eyre!("unable to acquire lock: {error}"))?)
    }

    fn emit_event(&self, event: Event) -> Result<()> {
        Ok(self
            .message_sender
            .send(Message::Event(event))
            .map_err(|send_error| color_eyre::eyre::eyre!(send_error))?)
    }

    pub fn exec<C: AsyncOperation>(&self, call: C) {
        let ctx = self.clone();
        tokio::spawn(async move {
            let _lock = ctx.async_operation_mutex.lock().await;

            if let Err(error) = async {
                ctx.emit_event(call.start_event())?;

                let value = call.operation(&ctx).await?;

                ctx.emit_event(call.success_event(value))?;

                Ok::<(), AsyncOperationError>(())
            }
            .await
            {
                error!(
                    "Async call {} failed: {}",
                    std::any::type_name::<C>(),
                    error
                );
                let _ = ctx.emit_event(call.fail_event(error));
            }
        });
    }

    pub async fn get_cached_image(&self, url: &str) -> Option<Arc<DynamicImage>> {
        let cache = self.image_cache.read().await;
        cache.get(&url.to_string())
    }

    pub async fn set_cached_image(&self, url: &str, image: Arc<DynamicImage>) {
        let cache = self.image_cache.write().await;
        cache.insert(url.to_owned(), image);
    }
}

pub struct SetOffline(pub bool);

impl AsyncOperation for SetOffline {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncSetOffline
    }

    fn success_event(&self, _value: ()) -> Event {
        Event::AsyncSetOfflineFinished(self.0)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        Ok(res.news_flash.set_offline(self.0, &res.client).await?)
    }
}

pub struct Sync;

impl AsyncOperation for Sync {
    type Value = HashMap<FeedID, Vec<ArticleID>>;

    fn start_event(&self) -> Event {
        Event::AsyncSync
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncSyncFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        Ok(res.news_flash.sync(&res.client, Default::default()).await?)
    }
}

pub struct InitialSync;

impl AsyncOperation for InitialSync {
    type Value = HashMap<FeedID, Vec<ArticleID>>;

    fn start_event(&self) -> Event {
        Event::AsyncSyncUnread
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncSyncUnreadFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        Ok(res
            .news_flash
            .initial_sync(&res.client, Default::default())
            .await?)
    }
}

pub struct FetchThumbnail(pub ArticleID);

impl AsyncOperation for FetchThumbnail {
    type Value = Option<Thumbnail>;

    fn start_event(&self) -> Event {
        Event::AsyncArticleThumbnailFetch(self.0.to_owned())
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncArticleThumbnailFetchFinished(self.0.to_owned(), value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        Ok(res
            .news_flash
            .get_article_thumbnail(&self.0, None, &res.client)
            .await?)
    }
}

pub struct FetchFatArticle(pub ArticleID);

impl AsyncOperation for FetchFatArticle {
    type Value = FatArticle;

    fn start_event(&self) -> Event {
        Event::AsyncArticleFatFetch
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncArticleFatFetchFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        // Temporarily redirect stderr to suppress libxml xpath errors that would mess up the TUI
        let _stderr_redirect = crate::utils::prelude::StderrRedirect::new();

        Ok(
            if let Ok(fat_article) = res.news_flash.get_fat_article(&self.0).await
                && fat_article.scraped_content.is_some()
            {
                fat_article
            } else {
                res.news_flash
                    .scrap_content_article(&self.0, &res.client)
                    .await?
            },
        )
    }
}

pub struct ScrapeArticles(pub Vec<ArticleID>);

impl AsyncOperation for ScrapeArticles {
    type Value = Vec<ArticleID>;

    fn start_event(&self) -> Event {
        Event::AsyncScrapeArticles
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncScrapeArticlesFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        res.news_flash
            .scrap_content_articles(self.0.to_owned(), &res.client)
            .await?;
        Ok(self.0.clone())
    }
}

pub struct SetArticleStatus(pub Vec<ArticleID>, pub Read, pub bool);

impl AsyncOperation for SetArticleStatus {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncArticlesSetRead
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncArticlesSetReadFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;
        let Self(article_ids, read, undoable) = self;

        res.news_flash
            .set_article_read(article_ids, *read, &res.client)
            .await?;

        if *undoable {
            res.undo_stack
                .push(UndoOperation::ChangeRead(article_ids.clone(), *read));
        }

        Ok(())
    }
}

pub struct SetArticleMarked(pub Vec<ArticleID>, pub Marked, pub bool);

impl AsyncOperation for SetArticleMarked {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncArticlesSetRead
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncArticlesMarkFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;
        let Self(article_ids, marked, undoable) = self;

        res.news_flash
            .set_article_marked(article_ids, *marked, &res.client)
            .await?;

        if *undoable && !article_ids.is_empty() {
            res.undo_stack
                .push(UndoOperation::ChangeMarked(article_ids.clone(), *marked));
        }

        Ok(())
    }
}

pub struct TagArticles(pub Vec<ArticleID>, pub TagID, pub bool);

impl AsyncOperation for TagArticles {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncArticleTag
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncArticleTagFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;
        let Self(article_ids, tag_id, undoable) = self;

        let mut tagged_articles = Vec::new();
        for article_id in article_ids {
            res.news_flash
                .tag_article(article_id, tag_id, &res.client)
                .await?;
            tagged_articles.push(article_id.clone());
        }

        if *undoable && !tagged_articles.is_empty() {
            res.undo_stack
                .push(UndoOperation::AddTag(tagged_articles, tag_id.clone()));
        }

        Ok(())
    }
}

pub struct UntagArticles(pub Vec<ArticleID>, pub TagID, pub bool);

impl AsyncOperation for UntagArticles {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncArticleUntag
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncArticleUntagFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;
        let Self(article_ids, tag_id, undoable) = self;

        let mut untagged_articles: Vec<ArticleID> = Default::default();
        for article_id in article_ids {
            res.news_flash
                .untag_article(article_id, tag_id, &res.client)
                .await?;
            untagged_articles.push(article_id.clone());
        }

        if *undoable && !untagged_articles.is_empty() {
            res.undo_stack
                .push(UndoOperation::RemoveTag(untagged_articles, tag_id.clone()));
        }

        Ok(())
    }
}

pub struct AddTag(pub String, pub Option<Color>);

impl AsyncOperation for AddTag {
    type Value = Tag;

    fn start_event(&self) -> Event {
        Event::AsyncTagAdd
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncTagAddFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(tag_title, color) = self;
        let tag = res
            .news_flash
            .add_tag(
                tag_title.as_str(),
                color.as_ref().map(ToString::to_string),
                &res.client,
            )
            .await?;
        Ok(tag)
    }
}

pub struct RemoveTag(pub TagID);

impl AsyncOperation for RemoveTag {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncTagRemove
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncTagRemoveFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        Ok(res.news_flash.remove_tag(&self.0, &res.client).await?)
    }
}

pub struct EditTag(pub TagID, pub String, pub Option<Color>);

impl AsyncOperation for EditTag {
    type Value = Tag;

    fn start_event(&self) -> Event {
        Event::AsyncTagEdit
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncTagEditFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(tag_id, new_tag_title, color) = self;
        let tag = res
            .news_flash
            .edit_tag(
                tag_id,
                new_tag_title.as_str(),
                &color.as_ref().map(ToString::to_string),
                &res.client,
            )
            .await?;

        Ok(tag)
    }
}

pub struct SetAllRead;

impl AsyncOperation for SetAllRead {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncFeedSetRead
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncSetAllReadFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;

        let article_ids: Vec<ArticleID> = res
            .news_flash
            .get_articles(ArticleFilter::all_unread())
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        res.news_flash.set_all_read(&res.client).await?;
        if !article_ids.is_empty() {
            res.undo_stack
                .push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(())
    }
}

pub struct SetFeedRead(pub FeedID);

impl AsyncOperation for SetFeedRead {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncFeedSetRead
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncFeedSetReadFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;

        let feed_id = self.0.clone();
        let article_ids: Vec<ArticleID> = res
            .news_flash
            .get_articles(ArticleFilter::feed_unread(&feed_id))
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        res.news_flash
            .set_feed_read(&[feed_id], &res.client)
            .await?;
        if !article_ids.is_empty() {
            res.undo_stack
                .push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(())
    }
}

pub struct SetCategoryRead(pub CategoryID);

impl AsyncOperation for SetCategoryRead {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncCategorySetRead
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncCategorySetReadFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;
        let category_id = self.0.clone();

        let article_ids: Vec<ArticleID> = res
            .news_flash
            .get_articles(ArticleFilter::category_unread(&category_id))
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        res.news_flash
            .set_category_read(&[category_id], &res.client)
            .await?;
        if !article_ids.is_empty() {
            res.undo_stack
                .push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(())
    }
}

pub struct SetTagRead(pub TagID);

impl AsyncOperation for SetTagRead {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncTagSetRead
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncTagSetReadFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock().await;
        let tag_id = self.0.clone();

        let article_ids: Vec<ArticleID> = res
            .news_flash
            .get_articles(ArticleFilter::tag_unread(&tag_id))
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        res.news_flash.set_tag_read(&[tag_id], &res.client).await?;
        if !article_ids.is_empty() {
            res.undo_stack
                .push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(())
    }
}

pub struct AddFeed(pub Url, pub Option<String>, pub Option<CategoryID>);

impl AsyncOperation for AddFeed {
    type Value = Feed;

    fn start_event(&self) -> Event {
        Event::AsyncFeedAdd
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncFeedAddFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(url, title, category_id) = self;
        let (feed, ..) = res
            .news_flash
            .add_feed(url, title.clone(), category_id.clone(), &res.client)
            .await?;

        Ok(feed)
    }
}

pub struct DiscoverFeeds(pub Option<String>, pub Url);

impl AsyncOperation for DiscoverFeeds {
    type Value = DiscoverResult;

    fn start_event(&self) -> Event {
        Event::AsyncDiscoverFeeds
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncDiscoverFeedsFinished(self.0.clone(), value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let semaphore = res.news_flash.get_semaphore();
        Ok(news_flash::feed_parser::discover_and_parse_feed(
            &self.1,
            &FeedID::new(self.1.as_str()),
            None,
            semaphore,
            &res.client,
        )
        .await?)
    }
}

pub struct FetchFeed(pub FeedID);

impl AsyncOperation for FetchFeed {
    type Value = Vec<ArticleID>;

    fn start_event(&self) -> Event {
        Event::AsyncFeedFetch
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncFeedFetchFinished(self.0.clone(), value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let fetched = res
            .news_flash
            .fetch_feed(&self.0, &res.client, Default::default())
            .await?;
        Ok(fetched)
    }
}

pub struct AddCategory(pub String, pub Option<CategoryID>);

impl AsyncOperation for AddCategory {
    type Value = Category;

    fn start_event(&self) -> Event {
        Event::AsyncCategoryAdd
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncCategoryAddFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(title, parent) = self;
        let (category, ..) = res
            .news_flash
            .add_category(title, parent.as_ref(), &res.client)
            .await?;
        Ok(category)
    }
}

pub struct RenameFeed(pub FeedID, pub String);

impl AsyncOperation for RenameFeed {
    type Value = Feed;

    fn start_event(&self) -> Event {
        Event::AsyncFeedRename
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncRenameFeedFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(feed_id, title) = self;
        Ok(res
            .news_flash
            .rename_feed(feed_id, title.as_str(), &res.client)
            .await?)
    }
}

pub struct RenameCategory(pub CategoryID, pub String);

impl AsyncOperation for RenameCategory {
    type Value = Category;

    fn start_event(&self) -> Event {
        Event::AsyncCategoryRename
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncCategoryRenameFinished(value)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(category_id, title) = self;
        Ok(res
            .news_flash
            .rename_category(category_id, title.as_str(), &res.client)
            .await?)
    }
}

pub struct RemoveCategory(pub CategoryID, pub bool);

impl AsyncOperation for RemoveCategory {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncCategoryRemove
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncCategoryRemoveFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(category_id, remove_children) = self;
        Ok(res
            .news_flash
            .remove_category(category_id, *remove_children, &res.client)
            .await?)
    }
}

pub struct RemoveFeed(pub FeedID);

impl AsyncOperation for RemoveFeed {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncFeedRemove
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncFeedRemoveFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        Ok(res.news_flash.remove_feed(&self.0, &res.client).await?)
    }
}

pub struct EditFeedUrl(pub FeedID, pub String);

impl AsyncOperation for EditFeedUrl {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncFeedUrlChange
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncFeedUrlChangeFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(feed_id, new_url) = self;
        Ok(res
            .news_flash
            .edit_feed_url(feed_id, new_url, &res.client)
            .await?)
    }
}

pub struct MoveFeed(pub FeedMapping, pub FeedMapping);

impl AsyncOperation for MoveFeed {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncFeedMove
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncFeedMoveFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(from_feed_mapping, to_feed_mapping) = self;
        Ok(res
            .news_flash
            .move_feed(from_feed_mapping, to_feed_mapping, &res.client)
            .await?)
    }
}

pub struct MoveCategory(pub CategoryMapping);

impl AsyncOperation for MoveCategory {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncCategoryMove
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncCategoryMoveFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        Ok(res.news_flash.move_category(&self.0, &res.client).await?)
    }
}

pub struct ImportOpml(pub String, pub bool);

impl AsyncOperation for ImportOpml {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncImportOpml
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncImportOpmlFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self(opml, parse_all_feeds) = self;
        Ok(res
            .news_flash
            .import_opml(opml, *parse_all_feeds, &res.client)
            .await?)
    }
}

pub struct Logout;

impl AsyncOperation for Logout {
    type Value = ();

    fn start_event(&self) -> Event {
        Event::AsyncLogout
    }

    fn success_event(&self, _value: Self::Value) -> Event {
        Event::AsyncLogoutFinished
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let mut res = ctx.lock_mut().await;
        Ok(res.news_flash.logout(&res.client).await?)
    }
}

pub struct Pipe {
    pub article: Article,
    pub fat_article: Option<FatArticle>,
    pub in_target: PipeTarget,
    pub out_target: PipeTarget,
    pub command: String,
}

impl AsyncOperation for Pipe {
    type Value = (ArticleID, ExitStatus, Option<String>, Option<String>);

    fn start_event(&self) -> Event {
        Event::AsyncPipeArticle
    }

    fn success_event(&self, value: Self::Value) -> Event {
        let (article_id, status, markdown, error) = value;
        Event::AsyncPipeArticleFinished(article_id, status, markdown, error)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self {
            article,
            fat_article,
            in_target,
            out_target,
            command,
        } = self;

        let (command, args) = prepare_command(command)?;

        let input = match in_target {
            PipeTarget::Null => "".into(),
            target @ (PipeTarget::Html | PipeTarget::Markdown) => {
                let fat_article = match fat_article {
                    Some(fat_article) => fat_article,
                    None => {
                        let _stderr_redirect = crate::utils::prelude::StderrRedirect::new();
                        &res.news_flash
                            .scrap_content_article(&article.article_id, &res.client)
                            .await?
                    }
                };

                let html = fat_article
                    .scraped_content
                    .as_deref()
                    .unwrap_or("no scraped content available")
                    .to_string();

                if matches!(target, PipeTarget::Html) {
                    html
                } else {
                    html_to_markdown_rs::convert(
                        &html,
                        <html_to_markdown_rs::ConversionOptions as Default>::default(),
                    )
                    .map_err(|e| {
                        AsyncOperationError::Report(color_eyre::eyre::eyre!(
                            "Unable to convert HTML to Markdown: {e}"
                        ))
                    })?
                    .content
                    .ok_or(color_eyre::eyre::eyre!("unable to HTML to Markdown"))?
                }
            }
        };

        let mut child = tokio::process::Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                AsyncOperationError::Report(color_eyre::eyre::eyre!(
                    "Could not execute pipe command: {e}"
                ))
            })?;

        // Write input to stdin
        if let Some(mut stdin) = child.stdin.take() {
            use tokio::io::AsyncWriteExt;
            stdin.write_all(input.as_bytes()).await.map_err(|e| {
                AsyncOperationError::Report(color_eyre::eyre::eyre!(
                    "Failed to write to stdin: {e}"
                ))
            })?;
            // Drop stdin to signal EOF
            drop(stdin);
        }

        // Wait for the command to finish and capture output
        let result = child.wait_with_output().await.map_err(|e| {
            AsyncOperationError::Report(color_eyre::eyre::eyre!("Failed to wait for command: {e}"))
        })?;

        let output = String::from_utf8_lossy(&result.stdout).to_string();
        let error = String::from_utf8_lossy(&result.stderr).to_string();

        let error = if error.is_empty() { None } else { Some(error) };

        let markdown = match out_target {
            PipeTarget::Null => None,
            PipeTarget::Html => Some(
                html_to_markdown_rs::convert(
                    &output,
                    <html_to_markdown_rs::ConversionOptions as Default>::default(),
                )
                .map_err(|e| {
                    AsyncOperationError::Report(color_eyre::eyre::eyre!(
                        "Unable to convert HTML to Markdown: {e}"
                    ))
                })?
                .content
                .ok_or(color_eyre::eyre::eyre!("unable to HTML to Markdown"))?,
            ),
            PipeTarget::Markdown => Some(output),
        };

        Ok((article.article_id.clone(), result.status, markdown, error))
    }
}

pub struct FetchImageWithCache {
    pub url: String,
    pub max_width: u32,
    pub max_height: u32,
    pub border_radius: u32,
    pub shadow_color: Color,
    pub shadow_width: u32,
}

impl AsyncOperation for FetchImageWithCache {
    type Value = (String, DynamicImage);

    fn start_event(&self) -> Event {
        Event::AsyncImageFetch
    }

    fn success_event(&self, value: Self::Value) -> Event {
        Event::AsyncImageFetchFinished(value.0, value.1)
    }

    fn fail_event(&self, error: AsyncOperationError) -> Event {
        Event::AsyncImageFetchFailed(self.url.to_owned(), error)
    }

    async fn operation(&self, ctx: &OperationContext) -> Result<Self::Value> {
        let res = ctx.lock().await;
        let Self {
            ref url,
            max_width,
            max_height,
            border_radius,
            shadow_color,
            shadow_width,
        } = *self;

        let image: Arc<DynamicImage> = {
            if let Some(image) = ctx.get_cached_image(url).await {
                image
            } else {
                let _permit = ctx.acquire_client_permit().await?;
                let response = res.client.get(url).send().await?;

                if !response.status().is_success() {
                    Err(color_eyre::eyre::eyre!(response.status().to_string()))?
                }

                // now get the binary data
                let bytes = Cursor::new(response.bytes().await.map_err(|error| {
                    color_eyre::eyre::eyre!("couldn't read image data from response: {error}")
                })?);

                // try to read into a image
                let mut image = ImageReader::new(bytes)
                    .with_guessed_format()
                    .map_err(|error| {
                        color_eyre::eyre::eyre!("unable to guess image format: {error}")
                    })?
                    .decode()
                    .map_err(|error| color_eyre::eyre::eyre!("unable to decode image: {error}"))?;

                if image.width() + shadow_width > max_width
                    || image.height() + shadow_width > max_height
                {
                    image = spawn_blocking(move || {
                        image.resize(
                            max_width.saturating_sub(shadow_width),
                            max_height.saturating_sub(shadow_width),
                            imageops::FilterType::Nearest,
                        )
                    })
                    .await
                    .map_err(|error| color_eyre::eyre::eyre!("unable to resize image: {error}"))?;
                }

                let image_arc = Arc::new(image);
                ctx.set_cached_image(url, Arc::clone(&image_arc)).await;
                image_arc
            }
        };

        let image_with_dropshadow = spawn_blocking(move || {
            add_drop_shadow(&image, shadow_color, shadow_width, border_radius)
        })
        .await
        .map_err(|error| color_eyre::eyre::eyre!("unable to add border to image: {error}"))?;

        Ok((url.to_owned(), image_with_dropshadow))
    }
}
