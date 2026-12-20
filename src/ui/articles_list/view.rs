use crate::prelude::*;
use crate::ui::articles_list::cards::{CardContext, CardsViewData};
use crate::ui::articles_list::model::ArticleListModelData;

use getset::{Getters, MutGetters};
use jiff::Timestamp;
use jiff::Unit;
use jiff::tz::TimeZone;
use news_flash::models::{Article, ArticleFilter, Marked, Read};
use ratatui::layout::Constraint;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Row, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget, Table,
    TableState, Widget,
};
use strum::IntoEnumIterator;

#[derive(Getters, MutGetters)]
#[getset(get = "pub(super)")]
pub struct FilterState {
    augmented_article_filter: Option<AugmentedArticleFilter>,

    #[get_mut = "pub(super)"]
    article_scope: ArticleScope,

    #[get_mut = "pub(super)"]
    article_search_query: Option<ArticleQuery>,

    #[get_mut = "pub(super)"]
    article_adhoc_filter: Option<ArticleQuery>,

    #[get_mut = "pub(super)"]
    adhoc_sort_order: Option<SortOrder>,

    #[get_mut = "pub(super)"]
    reverse_sort_order: bool,

    #[get_mut = "pub(super)"]
    apply_article_adhoc_filter: bool,

    #[get_mut = "pub(super)"]
    sticky_adhoc_filter: bool,
}

impl FilterState {
    pub fn new(article_scope: ArticleScope) -> Self {
        Self {
            article_scope,
            augmented_article_filter: None,
            article_search_query: None,
            article_adhoc_filter: None,
            adhoc_sort_order: None,
            apply_article_adhoc_filter: false,
            reverse_sort_order: false,
            sticky_adhoc_filter: false,
        }
    }

    pub(super) fn generate_effective_filter(&self) -> Option<ArticleFilter> {
        let augmented_article_filter = self.augmented_article_filter.as_ref()?;

        let mut article_filter = augmented_article_filter.article_filter.clone();

        // read/unread/marked etc comes from query
        if !augmented_article_filter.defines_scope() {
            match self.article_scope {
                ArticleScope::All => {}
                ArticleScope::Unread => {
                    article_filter.unread = Some(Read::Unread);
                    article_filter.marked = None;
                }
                ArticleScope::Marked => {
                    article_filter.marked = Some(Marked::Marked);
                    article_filter.unread = None;
                }
            }
        }
        Some(article_filter)
    }

    pub fn get_effective_scope(&self) -> Option<ArticleScope> {
        if let Some(augmented_article_filter) = self.augmented_article_filter.as_ref()
            && augmented_article_filter.defines_scope()
        {
            return None;
        }
        Some(self.article_scope)
    }

    pub fn uses_default_sort_order(&self) -> bool {
        self.adhoc_sort_order.is_none()
            && (self
                .augmented_article_filter
                .as_ref()
                .is_none_or(|filter| filter.article_query.sort_order().is_none()))
            && !*self.reverse_sort_order()
    }

    pub fn get_effective_sort_order(&self, config: &Config) -> SortOrder {
        self.adhoc_sort_order
            .as_ref()
            .or_else(|| {
                self.article_adhoc_filter
                    .as_ref()
                    .and_then(|filter| filter.sort_order().as_ref())
            })
            .or_else(|| {
                self.augmented_article_filter
                    .as_ref()
                    .and_then(|filter| filter.article_query.sort_order().as_ref())
            })
            .unwrap_or(&config.default_sort_order)
            .to_owned()
            .reverse(self.reverse_sort_order)
    }

    pub fn on_new_article_filter(&mut self, article_filter: AugmentedArticleFilter) {
        self.augmented_article_filter = Some(article_filter);
        self.apply_article_adhoc_filter = self.sticky_adhoc_filter;
    }

    pub fn on_new_article_adhoc_filter(
        &mut self,
        article_adhoc_filter: ArticleQuery,
        sticky: bool,
    ) {
        self.article_adhoc_filter = Some(article_adhoc_filter);
        self.apply_article_adhoc_filter = true;
        self.sticky_adhoc_filter = sticky;
    }

    pub fn clear_sort_order(&mut self) {
        self.adhoc_sort_order = None;
        self.reverse_sort_order = false;
    }
}

