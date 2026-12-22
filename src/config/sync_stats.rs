use std::collections::HashMap;

use crate::prelude::*;
use futures::future::try_join_all;
use itertools::Itertools;
use news_flash::{
    error::NewsFlashError,
    models::{Article, ArticleFilter, FeedID, Marked, Read},
};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default)]
pub struct SyncStatsOutputFormat {
    pub sync_output_format: String,
    pub all_label_format: String,
    pub feed_label_format: String,
}

impl Default for SyncStatsOutputFormat {
    fn default() -> Self {
        Self::cli_sync_default()
    }
}

impl SyncStatsOutputFormat {
    pub fn cli_sync_default() -> Self {
        Self {
            sync_output_format: "{label}:{new}".to_owned(),
            all_label_format: "all:All".to_owned(),
            feed_label_format: "feed:{category}/{label}".to_owned(),
        }
    }

    pub fn cli_stats_default() -> Self {
        Self {
            sync_output_format: "{label}:{count}:{unread}:{marked}".to_owned(),
            all_label_format: "all:All".to_owned(),
            feed_label_format: "feed:{category}/{label}".to_owned(),
        }
    }

    pub fn notify_default() -> Self {
        Self {
            sync_output_format: "{label}: {count}".to_owned(),
            all_label_format: "New Unread Items".to_owned(),
            feed_label_format: "{label}".to_owned(),
        }
    }

    pub async fn gen_output_for_new(
        &self,
        news_flash: &news_flash::NewsFlash,
        new_articles: &HashMap<&FeedID, usize>,
    ) -> color_eyre::Result<String> {
        self.gen_output(news_flash, new_articles, true).await
    }

    pub async fn gen_output_for_stats(
        &self,
        news_flash: &news_flash::NewsFlash,
    ) -> color_eyre::Result<String> {
        self.gen_output(news_flash, &Default::default(), false)
            .await
    }

    async fn gen_output(
        &self,
        news_flash: &news_flash::NewsFlash,
        new_articles: &HashMap<&FeedID, usize>,
        only_new: bool,
    ) -> color_eyre::Result<String> {
        let mut output = String::new();

        let all_new: usize = new_articles.values().sum();

        let (mut feeds, feed_for_feed_id, feed_mapping_for_feed_id) =
            NewsFlashUtils::get_feeds(news_flash).await?;

        let (mut categories, category_for_category_id, category_mapping_for_category_id) =
            NewsFlashUtils::get_categories(news_flash).await?;

        let articles_for_feed: HashMap<FeedID, Vec<Article>> =
            try_join_all(feeds.iter().map(|feed| async {
                let articles = news_flash
                    .get_articles(ArticleFilter {
                        feeds: Some(vec![feed.feed_id.clone()]),
                        ..Default::default()
                    })
                    .await?;
                Ok::<(FeedID, Vec<Article>), NewsFlashError>((feed.feed_id.to_owned(), articles))
            }))
            .await?
            .into_iter()
            .collect();

        let (all_articles_for_feed, all_articles) = Self::count(&articles_for_feed, |_| true);

        let (marked_articles_for_feed, all_marked) = Self::count(&articles_for_feed, |article| {
            matches!(article.marked, Marked::Marked)
        });

        let (unread_articles_for_feed, all_unread) = Self::count(&articles_for_feed, |article| {
            matches!(article.unread, Read::Unread)
        });

        NewsFlashUtils::sort_feeds_and_categories(
            &mut feeds,
            &mut categories,
            &feed_mapping_for_feed_id,
            &category_mapping_for_category_id,
        );

        if !only_new || all_new > 0 {
            output.push_str(
                &self
                    .sync_output_format
                    .replace("{label}", &self.all_label_format)
                    .replace("{count}", &all_articles.to_string())
                    .replace("{new}", &all_new.to_string())
                    .replace("{unread}", &all_unread.to_string())
                    .replace("{marked}", &all_marked.to_string()),
            );
            output.push('\n');
        }

        if !self.feed_label_format.is_empty() {
            output.push_str(
                &feeds
                    .iter()
                    .filter(|feed| {
                        !only_new
                            || new_articles.get(&feed.feed_id).copied().unwrap_or_default() > 0
                    })
                    .map(|feed| {
                        let mut output = self
                            .sync_output_format
                            .replace("{label}", &self.feed_label_format)
                            .replace(
                                "{category}",
                                feed_mapping_for_feed_id
                                    .get(&feed.feed_id)
                                    .and_then(|mapping| {
                                        category_for_category_id
                                            .get(&mapping.category_id)
                                            .map(|category| &*category.label)
                                    })
                                    .unwrap_or_default(),
                            )
                            .replace(
                                "{label}",
                                feed_for_feed_id
                                    .get(&feed.feed_id)
                                    .map(|feed| &feed.label)
                                    .unwrap_or(&"".to_owned()),
                            );

                        output =
                            Self::replace_with_count(output, "{new}", &feed.feed_id, new_articles);
                        output = Self::replace_with_count(
                            output,
                            "{unread}",
                            &feed.feed_id,
                            &unread_articles_for_feed,
                        );
                        output = Self::replace_with_count(
                            output,
                            "{count}",
                            &feed.feed_id,
                            &all_articles_for_feed,
                        );
                        output = Self::replace_with_count(
                            output,
                            "{marked}",
                            &feed.feed_id,
                            &marked_articles_for_feed,
                        );
                        output
                    })
                    .join("\n"),
            );
        }

        Ok(output)
    }

    fn replace_with_count(
        s: String,
        label: &'static str,
        feed_id: &FeedID,
        count: &HashMap<&FeedID, usize>,
    ) -> String {
        s.replace(
            label,
            &count.get(feed_id).copied().unwrap_or_default().to_string(),
        )
    }

    fn count(
        article_for_feed_id: &HashMap<FeedID, Vec<Article>>,
        predicate: impl Fn(&Article) -> bool,
    ) -> (HashMap<&FeedID, usize>, usize) {
        let count_map = article_for_feed_id
            .iter()
            .map(|(feed_id, articles)| {
                (
                    feed_id,
                    articles.iter().filter(|article| predicate(article)).count(),
                )
            })
            .collect::<HashMap<&FeedID, usize>>();

        let sum = count_map.values().sum();

        (count_map, sum)
    }
}
