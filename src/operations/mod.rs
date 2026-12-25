use std::{io::Cursor, process::Stdio, sync::Arc};

use image::{DynamicImage, GenericImageView, ImageReader, Pixel, imageops};
use log::error;
use news_flash::NewsFlash;
use news_flash::models::{
    Article, ArticleFilter, ArticleID, CategoryID, CategoryMapping, FatArticle, FeedID,
    FeedMapping, Marked, Read, TagID, Url,
};
use ratatui::style::Color;
use reqwest::Client;
use tokio::sync::{Mutex, OwnedSemaphorePermit, RwLock, Semaphore, mpsc::UnboundedSender};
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

mod res;

type Result<T> = std::result::Result<T, AsyncOperationError>;
pub type ImageCache = mini_moka::sync::Cache<String, Arc<image::DynamicImage>>;

pub trait AsyncOperation: Send + std::marker::Sync + 'static {
    fn start_event(&self) -> Event;

    fn fail_event(&self, error: AsyncOperationError) -> Event {
        Event::AsyncOperationFailed(error, Box::new(self.start_event()))
    }

    fn call(&self, ctx: &OperationContext) -> impl Future<Output = Result<Event>> + Send;
}

#[derive(Clone)]
pub struct OperationContext {
    message_sender: UnboundedSender<Message>,
    async_operation_mutex: Arc<Mutex<()>>,

    news_flash_lock: Arc<RwLock<NewsFlash>>,
    client_lock: Arc<RwLock<Client>>,
    client_get_request_semaphore: Arc<Semaphore>,
    undo_stack_lock: Arc<RwLock<Vec<UndoOperation>>>,
    image_cache: Arc<RwLock<ImageCache>>,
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

    pub fn exec<OP: AsyncOperation>(&self, op: OP) {
        let ctx = self.clone();
        tokio::spawn(async move {
            let _lock = ctx.async_operation_mutex.lock().await;

            if let Err(error) = async {
                ctx.emit_event(op.start_event())?;
                ctx.emit_event(op.call(&ctx).await?)?;
                Ok::<(), AsyncOperationError>(())
            }
            .await
            {
                error!(
                    "Async call {} failed: {}",
                    std::any::type_name::<OP>(),
                    error
                );
                let _ = ctx.emit_event(op.fail_event(error));
            }
        });
    }
}

pub struct SetOffline(pub bool);

impl AsyncOperation for SetOffline {
    fn start_event(&self) -> Event {
        Event::AsyncSetOffline
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        news_flash.set_offline(self.0, &client).await?;
        Ok(Event::AsyncSetOfflineFinished(self.0))
    }
}

pub struct Sync;

impl AsyncOperation for Sync {
    fn start_event(&self) -> Event {
        Event::AsyncSync
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let new_articles = news_flash.sync(&client, Default::default()).await?;
        Ok(Event::AsyncSyncFinished(new_articles))
    }
}

pub struct InitialSync;

impl AsyncOperation for InitialSync {
    fn start_event(&self) -> Event {
        Event::AsyncSyncUnread
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let new_articles = news_flash.initial_sync(&client, Default::default()).await?;
        Ok(Event::AsyncSyncUnreadFinished(new_articles))
    }
}

pub struct FetchThumbnail(pub ArticleID);

impl AsyncOperation for FetchThumbnail {
    fn start_event(&self) -> Event {
        Event::AsyncArticleThumbnailFetch(self.0.to_owned())
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let thumbnail = news_flash
            .get_article_thumbnail(&self.0, None, &client)
            .await?;
        Ok(Event::AsyncArticleThumbnailFetchFinished(
            self.0.to_owned(),
            thumbnail,
        ))
    }
}

pub struct FetchFatArticle(pub ArticleID);