impl Widget for &mut ArticlesList {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let (block, area) =
            self.view_data
                .gen_block(&self.config, &self.filter_state, self.is_focused, area);
        let inner = block.inner(area);

        *self.view_data.article_lines_mut() = Some(area.height.saturating_sub(1));

        match self.view {
            ArticleListView::Table => StatefulWidget::render(
                &self.view_data.table,
                inner,
                buf,
                &mut self.view_data.table_state,
            ),
            ArticleListView::Cards => self.view_data.cards.render(
                &CardContext {
                    config: &self.config,
                    model_data: &self.model_data,
                    filter_state: &self.filter_state,
                    selected: self.view_data.table_state.selected(),
                },
                inner,
                buf,
            ),
        }

        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .symbols(self.config.border_theme.scrollbar_set(self.is_focused))
            .style(self.config.theme.eff_border(self.is_focused));

        let scrollbar_area = Rect {
            x: area.x,
            y: area.y + 1,
            width: area.width,
            height: block.inner(area).height,
        };

        block.render(area, buf);

        StatefulWidget::render(
            scrollbar,
            scrollbar_area,
            buf,
            &mut self.view_data.scrollbar_state,
        );
    }
}

#[derive(Default, Getters, MutGetters)]
#[getset(get = "pub(super)")]
pub struct ArticleListViewData<'a> {
    table: Table<'a>,
    #[getset(get_mut = "pub(super)")]
    table_state: TableState,

    #[getset(get_mut = "pub(super)")]
    scrollbar_state: ScrollbarState,

    #[getset(get_mut = "pub(super)", get = "pub(super)")]
    article_lines: Option<u16>,

    article_count: usize,

    #[getset(get_mut = "pub(super)")]
    cards: CardsViewData,
}

impl<'a> ArticleListViewData<'a> {
    fn build_title(&self, filter_state: &FilterState, config: &Config) -> Line<'static> {
        let mut title = Line::styled("", config.theme.header());
        let spans = &mut title.spans;

        if let Some(article_scope) = filter_state.get_effective_scope() {
            for scope in ArticleScope::iter() {
                let style = if scope == article_scope {
                    config.theme.header()
                } else {
                    config.theme.inactive()
                };
                spans.push(" ".into());
                spans.push(Span::styled(scope.to_icon(config).to_string(), style));
            }
            spans.push(" ".into());
        }

        let filter_info = match filter_state.article_adhoc_filter {
            Some(_) if filter_state.apply_article_adhoc_filter => "  ",
            Some(_) => "  ",
            _ => "",
        };

        spans.push(Span::styled(filter_info, config.theme.header()));

        if !config.hide_default_sort_order || !filter_state.uses_default_sort_order() {
            let filter_text = &format!(
                " {} {} ",
                if *filter_state.reverse_sort_order() {
                    config.icon_set.sort_reversed_icon()
                } else {
                    config.icon_set.sort_normal_icon()
                },
                filter_state
                    .get_effective_sort_order(config)
                    .as_string(config)
            );
            spans.push(Span::styled(filter_text.to_owned(), config.theme.header()));
        }

