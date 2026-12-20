mod cards;
mod model;
mod view;

pub mod prelude {
    pub use super::ArticlesList;
}

use crate::ui::articles_list::{model::ArticleListModelData, view::FilterState};
use log::trace;
use news_flash::models::{Article, ArticleID, Marked, Read, Tag};
use view::ArticleListViewData;

use crate::prelude::*;
use std::{collections::HashSet, mem::take, sync::Arc};

use tokio::sync::mpsc::UnboundedSender;

#[derive(getset::CopyGetters)]
pub struct ArticlesList {
    config: Arc<Config>,

    message_sender: UnboundedSender<Message>,

    view: ArticleListView,
    view_data: ArticleListViewData<'static>,
    filter_state: FilterState,
    model_data: ArticleListModelData,

    #[getset(get_copy = "pub")]
    is_focused: bool,
}

impl ArticlesList {
    pub fn new(
        config: Arc<Config>,
        news_flash_utils: Arc<NewsFlashUtils>,
        message_sender: UnboundedSender<Message>,
    ) -> Self {
        Self {
            config: config.clone(),
            message_sender,

            view: config.article_list_view,
            view_data: ArticleListViewData::default(),
            filter_state: FilterState::new(config.article_scope),

            model_data: ArticleListModelData::new(news_flash_utils.clone()),

            is_focused: false,
        }
    }

    pub(super) fn restore_sensible_selection(
        &mut self,
        article_id: Option<&ArticleID>,
    ) -> color_eyre::Result<()> {
        // get current selection index
        let current_index = self.view_data.get_table_state().selected().unwrap_or(0);

        // save offset distance
        let offset = *self.view_data.get_table_state_mut().offset_mut();
        let offset_distance = self
            .view_data
            .get_table_state_mut()
            .selected()
            .unwrap_or(0)
            .saturating_sub(offset);

        // first, we try to select the article with article_id
        if let Some(article_id) = article_id
            && let Some(index) = self
                .model_data
                .articles()
                .iter()
                .position(|article| article.article_id == *article_id)
        {
            *self.view_data.get_table_state_mut().offset_mut() =
                index.saturating_sub(offset_distance);
            return self.select_index_and_send_message(Some(index));
        }

        // the previous article is not there, next we select the first unread article
        // try to select previous index
        if current_index < self.model_data.articles().len() {
            return self.select_index_and_send_message(Some(current_index));
        } else {
            self.select_index_and_send_message(Some(0))?;
        }

        Ok(())
    }

    pub(super) fn select_index_and_send_message(
        &mut self,
        index: Option<usize>,
    ) -> color_eyre::Result<()> {
        let index = index
            .or(self.view_data.get_table_state().selected())
            .unwrap_or_default();

        match self.model_data.articles().get(index) {
            Some(article) => {
                self.view_data.table_state_mut().select(Some(index));
                self.message_sender
                    .send(Message::Event(Event::ArticleSelected(Some(
                        article.article_id.to_owned(),
                    ))))?;
            }
            None => {
                self.message_sender
                    .send(Message::Event(Event::ArticleSelected(None)))?;
            }
        }

        self.adjust_offset();
        Ok(())
    }

    pub(super) fn select_next_unread(&mut self, handle_here: bool) -> color_eyre::Result<()> {
        let select = self.first_unread();

        match select {
            Some(_) => self.select_index_and_send_message(select)?,
            None if !handle_here => {
                // ask feed list to select the next unread item
                trace!("no next unread item");
                self.message_sender.send(Message::Command(Command::In(
                    Panel::FeedList,
                    Box::new(Command::Move(MoveArg::NextUnread)),
                )))?;
            }
            _ => {}
        }

        Ok(())
    }

    fn first_unread(&self) -> Option<usize> {
        let current_index = self.view_data.table_state().selected().unwrap_or(0);

        self.model_data
            .articles()
            .iter()
            .enumerate()
            .find(|(index, article)| *index >= current_index && article.unread == Read::Unread)
            .map(|(index, _)| index)
    }