impl AsyncOperation for FetchFatArticle {
    fn start_event(&self) -> Event {
        Event::AsyncArticleFatFetch
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        // Temporarily redirect stderr to suppress libxml xpath errors that would mess up the TUI
        let _stderr_redirect = crate::utils::prelude::StderrRedirect::new();

        let fat_article = if let Ok(fat_article) = news_flash.get_fat_article(&self.0).await
            && fat_article.scraped_content.is_some()
        {
            fat_article
        } else {
            news_flash.scrap_content_article(&self.0, &client).await?
        };
        Ok(Event::AsyncArticleFatFetchFinished(fat_article))
    }
}

pub struct ScrapeArticles(pub Vec<ArticleID>);

impl AsyncOperation for ScrapeArticles {
    fn start_event(&self) -> Event {
        Event::AsyncScrapeArticles
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        news_flash
            .scrap_content_articles(self.0.to_owned(), &client)
            .await?;
        Ok(Event::AsyncScrapeArticlesFinished(self.0.clone()))
    }
}

pub struct SetArticleStatus(pub Vec<ArticleID>, pub Read, pub bool);

impl AsyncOperation for SetArticleStatus {
    fn start_event(&self) -> Event {
        Event::AsyncArticlesSetRead
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;
        let Self(article_ids, read, undoable) = self;

        // undo must not touch articles which already have the new status
        let changed_article_ids = news_flash
            .get_article_ids(ArticleFilter::read_ids(article_ids.clone(), read.invert()))
            .await?;

        news_flash
            .set_article_read(article_ids, *read, &client)
            .await?;

        if *undoable && !changed_article_ids.is_empty() {
            undo_stack.push(UndoOperation::ChangeRead(changed_article_ids, *read));
        }

        Ok(Event::AsyncArticlesSetReadFinished)
    }
}

pub struct SetArticleMarked(pub Vec<ArticleID>, pub Marked, pub bool);

impl AsyncOperation for SetArticleMarked {
    fn start_event(&self) -> Event {
        Event::AsyncArticlesSetRead
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;
        let Self(article_ids, marked, undoable) = self;

        // undo must not touch articles which already have the new status
        let changed_article_ids = news_flash
            .get_article_ids(ArticleFilter::marked_ids(
                article_ids.clone(),
                marked.invert(),
            ))
            .await?;

        news_flash
            .set_article_marked(article_ids, *marked, &client)
            .await?;

        if *undoable && !changed_article_ids.is_empty() {
            undo_stack.push(UndoOperation::ChangeMarked(changed_article_ids, *marked));
        }

        Ok(Event::AsyncArticlesMarkFinished)
    }
}

pub struct TagArticles(pub Vec<ArticleID>, pub TagID, pub bool);

impl AsyncOperation for TagArticles {
    fn start_event(&self) -> Event {
        Event::AsyncArticleTag
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;
        let Self(article_ids, tag_id, undoable) = self;

        let mut tagged_articles = Vec::new();
        for article_id in article_ids {
            news_flash.tag_article(article_id, tag_id, &client).await?;
            tagged_articles.push(article_id.clone());
        }

        if *undoable && !tagged_articles.is_empty() {
            undo_stack.push(UndoOperation::AddTag(tagged_articles, tag_id.clone()));
        }

        Ok(Event::AsyncArticleTagFinished)
    }
}

pub struct UntagArticles(pub Vec<ArticleID>, pub TagID, pub bool);

impl AsyncOperation for UntagArticles {
    fn start_event(&self) -> Event {
        Event::AsyncArticleUntag
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;
        let Self(article_ids, tag_id, undoable) = self;

        let mut untagged_articles: Vec<ArticleID> = Default::default();
        for article_id in article_ids {
            news_flash
                .untag_article(article_id, tag_id, &client)
                .await?;
            untagged_articles.push(article_id.clone());
        }

        if *undoable && !untagged_articles.is_empty() {
            undo_stack.push(UndoOperation::RemoveTag(untagged_articles, tag_id.clone()));
        }

        Ok(Event::AsyncArticleUntagFinished)
    }
}

pub struct AddTag(pub String, pub Option<Color>);