        title
    }

    fn build_position(&self, config: &Config) -> Line<'static> {
        if self.article_count > 0 && config.article_list_show_position {
            let selected = self.table_state.selected().unwrap_or(0).saturating_add(1);
            let all = self.article_count;
            Line::styled(format!(" {selected}/{all} ",), config.theme.header())
        } else {
            "".into()
        }
    }

    pub fn update(
        &mut self,
        config: &Config,
        model_data: &ArticleListModelData,
        filter_state: &FilterState,
        _is_focused: bool,
    ) {
        let selected_style = config.theme.selected(&Default::default());

        let read_icon = config.icon_set.read_icon().to_string();
        let unread_icon = config.icon_set.unread_icon().to_string();
        let marked_icon = config.icon_set.marked_icon().to_string();
        let unmarked_icon = config.icon_set.unmarked_icon().to_string();

        let placeholders: Vec<&str> = config
            .article_table
            .split(",")
            .map(|placeholder| placeholder.trim())
            .collect();

        let mut max_tags: u16 = 0;

        let entries: Vec<Row> = model_data
            .articles()
            .iter()
            .map(|article| {
                let row_vec: Vec<Line> = placeholders
                    .iter()
                    .map(|placeholder| match *placeholder {
                        "{title}" => html_sanitize(
                            article
                                .title
                                .as_deref()
                                .or(article.summary.as_deref())
                                .unwrap_or("no title and summary"),
                        )
                        .into(),
                        "{tag_icons}" => Line::from(
                            match model_data.tags_for_article_id().get(&article.article_id) {
                                Some(tag_ids) => {
                                    max_tags = u16::max(max_tags, tag_ids.len() as u16);

                                    tag_ids
                                        .iter()
                                        .map(|tag_id| {
                                            let Some(tag) = model_data.tag_for_tag_id().get(tag_id)
                                            else {
                                                return Span::from("");
                                            };

                                            let style = match NewsFlashUtils::tag_color(tag) {
                                                Some(color) => config.theme.tag().fg(color),
                                                None => config.theme.tag(),
                                            };
                                            Span::styled(
                                                config.icon_set.tag_icon().to_string(),
                                                style,
                                            )
                                        })
                                        .collect::<Vec<Span>>()
                                }
                                None => vec![Span::from("")],
                            },
                        ),
                        "{author}" => {
                            html_sanitize(article.author.as_deref().unwrap_or("no author")).into()
                        }
                        "{feed}" => html_sanitize(
                            model_data
                                .feed_for_feed_id()
                                .get(&article.feed_id)
                                .map(|feed| feed.label.as_str())
                                .unwrap_or("unknown feed"),
                        )
                        .into(),
                        "{date}" => article
                            .date
                            .to_zoned_datetime(TimeZone::system())
                            .strftime(&config.date_format)
                            .to_string()
                            .into(),
                        "{age}" => {
                            format_timespan(TimeZone::system(), article.date, Timestamp::now())
                                .into()
                        }
                        "{read}" => if article.unread == Read::Read {
                            read_icon.to_string()
                        } else {
                            unread_icon.to_string()
                        }
                        .into(),
                        "{marked}" => if article.marked == Marked::Marked {
                            marked_icon.to_string()
                        } else {
                            unmarked_icon.to_string()
                        }
                        .into(),
                        "{url}" => article
                            .url
                            .as_ref()
                            .map(|url| url.to_string())
                            .unwrap_or("?".into())
                            .into(),
                        "{flagged}" => if model_data.flagged_articles().is_empty() {
                            "".to_string()
                        } else if model_data.flagged_articles().contains(&article.article_id) {
                            config.icon_set.flagged_icon().to_string()
                        } else {
                            "  ".to_string()
                        }
                        .into(),
                        _ => format!("{placeholder}?").into(),
                    })
                    .collect();

                Row::new(row_vec).style(article_style(config, model_data, filter_state, article))
            })
            .collect();

        let constraint_for_placeholder = |placeholder: &str| {
            if placeholder == "{read}"
                || placeholder == "{marked}"
                || (placeholder == "{flagged}" && !model_data.flagged_articles().is_empty())
            {
                Constraint::Length(1)
            } else if placeholder == "{flagged}" {
                Constraint::Length(0)
            } else if placeholder == "{age}" {
                Constraint::Length(4)
            } else if placeholder == "{date}" {
                Constraint::Length(config.date_format.len() as u16)
            } else if placeholder == "{tag_icons}" {
                Constraint::Length(max_tags)
            } else {
                Constraint::Min(1)
            }
        };

        self.scrollbar_state = self
            .scrollbar_state
            .content_length(entries.len())
            .position(0);

        self.article_count = entries.len();

        self.table = Table::new(
            entries,
            placeholders
                .iter()
                .map(|placeholder| constraint_for_placeholder(placeholder))
                .collect::<Vec<Constraint>>(),
        )
        .row_highlight_style(selected_style);
    }

    pub(super) fn gen_block(
        &self,
        config: &Config,
        filter_state: &FilterState,
        is_focused: bool,
        area: Rect,
    ) -> (Block<'static>, Rect) {
        let borders = config
            .border_theme
            .framing
            .eff_borders_open(Borders::BOTTOM);

        let enlarged_area = config.border_theme.framing.eff_area(Borders::BOTTOM, area);

        (
            Block::default()
                .borders(borders)
                .title_top(
                    self.build_title(filter_state, config)
                        .alignment(HorizontalAlignment::Left),
                )
                .title_top(
                    self.build_position(config)
                        .alignment(HorizontalAlignment::Right),
                )
                .title_alignment(ratatui::layout::Alignment::Left)
                .border_type(config.border_theme.eff_type(is_focused))
                .merge_borders(config.border_theme.framing.eff_merge_strategy())
                .border_style(config.theme.eff_border(is_focused)),
            enlarged_area,
        )
    }

    pub(super) fn get_table_state_mut(&mut self) -> &mut TableState {
        &mut self.table_state
    }

    pub(super) fn get_table_state(&self) -> &TableState {
        &self.table_state
    }
}

