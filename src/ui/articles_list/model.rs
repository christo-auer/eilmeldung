use crate::{prelude::*, ui::articles_list::view::FilterState};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use getset::{Getters, MutGetters};
use jiff::Timestamp;
use log::info;
use news_flash::models::{Article, ArticleID, Category, Feed, FeedID, Marked, Tag, TagID};

#[derive(Getters, MutGetters)]
#[getset(get = "pub(super)")]
pub struct ArticleListModelData {
    news_flash_utils: Arc<NewsFlashUtils>,
    articles: Vec<Article>,
    feed_for_feed_id: HashMap<FeedID, Feed>,
    parent_category_for_feed_id: HashMap<FeedID, Category>,
    tags_for_article_id: HashMap<ArticleID, Vec<TagID>>,
    tag_for_tag_id: HashMap<TagID, Tag>,
    last_sync: Timestamp,

    #[get_mut = "pub(super)"]
    flagged_articles: HashSet<ArticleID>,
}

impl ArticleListModelData {
    pub(super) fn new(news_flash_utils: Arc<NewsFlashUtils>) -> Self {
        Self {
            news_flash_utils: news_flash_utils.clone(),

            articles: Default::default(),
            feed_for_feed_id: Default::default(),
            parent_category_for_feed_id: Default::default(),
            tags_for_article_id: Default::default(),
            tag_for_tag_id: Default::default(),
            last_sync: Default::default(),
            flagged_articles: Default::default(),
        }
    }

    pub(super) async fn update(
        &mut self,
        config: &Config,
        filter_state: &FilterState,
    ) -> color_eyre::Result<()> {
        let news_flash = self.news_flash_utils.news_flash_lock.read().await;

        // last sync
        self.last_sync = news_flash.last_sync().await;

        // fill model data
        let (_feeds, feed_for_feed_id, feed_mapping_for_feed_id) =
            NewsFlashUtils::get_feeds(&news_flash).await?;

        self.feed_for_feed_id = feed_for_feed_id;

        let (_categories, category_for_category_id, _category_mapping_for_category_id) =
            NewsFlashUtils::get_categories(&news_flash).await?;

        self.parent_category_for_feed_id = NewsFlashUtils::get_parent_category_id_for_feed_id(
            &category_for_category_id,
            &feed_mapping_for_feed_id,
        );

        let (tags, tag_for_tag_id) = NewsFlashUtils::get_tags(&news_flash).await?;
        self.tag_for_tag_id = tag_for_tag_id;

        drop(news_flash);

        // apply the current filter
        self.filter_articles(config, filter_state).await?;

        self.sort_tags(&tags);

        Ok(())
    }

    fn sort_tags(&mut self, tags: &[Tag]) {
        let position_for_tag = tags
            .iter()
            .enumerate()
            .map(|(pos, tag)| (&tag.tag_id, pos))
            .collect::<HashMap<&TagID, usize>>();

        self.tags_for_article_id.values_mut().for_each(|tag_ids| {
            // a tag may have been added or removed in the meantime
            tag_ids.sort_by_key(|tag_id| position_for_tag.get(tag_id).copied());
        });
    }

    pub(super) fn effectively_flagged_articles(&self) -> Vec<ArticleID> {
        self.flagged_articles
            .intersection(&HashSet::from_iter(
                self.articles
                    .iter()
                    .map(|article| article.article_id.to_owned()),
            ))
            .cloned()
            .collect()
    }

    async fn filter_articles(
        &mut self,
        config: &Config,
        filter_state: &FilterState,
    ) -> color_eyre::Result<()> {
        let Some(augmented_article_filter) = filter_state.augmented_article_filter().as_ref()
        else {
            return Ok(());
        };

        let Some(mut article_filter) = filter_state.generate_effective_filter() else {
            return Ok(());
        };

        let news_flash = self.news_flash_utils.news_flash_lock.read().await;

        article_filter.order_by = news_flash::models::OrderBy::Published;
        article_filter.order = news_flash::models::ArticleOrder::NewestFirst;

        self.articles = news_flash.get_articles(article_filter.clone()).await?;

        // get tags for articles
        self.tags_for_article_id = NewsFlashUtils::get_tags_for_article(
            &*self.news_flash_utils.news_flash_lock.read().await,
            &self
                .articles
                .iter()
                .map(|article| article.article_id.to_owned())
                .collect::<Vec<ArticleID>>(),
        )
        .await?;

        if augmented_article_filter.is_augmented() {
            self.articles = self.get_queried_articles(&augmented_article_filter.article_query);
        }

        if let Some(article_adhoc_filter) = filter_state.article_adhoc_filter().as_ref()
            && *filter_state.apply_article_adhoc_filter()
        {
            self.articles = self.get_queried_articles(article_adhoc_filter);
        }

        filter_state
            .get_effective_sort_order(config)
            .sort(&mut self.articles, &self.feed_for_feed_id);

        Ok(())
    }