    fn open_or_share(
        &mut self,
        share_target: Option<String>,
        open_target: &OpenTarget,
    ) -> color_eyre::Result<()> {
        let verb = if share_target.is_some() {
            "share"
        } else {
            "open"
        };
        let article_urls = match open_target {
            OpenTarget::Article(action_scope) | OpenTarget::Comments(action_scope) => self
                .get_articles_by_action_scope(action_scope)?
                .into_iter()
                .filter_map(|article| {
                    if matches!(open_target, OpenTarget::Article(..)) {
                        article.url
                    } else {
                        article.comments_url
                    }
                    .map(|url| (article.title.unwrap_or(article.article_id.to_string()), url))
                })
                .collect::<Vec<(String, String)>>(),

            _ => {
                return Ok(());
            }
        };

        let article_count = article_urls.len();

        let share_target: Option<&ShareTarget> = match share_target {
            Some(share_target) => {
                if let Some(share_target) = self
                    .config
                    .share_targets
                    .iter()
                    .find(|target| target.as_ref() == share_target)
                {
                    Some(share_target)
                } else {
                    tooltip(
                        &self.message_sender,
                        "unable to find share target {share_target}",
                        TooltipFlavor::Error,
                    )?;
                    return Ok(());
                }
            }
            None => None,
        };

        if let Some(share_target) = share_target {
            if let Err(error) = share_target.share_many(article_urls.into_iter()) {
                tooltip(
                    &self.message_sender,
                    &*format!("unable to {} article: {error}", verb),
                    TooltipFlavor::Error,
                )?;
                return Ok(());
            }
        } else {
            for (_, url) in article_urls {
                if let Err(error) = webbrowser::open(&url) {
                    tooltip(
                        &self.message_sender,
                        &*format!("unable to open article in webbrowser: {}", error),
                        TooltipFlavor::Error,
                    )?;
                    break;
                }
            }
        }

        tooltip(
            &self.message_sender,
            &*format!(
                "{} {article_count} articles",
                if share_target.is_some() {
                    "shared"
                } else {
                    "openend"
                }
            ),
            TooltipFlavor::Info,
        )?;

        Ok(())
    }

    /// In card view: index of the article a move leads to, if the move depends on the grid.
    fn card_move_target(&self, move_arg: &MoveArg) -> Option<usize> {
        if self.view != ArticleListView::Cards {
            return None;
        }

        self.view_data.cards().grid()?.move_target(
            move_arg,
            self.view_data.get_table_state().selected().unwrap_or(0),
            self.model_data.articles().len(),
        )
    }