/// Style of an article in the list: read state, flag and match of the current search.
pub(super) fn article_style(
    config: &Config,
    model_data: &ArticleListModelData,
    filter_state: &FilterState,
    article: &Article,
) -> Style {
    let mut style = match filter_state.article_search_query.as_ref() {
        Some(query)
            if query.test(
                article,
                &ArticleQueryContext {
                    feed_for_feed_id: model_data.feed_for_feed_id(),
                    parent_category_for_feed_id: model_data.parent_category_for_feed_id(),
                    tags_for_article_id: model_data.tags_for_article_id(),
                    tag_for_tag_id: model_data.tag_for_tag_id(),
                    last_sync: model_data.last_sync(),
                    flagged: model_data.flagged_articles(),
                },
            ) =>
        {
            config.theme.highlighted(&config.theme.article())
        }
        _ => config.theme.article(),
    };

    style = if article.unread == Read::Read {
        config.theme.read(&style)
    } else {
        config.theme.unread(&style)
    };

    if model_data.flagged_articles().contains(&article.article_id) {
        style = config.theme.flagged(&style);
    }

    style
}

pub(super) fn format_timespan(tz: TimeZone, from: Timestamp, to: Timestamp) -> String {
    let span = from.until(to).unwrap();
    let local = from.to_zoned_datetime(tz);
    let count_unit = |unit| span.total((unit, &local)).unwrap().floor() as i32;

    if let weeks = count_unit(Unit::Week)
        && weeks > 0
    {
        format!("{:>2}w", weeks)
    } else if let days = count_unit(Unit::Day)
        && days > 0
    {
        format!("{:>2}d", days)
    } else if let hours = count_unit(Unit::Hour)
        && hours > 0
    {
        format!("{:>2}h", hours)
    } else if let minutes = count_unit(Unit::Minute)
        && minutes > 0
    {
        format!("{:>2}m", minutes)
    } else {
        format!("{:>2}s", count_unit(Unit::Second))
    }
}

#[cfg(test)]
mod article_list_view_tests {
    use super::*;
    use jiff::civil::DateTime;
    use jiff::civil::datetime;
    use jiff::tz::TimeZone;
    use rstest::rstest;

    #[rstest]
    #[case(
        "Europe/Berlin",
        datetime(1963, 8, 26, 0, 0, 0, 0),
        datetime(2018, 5, 12, 0, 0, 0, 0),
        "2854w"
    )]
    #[case(
        "Australia/Adelaide",
        datetime(2012, 2, 28, 0, 0, 0, 0),
        datetime(2012, 3, 1, 0, 0, 0, 0),
        " 2d"
    )]
    #[case(
        "Europe/Berlin",
        datetime(2019, 3, 31, 2, 0, 0, 0),
        datetime(2019, 3, 31, 3, 0, 0, 0),
        " 0s"
    )]
    #[case(
        "America/Santiago",
        datetime(2019, 3, 31, 2, 0, 0, 0),
        datetime(2019, 3, 31, 3, 0, 0, 0),
        " 1h"
    )]
    #[case(
        "Indian/Antananarivo",
        datetime(2026, 11, 26, 2, 55, 0, 0),
        datetime(2026, 11, 26, 3, 54, 0, 0),
        "59m"
    )]
    #[case(
        "Asia/Bangkok",
        datetime(1967, 8, 9, 0, 0, 0, 0),
        datetime(1967, 8, 16, 0, 0, 0, 0),
        " 1w"
    )]
    fn format_timespan_test(
        #[case] tz: &str,
        #[case] from: DateTime,
        #[case] to: DateTime,
        #[case] expected: &str,
    ) {
        let tz = TimeZone::get(tz).unwrap();
        let from = from.to_zoned_datetime(tz.clone()).unwrap();
        let to = to.to_zoned_datetime(tz.clone()).unwrap();
        assert_eq!(
            format_timespan(tz, from.timestamp(), to.timestamp()),
            expected
        );
    }
}