impl AsyncOperation for AddTag {
    fn start_event(&self) -> Event {
        Event::AsyncTagAdd
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(tag_title, color) = self;
        let tag = news_flash
            .add_tag(
                tag_title.as_str(),
                color.as_ref().map(ToString::to_string),
                &client,
            )
            .await?;
        Ok(Event::AsyncTagAddFinished(tag))
    }
}

pub struct RemoveTag(pub TagID);

impl AsyncOperation for RemoveTag {
    fn start_event(&self) -> Event {
        Event::AsyncTagRemove
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        news_flash.remove_tag(&self.0, &client).await?;
        Ok(Event::AsyncTagRemoveFinished)
    }
}

pub struct EditTag(pub TagID, pub String, pub Option<Color>);

impl AsyncOperation for EditTag {
    fn start_event(&self) -> Event {
        Event::AsyncTagEdit
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(tag_id, new_tag_title, color) = self;
        let tag = news_flash
            .edit_tag(
                tag_id,
                new_tag_title.as_str(),
                &color.as_ref().map(ToString::to_string),
                &client,
            )
            .await?;

        Ok(Event::AsyncTagEditFinished(tag))
    }
}

pub struct SetAllRead;

impl AsyncOperation for SetAllRead {
    fn start_event(&self) -> Event {
        Event::AsyncFeedSetRead
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;

        let article_ids: Vec<ArticleID> = news_flash
            .get_articles(ArticleFilter::all_unread())
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        news_flash.set_all_read(&client).await?;
        if !article_ids.is_empty() {
            undo_stack.push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(Event::AsyncSetAllReadFinished)
    }
}

pub struct SetFeedRead(pub FeedID);

impl AsyncOperation for SetFeedRead {
    fn start_event(&self) -> Event {
        Event::AsyncFeedSetRead
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;

        let feed_id = self.0.clone();
        let article_ids: Vec<ArticleID> = news_flash
            .get_articles(ArticleFilter::feed_unread(&feed_id))
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        news_flash.set_feed_read(&[feed_id], &client).await?;
        if !article_ids.is_empty() {
            undo_stack.push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(Event::AsyncFeedSetReadFinished)
    }
}

pub struct SetCategoryRead(pub CategoryID);

impl AsyncOperation for SetCategoryRead {
    fn start_event(&self) -> Event {
        Event::AsyncCategorySetRead
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;
        let category_id = self.0.clone();

        let article_ids: Vec<ArticleID> = news_flash
            .get_articles(ArticleFilter::category_unread(&category_id))
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        news_flash
            .set_category_read(&[category_id], &client)
            .await?;
        if !article_ids.is_empty() {
            undo_stack.push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(Event::AsyncCategorySetReadFinished)
    }
}

pub struct SetTagRead(pub TagID);

impl AsyncOperation for SetTagRead {
    fn start_event(&self) -> Event {
        Event::AsyncTagSetRead
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client, mut undo_stack) = ctx
            .lock::<(&NewsFlash, &Client, &mut Vec<UndoOperation>)>()
            .await;
        let tag_id = self.0.clone();

        let article_ids: Vec<ArticleID> = news_flash
            .get_articles(ArticleFilter::tag_unread(&tag_id))
            .await?
            .into_iter()
            .map(|article| article.article_id)
            .collect();
        news_flash.set_tag_read(&[tag_id], &client).await?;
        if !article_ids.is_empty() {
            undo_stack.push(UndoOperation::ChangeRead(article_ids, Read::Read));
        }