    /// Thumbnails for cards arrive (or fail) asynchronously. Returns true if a card changed.
    fn on_thumbnail_event(&mut self, event: &Event) -> bool {
        let cards = self.view_data.cards_mut();
        match event {
            Event::AsyncArticleThumbnailFetchFinished(article_id, thumbnail) => {
                cards.on_thumbnail_fetch_finished(article_id, thumbnail.as_ref())
            }
            Event::AsyncOperationFailed(_, reason) => match reason.as_ref() {
                Event::AsyncArticleThumbnailFetch(article_id) => {
                    cards.on_thumbnail_fetch_finished(article_id, None)
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub(super) fn get_current_article(&self) -> Option<Article> {
        if let Some(index) = self.view_data.get_table_state().selected() {
            return self.model_data.articles().get(index).cloned();
        }
        None
    }

    pub(super) fn search(
        &self,
        articles: &[Article],
        article_query: &ArticleQuery,
        reversed: bool,
    ) -> Option<usize> {
        let predicate = |article: &Article| {
            article_query.test(
                article,
                &ArticleQueryContext {
                    feed_for_feed_id: self.model_data.feed_for_feed_id(),
                    parent_category_for_feed_id: self.model_data.parent_category_for_feed_id(),
                    tags_for_article_id: self.model_data.tags_for_article_id(),
                    tag_for_tag_id: self.model_data.tag_for_tag_id(),
                    last_sync: self.model_data.last_sync(),
                    flagged: self.model_data.flagged_articles(),
                },
            )
        };

        if !reversed {
            articles.iter().position(predicate)
        } else {
            articles.iter().rposition(predicate)
        }
    }

    fn adjust_offset(&mut self) {
        let Some(index) = self.view_data.get_table_state_mut().selected() else {
            return;
        };

        let scrollbar_state = self.view_data.scrollbar_state_mut();
        *scrollbar_state = scrollbar_state.position(index);

        let Some(lines) = *self.view_data.article_lines() else {
            return;
        };
        let offset = self.view_data.get_table_state_mut().offset_mut();
        let max_lines_above =
            (lines as usize).saturating_sub(self.config.articles_after_selection + 1);

        if index.saturating_sub(*offset) > max_lines_above {
            *offset = index.saturating_sub(max_lines_above);
        }
    }

    pub(super) fn get_articles_by_action_scope(
        &mut self,
        action_scope: &ActionScope,
    ) -> color_eyre::Result<Vec<Article>> {
        use ActionScope as S;
        Ok(match action_scope {
            S::All => self.model_data.articles().clone(),
            S::Current => {
                if self.model_data.effectively_flagged_articles().is_empty() {
                    self.get_current_article().iter().cloned().collect()
                } else {
                    self.model_data
                        .articles()
                        .iter()
                        .filter(|article| {
                            self.model_data
                                .effectively_flagged_articles()
                                .contains(&article.article_id)
                        })
                        .cloned()
                        .collect()
                    // self.model_data.flagged_articles_mut().clear(); // don't so that other
                    // operations also can work on flagged articles --- user should clear flags
                    // manually
                }
            }
            direction @ (S::Above | S::Below) => {
                if let Some(index) = self.view_data.table_state().selected() {
                    let offset = if matches!(direction, S::Above) { 1 } else { 0 };
                    let (above, below) = self.model_data.articles().split_at(index + offset);
                    (if matches!(direction, S::Above) {
                        above
                    } else {
                        below
                    })
                    .to_vec()
                } else {
                    Default::default()
                }
            }
            S::Query(query) => self.model_data.get_queried_articles(query).to_vec(),
        })
    }

    pub(super) fn get_article_ids_by_action_scope(
        &mut self,
        action_scope: &ActionScope,
    ) -> color_eyre::Result<Vec<ArticleID>> {
        Ok(self
            .get_articles_by_action_scope(action_scope)?
            .into_iter()
            .map(|article| article.article_id)
            .collect())
    }

    pub(super) fn set_action_scope_read_status(
        &mut self,
        action_scope: &ActionScope,
        read: Read,
    ) -> color_eyre::Result<usize> {
        let articles = self.get_article_ids_by_action_scope(action_scope)?;
        let amount = self.model_data.set_read_status(articles, read)?;

        tooltip(
            &self.message_sender,
            format!(
                "set status of {} articles to {}",
                amount,
                match read {
                    Read::Read => "read",
                    Read::Unread => "unread",
                }
            )
            .as_str(),
            TooltipFlavor::Info,
        )?;

        Ok(amount)
    }

    pub(super) fn set_action_scope_marked_status(
        &mut self,
        action_scope: &ActionScope,
        marked: Marked,
    ) -> color_eyre::Result<usize> {
        let articles = self.get_article_ids_by_action_scope(action_scope)?;
        let amount = self.model_data.set_marked_status(articles, marked)?;

        tooltip(
            &self.message_sender,
            format!(
                "set status of {} articles to {}",
                amount,
                match marked {
                    Marked::Marked => "marked",
                    Marked::Unmarked => "unmarked",
                }
            )
            .as_str(),
            TooltipFlavor::Info,
        )?;

        Ok(amount)
    }

    pub(super) fn change_tag(
        &mut self,
        action_scope: &ActionScope,
        tag: Tag,
        add: bool,
    ) -> color_eyre::Result<()> {
        let article_ids = self.get_article_ids_by_action_scope(action_scope)?;
        if add {
            let amount = self
                .model_data
                .tag_articles(article_ids, tag.tag_id.clone())?;
            tooltip(
                &self.message_sender,
                format!("adding tag {} to {} articles", tag.label, amount).as_str(),
                TooltipFlavor::Info,
            )?;
            amount
        } else {
            let amount = self
                .model_data
                .untag_articles(article_ids, tag.tag_id.clone())?;
            tooltip(
                &self.message_sender,
                format!("removing tag {} from {} articles", tag.label, amount).as_str(),
                TooltipFlavor::Info,
            )?;
            amount
        };

        Ok(())
    }

    pub(super) fn search_next(
        &mut self,
        skip_current: bool,
        reversed: bool,
    ) -> color_eyre::Result<()> {
        let offset = if skip_current { 1 } else { 0 };
        let Some(article_query) = self.filter_state.article_search_query().as_ref() else {
            return tooltip(
                &self.message_sender,
                "no search query",
                TooltipFlavor::Warning,
            );
        };

        if let Some(selected) = self.view_data.get_table_state_mut().selected() {
            let split_index = if !reversed {
                selected + offset
            } else {
                selected.saturating_sub(offset)
            };

            let slices = self.model_data.articles().split_at(split_index);

            let (first_range, second_range) = if reversed {
                slices
            } else {
                (slices.1, slices.0)
            };

            let (first_offset, second_offset) = if !reversed {
                (split_index, 0)
            } else {
                (0, split_index)
            };

            match self.search(first_range, article_query, reversed) {
                Some(index) => {
                    return self.select_index_and_send_message(Some(index + first_offset));
                }
                None => match self.search(second_range, article_query, reversed) {
                    Some(index) => {
                        tooltip(
                            &self.message_sender,
                            if !reversed {
                                "end reached, starting from beginning"
                            } else {
                                "beginning reached, starting from end"
                            },
                            TooltipFlavor::Warning,
                        )?;
                        return self.select_index_and_send_message(Some(index + second_offset));
                    }
                    None => {
                        tooltip(
                            &self.message_sender,
                            "no match found",
                            TooltipFlavor::Warning,
                        )?;
                    }
                },
            }
        }
        {}

        Ok(())
    }

    fn on_tag_or_untag(
        &mut self,
        action_scope: ActionScope,
        tag_name: String,
        tag_articles: bool,
    ) -> Result<(), color_eyre::eyre::Error> {
        match self
            .model_data
            .tag_for_tag_id()
            .values()
            .find(|&tag| tag.label == tag_name)
        {
            Some(tag) => {
                self.change_tag(&action_scope, tag.clone(), tag_articles)?;
            }
            None => {
                log::warn!("could not find tag with name {}", tag_name);
                tooltip(
                    &self.message_sender,
                    format!("unknown tag: {}", tag_name).as_str(),
                    TooltipFlavor::Error,
                )?;
            }
        }
        Ok(())
    }

    fn set_action_scope_flagged(
        &mut self,
        action_scope: &ActionScope,
        flag: bool,
    ) -> color_eyre::Result<()> {
        let articles = match action_scope {
            ActionScope::Current => self
                .get_current_article()
                .map(|article| article.article_id)
                .iter()
                .cloned()
                .collect(),
            action_scope => self.get_article_ids_by_action_scope(action_scope)?,
        };

        let flagged_articles = self.model_data.flagged_articles_mut();

        if flag {
            flagged_articles.extend(articles);
        } else {
            articles.iter().for_each(|article_id| {
                flagged_articles.remove(article_id);
            });
        }

        Ok(())
    }

    fn invert_flagged(&mut self, action_scope: &ActionScope) -> color_eyre::Result<()> {
        let to_invert: HashSet<ArticleID> = HashSet::from_iter(match action_scope {
            ActionScope::Current => self
                .get_current_article()
                .map(|article| article.article_id)
                .iter()
                .cloned()
                .collect(),
            action_scope => self.get_article_ids_by_action_scope(action_scope)?,
        });

        let flagged: HashSet<ArticleID> = take(self.model_data.flagged_articles_mut());

        let to_flag: HashSet<&ArticleID> = to_invert.difference(&flagged).collect();
        let to_unflag: HashSet<&ArticleID> = to_invert.intersection(&flagged).collect();

        *self.model_data.flagged_articles_mut() = flagged
            .iter()
            .collect::<HashSet<&ArticleID>>()
            .difference(&to_unflag)
            .cloned()
            .collect::<HashSet<&ArticleID>>()
            .union(&to_flag)
            .cloned()
            .cloned()
            .collect::<HashSet<ArticleID>>();

        Ok(())
    }

    fn on_scrape_articles(&mut self, action_scope: &ActionScope) -> color_eyre::Result<()> {
        let article_ids = self.get_article_ids_by_action_scope(action_scope)?;
        tooltip(
            &self.message_sender,
            format!("scraping {} articles", article_ids.len()).as_str(),
            TooltipFlavor::Info,
        )?;

        self.model_data.scrape_articles(article_ids)
    }
}

impl crate::messages::MessageReceiver for ArticlesList {
    async fn process_message(&mut self, message: &Message) -> color_eyre::Result<()> {
        if matches!(message, Message::Event(Event::Tick)) {
            return Ok(());
        }

        if let Message::Event(event) = message
            && self.on_thumbnail_event(event)
        {
            self.message_sender
                .send(Message::Command(Command::Redraw))?;
        }

        let mut current_article = self.get_current_article().map(|article| article.article_id);
        let mut model_needs_update = false;
        let mut view_needs_update = false;
        let mut handle_here = false;

        if let Message::Command(command) = message {
            use Command as C;
            let mut handle_command = false;

            let Some(command) = (match command {
                C::In(Panel::ArticleList, command) => {
                    handle_command = true;
                    handle_here = true;
                    Some(*command.to_owned())
                }
                C::In(..) => None,
                command => {
                    handle_command = self.is_focused;
                    Some(command.to_owned())
                }
            }) else {
                return Ok(());
            };

            match command {
                // in card view moving is two-dimensional
                C::Move(ref move_arg)
                    if handle_command && self.card_move_target(move_arg).is_some() =>
                {
                    self.select_index_and_send_message(self.card_move_target(move_arg))?;
                }
                C::Move(MoveArg::Up(amount)) if handle_command => {
                    for _ in 0..amount.unwrap_or(1) {
                        self.view_data.get_table_state_mut().select_previous();
                    }
                    self.select_index_and_send_message(None)?;
                }
                C::Move(MoveArg::Down(amount)) if handle_command => {
                    for _ in 0..amount.unwrap_or(1) {
                        self.view_data.get_table_state_mut().select_next();
                    }
                    self.select_index_and_send_message(None)?;
                }
                C::Move(MoveArg::PageUp) if handle_command => {
                    let lines = *self.view_data.article_lines();
                    if let Some(lines) = lines {
                        self.view_data
                            .get_table_state_mut()
                            .scroll_up_by(lines.saturating_sub(1));
                        self.select_index_and_send_message(None)?;
                    };
                }
                C::Move(MoveArg::PageDown) if handle_command => {
                    let lines = *self.view_data.article_lines();
                    if let Some(lines) = lines {
                        self.view_data.get_table_state_mut().scroll_down_by(
                            lines.saturating_sub(self.config.articles_after_selection as u16),
                        );
                        self.select_index_and_send_message(None)?;
                    }
                }
                C::Move(MoveArg::First) if handle_command => {
                    self.view_data.get_table_state_mut().select_first();
                    self.select_index_and_send_message(None)?;
                }
                C::Move(MoveArg::Last) if handle_command => {
                    self.view_data.get_table_state_mut().select_last();
                    // manually "select" as select_last does not know the number of rows
                    self.select_index_and_send_message(Some(self.model_data.articles().len() - 1))?;
                }

                C::ArticleListToggleCards => {
                    self.view = self.view.toggled();
                    view_needs_update = true;
                }

                C::Clear => self.view_data.cards_mut().clear_encoded_thumbnails(),

                C::Show(scope) if handle_command => {
                    *self.filter_state.article_scope_mut() = scope;
                    model_needs_update = true;
                }

                // actions
                C::Open(open_target) => {
                    self.open_or_share(None, &open_target)?;
                }

                C::Share(share_target, open_target) => {
                    self.open_or_share(Some(share_target), &open_target)?;
                }

                C::ActionSetRead(action_scope) if handle_command => {
                    self.set_action_scope_read_status(&action_scope, Read::Read)?;
                    view_needs_update = true;
                }

                C::ActionSetUnread(action_scope) => {
                    self.set_action_scope_read_status(&action_scope, Read::Unread)?;
                    view_needs_update = true;
                }

                C::ActionSetMarked(action_scope) => {
                    self.set_action_scope_marked_status(&action_scope, Marked::Marked)?;
                    view_needs_update = true;
                }

                C::ActionSetFlagged(action_scope) => {
                    self.set_action_scope_flagged(&action_scope, true)?;
                    view_needs_update = true;
                }

                C::ActionSetUnflagged(action_scope) => {
                    self.set_action_scope_flagged(&action_scope, false)?;
                    view_needs_update = true;
                }

                C::ActionFlagInvert(action_scope) => {
                    self.invert_flagged(&action_scope)?;
                    view_needs_update = true;
                }

                C::ActionSetUnmarked(action_scope) => {
                    self.set_action_scope_marked_status(&action_scope, Marked::Unmarked)?;
                    view_needs_update = true;
                }

                C::ActionTagArticles(action_scope, tag_name) => {
                    self.on_tag_or_untag(action_scope, tag_name, true)?;
                    view_needs_update = true;
                }

                C::ActionUntagArticles(action_scope, tag_name) => {
                    self.on_tag_or_untag(action_scope, tag_name, false)?;
                    view_needs_update = true;
                }

                C::ActionScrape(action_scope) if handle_command => {
                    self.on_scrape_articles(&action_scope)?;
                    view_needs_update = true;
                }

                C::Search(SearchArg::Prompt) if handle_command => {
                    self.message_sender
                        .send(Message::Command(C::CommandLineOpen(Some(
                            "search articles".to_owned(),
                        ))))?;
                }

                C::Move(MoveArg::NextUnread) if handle_command => {
                    self.select_next_unread(handle_here)?;
                }

                C::Search(SearchArg::Articles(query)) => {
                    *self.filter_state.article_search_query_mut() = Some(query.clone());
                    self.view_data.update(
                        &self.config,
                        &self.model_data,
                        &self.filter_state,
                        handle_command,
                    ); // manual here for highlighting only
                    self.search_next(false, false)?;
                }

                C::Search(SearchArg::Next) if handle_command => {
                    self.search_next(true, false)?;
                }

                C::Search(SearchArg::Prev) if handle_command => {
                    self.search_next(true, true)?;
                }

                C::Filter(FilterArg::By(article_adhoc_filter)) => {
                    self.filter_state
                        .on_new_article_adhoc_filter(article_adhoc_filter.clone(), false);
                    model_needs_update = true;
                }

                C::Filter(FilterArg::Sticky(article_adhoc_filter)) => {
                    self.filter_state
                        .on_new_article_adhoc_filter(article_adhoc_filter.clone(), true);
                    model_needs_update = true;
                }

                C::Filter(FilterArg::Apply) => {
                    *self.filter_state.apply_article_adhoc_filter_mut() = true;
                    model_needs_update = true;
                }

                C::Filter(FilterArg::Clear) => {
                    *self.filter_state.apply_article_adhoc_filter_mut() = false;
                    *self.filter_state.sticky_adhoc_filter_mut() = false;
                    model_needs_update = true;
                }

                C::Sort(SortArg::By(sort_order)) => {
                    *self.filter_state.adhoc_sort_order_mut() = Some(sort_order.to_owned());
                    model_needs_update = true;
                }

                C::Sort(SortArg::Reverse) => {
                    *self.filter_state.reverse_sort_order_mut() =
                        !*self.filter_state.reverse_sort_order_mut();
                    model_needs_update = true;
                }

                C::Sort(SortArg::Clear) => {
                    self.filter_state.clear_sort_order();
                    model_needs_update = true;
                }

                C::ArticleListQuery(query) => {
                    self.filter_state.on_new_article_filter(query.into());
                    model_needs_update = true;
                }

                C::Refresh => {
                    model_needs_update = true;
                }

                _ => {}
            }
        }

        if let Message::Event(event) = message {
            use Event::*;
            match event {
                ArticlesSelected(augmented_article_filter) => {
                    self.filter_state
                        .on_new_article_filter(augmented_article_filter.clone());
                    current_article = None;
                    *self.view_data.table_state_mut().selected_mut() = Some(0);
                    model_needs_update = true;
                }

                ApplicationStateChanged(state) => {
                    self.is_focused = *state == AppState::ArticleSelection;
                    view_needs_update = true;
                }

                MouseArticleSelect(column, row_offset) => {
                    // Select the article at the clicked card or row offset
                    let target_index = match self.view {
                        ArticleListView::Cards => self
                            .view_data
                            .cards()
                            .index_at(*column, *row_offset)
                            .unwrap_or(usize::MAX),
                        ArticleListView::Table => {
                            self.view_data.get_table_state_mut().offset() + *row_offset as usize
                        }
                    };
                    if target_index < self.model_data.articles().len() {
                        self.view_data
                            .get_table_state_mut()
                            .select(Some(target_index));
                        self.select_index_and_send_message(None)?;
                    }
                }

                ConfigReloaded(config) => {
                    // a view chosen with the `cards` command stays unless the config changes it
                    if config.article_list_view != self.config.article_list_view {
                        self.view = config.article_list_view;
                    }
                    self.config = Arc::clone(config);
                    self.view_data.cards_mut().clear_encoded_thumbnails();
                    view_needs_update = true;
                }

                ImageProtocolPickerUpdated(picker) => {
                    self.view_data.cards_mut().on_picker_updated(picker);
                }

                AsyncScrapeArticlesFinished(article_list) => {
                    tooltip(
                        &self.message_sender,
                        format!("succesfully scraped {} articles", article_list.len()).as_str(),
                        TooltipFlavor::Info,
                    )?;

                    if article_list.iter().any(|article_id| {
                        self.get_current_article()
                            .map(|article| &article.article_id == article_id)
                            .unwrap_or(false)
                    }) {
                        // forward scrape to content panel which then fetches the cached scraped article
                        self.message_sender.send(Message::Command(Command::In(
                            Panel::ArticleContent,
                            Box::new(Command::ActionScrape(ActionScope::Current)),
                        )))?;
                    }
                }

                event if event.caused_model_update() => model_needs_update = true,

                _ => {}
            }
        }

        // update state where needed
        if model_needs_update {
            self.model_data
                .update(&self.config, &self.filter_state)
                .await?;
        }

        if model_needs_update || view_needs_update {
            self.view_data.update(
                &self.config,
                &self.model_data,
                &self.filter_state,
                self.is_focused,
            );
            self.restore_sensible_selection(current_article.as_ref())?;
            self.message_sender
                .send(Message::Command(Command::Redraw))?;
        }

        Ok(())
    }
}
