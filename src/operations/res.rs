use news_flash::NewsFlash;
use reqwest::Client;
use tokio::sync::{RwLockReadGuard, RwLockWriteGuard};

use crate::{
    operations::{ImageCache, OperationContext},
    undo::UndoOperation,
};

/// Any implementation of `Resources` must respect the lock order:
/// 1. news_flash_lock
/// 2. client_lock
/// 3. undo_stack_lock
/// 4. image_cache
pub trait Resources {
    type Guard<'ctx>;
    fn lock(ctx: &OperationContext) -> impl Future<Output = Self::Guard<'_>> + Send;
}

impl OperationContext {
    pub async fn lock<R: Resources>(&self) -> R::Guard<'_> {
        R::lock(self).await
    }
}

pub type NewsFlashReadGuard<'a> = RwLockReadGuard<'a, NewsFlash>;
pub type NewsFlashWriteGuard<'a> = RwLockWriteGuard<'a, NewsFlash>;
pub type ClientReadGuard<'a> = RwLockReadGuard<'a, Client>;
pub type UndoStackWriteGuard<'a> = RwLockWriteGuard<'a, Vec<UndoOperation>>;
pub type ImageCacheReadGuard<'a> = RwLockReadGuard<'a, ImageCache>;

impl Resources for (&NewsFlash, &Client) {
    type Guard<'ctx> = (NewsFlashReadGuard<'ctx>, ClientReadGuard<'ctx>);
    async fn lock(ctx: &OperationContext) -> Self::Guard<'_> {
        (
            ctx.news_flash_lock.read().await,
            ctx.client_lock.read().await,
        )
    }
}

impl Resources for (&mut NewsFlash, &Client) {
    type Guard<'ctx> = (NewsFlashWriteGuard<'ctx>, ClientReadGuard<'ctx>);
    async fn lock(ctx: &OperationContext) -> Self::Guard<'_> {
        (
            ctx.news_flash_lock.write().await,
            ctx.client_lock.read().await,
        )
    }
}

impl Resources for (&NewsFlash, &Client, &mut Vec<UndoOperation>) {
    type Guard<'ctx> = (
        NewsFlashReadGuard<'ctx>,
        ClientReadGuard<'ctx>,
        UndoStackWriteGuard<'ctx>,
    );
    async fn lock(ctx: &OperationContext) -> Self::Guard<'_> {
        (
            ctx.news_flash_lock.read().await,
            ctx.client_lock.read().await,
            ctx.undo_stack_lock.write().await,
        )
    }
}

impl Resources for (&Client, &ImageCache) {
    type Guard<'ctx> = (ClientReadGuard<'ctx>, ImageCacheReadGuard<'ctx>);

    async fn lock(ctx: &OperationContext) -> Self::Guard<'_> {
        (ctx.client_lock.read().await, ctx.image_cache.read().await)
    }
}

impl Resources for &ImageCache {
    type Guard<'ctx> = ImageCacheReadGuard<'ctx>;

    async fn lock(ctx: &OperationContext) -> Self::Guard<'_> {
        ctx.image_cache.read().await
    }
}