        Ok(Event::AsyncTagSetReadFinished)
    }
}

pub struct AddFeed(pub Url, pub Option<String>, pub Option<CategoryID>);

impl AsyncOperation for AddFeed {
    fn start_event(&self) -> Event {
        Event::AsyncFeedAdd
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(url, title, category_id) = self;
        let (feed, ..) = news_flash
            .add_feed(url, title.clone(), category_id.clone(), &client)
            .await?;
        Ok(Event::AsyncFeedAddFinished(feed))
    }
}

pub struct DiscoverFeeds(pub Option<String>, pub Url);

impl AsyncOperation for DiscoverFeeds {
    fn start_event(&self) -> Event {
        Event::AsyncDiscoverFeeds
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let semaphore = news_flash.get_semaphore();
        let discover_result = news_flash::feed_parser::discover_and_parse_feed(
            &self.1,
            &FeedID::new(self.1.as_str()),
            None,
            semaphore,
            &client,
        )
        .await?;
        Ok(Event::AsyncDiscoverFeedsFinished(
            self.0.clone(),
            discover_result,
        ))
    }
}

pub struct FetchFeed(pub FeedID);

impl AsyncOperation for FetchFeed {
    fn start_event(&self) -> Event {
        Event::AsyncFeedFetch
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let fetched = news_flash
            .fetch_feed(&self.0, &client, Default::default())
            .await?;
        Ok(Event::AsyncFeedFetchFinished(self.0.clone(), fetched))
    }
}

pub struct AddCategory(pub String, pub Option<CategoryID>);

impl AsyncOperation for AddCategory {
    fn start_event(&self) -> Event {
        Event::AsyncCategoryAdd
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(title, parent) = self;
        let (category, ..) = news_flash
            .add_category(title, parent.as_ref(), &client)
            .await?;
        Ok(Event::AsyncCategoryAddFinished(category))
    }
}

pub struct RenameFeed(pub FeedID, pub String);

impl AsyncOperation for RenameFeed {
    fn start_event(&self) -> Event {
        Event::AsyncFeedRename
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(feed_id, title) = self;
        let feed = news_flash
            .rename_feed(feed_id, title.as_str(), &client)
            .await?;
        Ok(Event::AsyncRenameFeedFinished(feed))
    }
}

pub struct RenameCategory(pub CategoryID, pub String);

impl AsyncOperation for RenameCategory {
    fn start_event(&self) -> Event {
        Event::AsyncCategoryRename
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(category_id, title) = self;
        let category = news_flash
            .rename_category(category_id, title.as_str(), &client)
            .await?;
        Ok(Event::AsyncCategoryRenameFinished(category))
    }
}

pub struct RemoveCategory(pub CategoryID, pub bool);

impl AsyncOperation for RemoveCategory {
    fn start_event(&self) -> Event {
        Event::AsyncCategoryRemove
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(category_id, remove_children) = self;
        news_flash
            .remove_category(category_id, *remove_children, &client)
            .await?;
        Ok(Event::AsyncCategoryRemoveFinished)
    }
}

pub struct RemoveFeed(pub FeedID);

impl AsyncOperation for RemoveFeed {
    fn start_event(&self) -> Event {
        Event::AsyncFeedRemove
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        news_flash.remove_feed(&self.0, &client).await?;
        Ok(Event::AsyncFeedRemoveFinished)
    }
}

pub struct EditFeedUrl(pub FeedID, pub String);

impl AsyncOperation for EditFeedUrl {
    fn start_event(&self) -> Event {
        Event::AsyncFeedUrlChange
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(feed_id, new_url) = self;
        news_flash.edit_feed_url(feed_id, new_url, &client).await?;
        Ok(Event::AsyncFeedUrlChangeFinished)
    }
}

pub struct MoveFeed(pub FeedMapping, pub FeedMapping);

impl AsyncOperation for MoveFeed {
    fn start_event(&self) -> Event {
        Event::AsyncFeedMove
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(from_feed_mapping, to_feed_mapping) = self;
        news_flash
            .move_feed(from_feed_mapping, to_feed_mapping, &client)
            .await?;
        Ok(Event::AsyncFeedMoveFinished)
    }
}

pub struct MoveCategory(pub CategoryMapping);

impl AsyncOperation for MoveCategory {
    fn start_event(&self) -> Event {
        Event::AsyncCategoryMove
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        news_flash.move_category(&self.0, &client).await?;
        Ok(Event::AsyncCategoryMoveFinished)
    }
}

pub struct ImportOpml(pub String, pub bool);

impl AsyncOperation for ImportOpml {
    fn start_event(&self) -> Event {
        Event::AsyncImportOpml
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
        let Self(opml, parse_all_feeds) = self;
        news_flash
            .import_opml(opml, *parse_all_feeds, &client)
            .await?;
        Ok(Event::AsyncImportOpml)
    }
}

pub struct Logout;

impl AsyncOperation for Logout {
    fn start_event(&self) -> Event {
        Event::AsyncLogout
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (mut news_flash, client) = ctx.lock::<(&mut NewsFlash, &Client)>().await;
        news_flash.logout(&client).await?;
        Ok(Event::AsyncLogoutFinished)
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
    fn start_event(&self) -> Event {
        Event::AsyncPipeArticle
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (news_flash, client) = ctx.lock::<(&NewsFlash, &Client)>().await;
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
                        &news_flash
                            .scrap_content_article(&article.article_id, &client)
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

        Ok(Event::AsyncPipeArticleFinished(
            article.article_id.clone(),
            result.status,
            markdown,
            error,
        ))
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
    fn start_event(&self) -> Event {
        Event::AsyncImageFetch(self.url.to_owned())
    }

    async fn call(&self, ctx: &OperationContext) -> Result<Event> {
        let (client, image_cache) = ctx.lock::<(&Client, &ImageCache)>().await;
        let Self {
            ref url,
            max_width,
            max_height,
            border_radius,
            shadow_color,
            shadow_width,
        } = *self;

        let mut image: Arc<DynamicImage> = {
            if let Some(image) = image_cache.get(url) {
                image
            } else {
                drop(image_cache);
                let _permit = ctx.acquire_client_permit().await?;
                let response = client.get(url).send().await?;
                drop(client);

                if !response.status().is_success() {
                    return Err(AsyncOperationError::ImageFetchError(
                        response.status().to_string(),
                    ));
                }

                // now get the binary data
                let bytes = Cursor::new(
                    response
                        .bytes()
                        .await
                        .map_err(|error| {
                            color_eyre::eyre::eyre!(
                                "couldn't read image data from response: {error}"
                            )
                        })
                        .map_err(|error| AsyncOperationError::ImageFetchError(error.to_string()))?,
                );

                // try to read into a image
                let mut image = ImageReader::new(bytes)
                    .with_guessed_format()
                    .map_err(|error| {
                        color_eyre::eyre::eyre!("unable to guess image format: {error}")
                    })
                    .map_err(|error| AsyncOperationError::ImageFetchError(error.to_string()))?
                    .decode()
                    .map_err(|error| AsyncOperationError::ImageFetchError(error.to_string()))?;

                if image.width() + shadow_width > max_width
                    || image.height() + shadow_width > max_height
                {
                    image = spawn_blocking(move || {
                        image.resize(
                            max_width.saturating_sub(shadow_width),
                            max_height.saturating_sub(shadow_width),
                            imageops::FilterType::Lanczos3,
                        )
                    })
                    .await
                    .map_err(|error| {
                        AsyncOperationError::ImageFetchError(format!(
                            "unable to resize image: {error}"
                        ))
                    })?;
                }

                let image_arc = Arc::new(image);
                let image_cache = ctx.lock::<&ImageCache>().await;
                image_cache.insert(url.clone(), Arc::clone(&image_arc));
                image_arc
            }
        };

        // don't apply drop shadow if image contain an alpha channel or pixels with real
        // transparency
        image = if !image.has_alpha() && !image.pixels().any(|pixel| pixel.2.alpha() < u8::MAX) {
            spawn_blocking(move || {
                Arc::new(add_drop_shadow(
                    &image,
                    shadow_color,
                    shadow_width,
                    border_radius,
                ))
            })
            .await
            .map_err(|error| color_eyre::eyre::eyre!("unable to add border to image: {error}"))?
        } else {
            image
        };

        Ok(Event::AsyncImageFetchFinished(
            url.to_owned(),
            (*image).clone(), // make a clone
        ))
    }
}