    pub(super) fn get_queried_articles(&self, query: &ArticleQuery) -> Vec<Article> {
        query.filter(
            &self.articles,
            &ArticleQueryContext {
                feed_for_feed_id: self.feed_for_feed_id(),
                parent_category_for_feed_id: self.parent_category_for_feed_id(),
                tags_for_article_id: self.tags_for_article_id(),
                tag_for_tag_id: self.tag_for_tag_id(),
                last_sync: self.last_sync(),
                flagged: &self.flagged_articles,
            },
        )
    }

    pub(super) fn set_read_status(
        &mut self,
        article_ids: Vec<ArticleID>,
        read: news_flash::models::Read,
    ) -> color_eyre::Result<usize> {
        // no articles -> no changes needed
        if article_ids.is_empty() {
            return Ok(0);
        }

        let article_ids_set: HashSet<ArticleID> = article_ids.iter().cloned().collect();

        self.news_flash_utils
            .set_article_status(article_ids.clone(), read, true); // undoable

        self.articles
            .iter_mut()
            .filter(|article| article_ids_set.contains(&article.article_id))
            .for_each(|article| article.unread = read);

        Ok(article_ids_set.len())
    }

    pub(super) fn set_marked_status(
        &mut self,
        article_ids: Vec<ArticleID>,
        marked: Marked,
    ) -> color_eyre::Result<usize> {
        if article_ids.is_empty() {
            return Ok(0);
        }

        let article_ids_set: HashSet<ArticleID> = article_ids.iter().cloned().collect();
        self.news_flash_utils
            .set_article_marked(article_ids, marked, true);

        self.articles
            .iter_mut()
            .filter(|article| article_ids_set.contains(&article.article_id))
            .for_each(|article| article.marked = marked);

        Ok(article_ids_set.len())
    }

    pub(super) fn tag_articles(
        &mut self,
        article_ids: Vec<ArticleID>,
        tag_id: TagID,
    ) -> color_eyre::Result<usize> {
        if article_ids.is_empty() {
            return Ok(0);
        }

        let article_ids = article_ids
            .into_iter()
            .filter(|article_id| {
                self.tags_for_article_id
                    .get(article_id)
                    .map(|tags| !tags.contains(&tag_id))
                    .unwrap_or(true)
            })
            .collect::<Vec<ArticleID>>();
        let count = article_ids.len();
        info!("tagging {} articles with {}", count, tag_id);
        self.news_flash_utils
            .tag_articles(article_ids, tag_id.clone(), true);

        Ok(count)
    }

    pub(super) fn untag_articles(
        &mut self,
        article_ids: Vec<ArticleID>,
        tag_id: TagID,
    ) -> color_eyre::Result<usize> {
        if article_ids.is_empty() {
            return Ok(0);
        }

        let article_ids = article_ids
            .into_iter()
            .filter(|article_id| {
                self.tags_for_article_id
                    .get(article_id)
                    .map(|tags| tags.contains(&tag_id))
                    .unwrap_or(false)
            })
            .collect::<Vec<ArticleID>>();
        let count = article_ids.len();
        info!("removing tag {} from {} articles", tag_id, count);

        self.news_flash_utils
            .untag_articles(article_ids, tag_id, true);

        Ok(count)
    }

    pub(crate) fn scrape_articles(&self, article_ids: Vec<ArticleID>) -> color_eyre::Result<()> {
        self.news_flash_utils.scrape_articles(article_ids);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use news_flash::{NewsFlash, models::PluginID};
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;

    #[tokio::test]
    async fn update_after_tag_was_removed() {
        let dir = std::env::temp_dir().join(format!("eilmeldung-tags-{}", std::process::id()));
        let client = build_client(Duration::from_secs(10)).unwrap();
        let news_flash = NewsFlash::builder()
            .plugin(PluginID::new("local_rss"))
            .data_dir(&dir)
            .config_dir(&dir)
            .create()
            .await
            .unwrap();
        let kept = news_flash.add_tag("kept", None, &client).await.unwrap();
        let removed = news_flash.add_tag("removed", None, &client).await.unwrap();

        let config = Config::default();
        let (sender, _receiver) = unbounded_channel();
        let utils = Arc::new(NewsFlashUtils::new(
            &config,
            news_flash,
            client.clone(),
            sender,
        ));

        // the article list still knows an article with both tags
        let article_id = ArticleID::new("article");
        let mut model_data = ArticleListModelData::new(Arc::clone(&utils));
        model_data.tags_for_article_id = HashMap::from([(
            article_id,
            vec![removed.tag_id.clone(), kept.tag_id.clone()],
        )]);

        utils
            .news_flash_lock
            .read()
            .await
            .remove_tag(&removed.tag_id, &client)
            .await
            .unwrap();

        let mut filter_state = FilterState::new(ArticleScope::All);
        filter_state.on_new_article_filter(AugmentedArticleFilter::default());
        let result = model_data.update(&config, &filter_state).await;
        let _ = std::fs::remove_dir_all(&dir);

        result.unwrap();
        assert!(model_data.tags_for_article_id.is_empty());
        assert_eq!(
            model_data.tag_for_tag_id.into_keys().collect::<Vec<_>>(),
            [kept.tag_id]
        );
    }
}
