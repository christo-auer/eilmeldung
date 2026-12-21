//! Card view of the article list: a grid of cards, each showing the article's thumbnail above
//! its title, feed and age. A card without a thumbnail shows the beginning of the summary instead.

use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
};

use image::{DynamicImage, ImageReader, imageops::FilterType};
use jiff::{Timestamp, tz::TimeZone};
use news_flash::models::{Article, ArticleID, Marked, Read, Thumbnail};
use ratatui::layout::Flex;
use ratatui_image::{
    FontSize, Image, Resize,
    picker::{Picker, ProtocolType},
    protocol::Protocol,
};

use crate::prelude::*;
use crate::ui::articles_list::{
    model::ArticleListModelData,
    view::{FilterState, article_style, format_timespan},
};

/// Rows and columns taken by the border of a card.
const BORDER: u16 = 2;
/// Rows for the title below the thumbnail.
const TITLE_ROWS: u16 = 2;
/// The last row of a card: feed, status icons and age.
const META_ROWS: u16 = 1;
/// A thumbnail with fewer rows than this is not worth showing.
const MIN_IMAGE_ROWS: u16 = 4;
/// Cards are never narrower than this, whatever `article_card_width` says.
const MIN_CARD_WIDTH: u16 = 16;
/// Thumbnails requested at the same time.
const MAX_FETCHING: usize = 16;
/// Thumbnails kept in memory before those of cards out of view are dropped.
const MAX_THUMBNAILS: usize = 256;
/// Bytes of the summary a card without thumbnail shows at most.
const MAX_SUMMARY_LEN: usize = 400;

/// Everything a card needs to know about the article list.
pub(super) struct CardContext<'a> {
    pub(super) config: &'a Config,
    pub(super) model_data: &'a ArticleListModelData,
    pub(super) filter_state: &'a FilterState,
    pub(super) selected: Option<usize>,
}

/// The cards which fit into the article list: `columns` x `rows` cards of the same size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CardGrid {
    area: Rect,
    card: Size,
    columns: usize,
    rows: usize,
}

impl CardGrid {
    pub(super) fn new(area: Rect, font_size: FontSize, card_width: u16) -> Option<Self> {
        if area.is_empty() {
            return None;
        }

        let columns = (area.width / card_width.max(MIN_CARD_WIDTH)).max(1);
        let width = area.width / columns;

        // the thumbnail is 16:9 (in pixels), as far as the height of the area allows
        let image_width = u32::from(width.saturating_sub(BORDER)) * u32::from(font_size.width);
        let image_height = image_width * 9 / 16;
        let image_rows = image_height.div_ceil(u32::from(font_size.height.max(1))) as u16;
        let ideal_height = image_rows + TITLE_ROWS + META_ROWS + BORDER;

        // as many rows as fit best: they share the height, so that thumbnails are a bit lower or
        // higher than 16:9, but a single row does not grow by more than a third
        let rows = ((2 * area.height + ideal_height) / (2 * ideal_height)).max(1);
        let height = (area.height / rows).min(ideal_height + ideal_height / 3);

        Some(Self {
            area,
            card: Size::new(width, height),
            columns: usize::from(columns),
            rows: usize::from(rows),
        })
    }

    /// Number of cards visible at once.
    fn page(&self) -> usize {
        self.columns * self.rows
    }

    /// Area of the n-th visible card.
    fn card_area(&self, slot: usize) -> Rect {
        let column = (slot % self.columns) as u16;
        let row = (slot / self.columns) as u16;
        Rect::new(
            self.area.x + column * self.card.width,
            self.area.y + row * self.card.height,
            self.card.width,
            self.card.height,
        )
    }

    /// The n-th visible card at the screen column and at the row relative to the top of the grid.
    fn slot_at(&self, column: u16, row_offset: u16) -> Option<usize> {
        let column = usize::from(column.checked_sub(self.area.x)? / self.card.width);
        let row = usize::from(row_offset / self.card.height);

        (column < self.columns && row < self.rows).then_some(row * self.columns + column)
    }

    /// First row of cards to show such that the selected card is visible, scrolling as little as
    /// possible away from the current `top_row`.
    fn top_row(&self, top_row: usize, selected: usize, len: usize) -> usize {
        let selected_row = selected / self.columns;
        let last_top_row = len.div_ceil(self.columns).saturating_sub(self.rows);

        let top_row = if selected_row < top_row {
            selected_row
        } else if selected_row >= top_row + self.rows {
            selected_row + 1 - self.rows
        } else {
            top_row
        };

        top_row.min(last_top_row)
    }

    /// Index of the article a move leads to: up and down change the row, left and right the
    /// article. `None` for moves which do not depend on the grid (first, last, next unread).
    pub(super) fn move_target(
        &self,
        move_arg: &MoveArg,
        selected: usize,
        len: usize,
    ) -> Option<usize> {
        let last = len.checked_sub(1)?;
        let selected = selected.min(last);

        let up = |rows: usize| selected - rows.min(selected / self.columns) * self.columns;
        let down = |rows: usize| {
            let target = selected + rows * self.columns;
            let last_row_start = last / self.columns * self.columns;

            if target <= last {
                target
            } else if selected < last_row_start {
                // the last row may have fewer cards than the others
                (last_row_start + selected % self.columns).min(last)
            } else {
                selected
            }
        };

        Some(match move_arg {
            MoveArg::Up(amount) => up(usize::from(amount.unwrap_or(1))),
            MoveArg::Down(amount) => down(usize::from(amount.unwrap_or(1))),
            MoveArg::Left => selected.saturating_sub(1),
            MoveArg::Right => (selected + 1).min(last),
            MoveArg::PageUp => up(self.rows),
            MoveArg::PageDown => down(self.rows),
            MoveArg::First | MoveArg::Last | MoveArg::NextUnread => return None,
        })
    }
}

#[allow(clippy::large_enum_variant)]
enum CardThumbnail {
    Fetching,
    /// there is none, or it could not be fetched or shown
    Missing,
    Loaded {
        image: DynamicImage,
        /// the image encoded for a thumbnail area of this size
        protocol: Option<(Size, Protocol)>,
    },
}

#[derive(Default)]
pub(super) struct CardsViewData {
    picker: Option<Picker>,
    thumbnails: HashMap<ArticleID, CardThumbnail>,
    top_row: usize,
    grid: Option<CardGrid>,
}

impl CardsViewData {
    /// The grid as it was rendered last.
    pub(super) fn grid(&self) -> Option<&CardGrid> {
        self.grid.as_ref()
    }

    /// Index of the article whose card is at the screen column and at the row relative to the
    /// top of the article list.
    pub(super) fn index_at(&self, column: u16, row_offset: u16) -> Option<usize> {
        let grid = self.grid?;
        let slot = grid.slot_at(column, row_offset)?;
        Some(self.top_row * grid.columns + slot)
    }

    pub(super) fn on_picker_updated(&mut self, picker: &Picker) {
        self.picker = Some(picker.to_owned());
        self.clear_encoded_thumbnails();
    }

    /// Forget how thumbnails were sent to the terminal (not the thumbnails themselves).
    pub(super) fn clear_encoded_thumbnails(&mut self) {
        for thumbnail in self.thumbnails.values_mut() {
            if let CardThumbnail::Loaded { protocol, .. } = thumbnail {
                *protocol = None;
            }
        }
    }

    /// Returns true if this was a thumbnail a card is waiting for.
    pub(super) fn on_thumbnail_fetch_finished(
        &mut self,
        article_id: &ArticleID,
        thumbnail: Option<&Thumbnail>,
    ) -> bool {
        let Some(card_thumbnail) = self.thumbnails.get_mut(article_id) else {
            return false;
        };

        if !matches!(card_thumbnail, CardThumbnail::Fetching) {
            return false;
        }

        *card_thumbnail = match thumbnail.and_then(decode_thumbnail) {
            Some(image) => CardThumbnail::Loaded {
                image,
                protocol: None,
            },
            None => CardThumbnail::Missing,
        };

        true
    }

    pub(super) fn render(&mut self, ctx: &CardContext, area: Rect, buf: &mut Buffer) {
        let picker = self.picker.clone().unwrap_or_else(Picker::halfblocks);

        self.grid = CardGrid::new(area, picker.font_size(), ctx.config.article_card_width);
        let Some(grid) = self.grid else {
            return;
        };

        let articles = ctx.model_data.articles();
        let selected = ctx.selected.unwrap_or(0);
        self.top_row = grid.top_row(self.top_row, selected, articles.len());

        let first = self.top_row * grid.columns;
        let visible = || articles.iter().skip(first).take(grid.page());

        for (slot, article) in visible().enumerate() {
            let is_selected = first + slot == selected;
            self.render_card(
                ctx,
                &picker,
                article,
                is_selected,
                grid.card_area(slot),
                buf,
            );
        }

        if self.thumbnails.len() > MAX_THUMBNAILS {
            let visible: HashSet<&ArticleID> =
                visible().map(|article| &article.article_id).collect();
            self.thumbnails.retain(|article_id, thumbnail| {
                visible.contains(article_id) || matches!(thumbnail, CardThumbnail::Fetching)
            });
        }
    }

    fn render_card(
        &mut self,
        ctx: &CardContext,
        picker: &Picker,
        article: &Article,
        is_selected: bool,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let config = ctx.config;

        let block = Block::bordered()
            .border_type(config.border_theme.eff_type(is_selected))
            .border_style(config.theme.eff_border(is_selected));
        let inner = block.inner(area);
        block.render(area, buf);

        let [body_area, meta_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(META_ROWS)]).areas(inner);

        let style = article_style(config, ctx.model_data, ctx.filter_state, article);
        let title = Line::styled(
            html_sanitize(
                article
                    .title
                    .as_deref()
                    .or(article.summary.as_deref())
                    .unwrap_or("no title and summary"),
            ),
            if is_selected {
                config.theme.selected(&style)
            } else {
                style
            },
        );

        let image_rows = body_area.height.saturating_sub(TITLE_ROWS);
        let fits_thumbnail = image_rows >= MIN_IMAGE_ROWS && body_area.width > 0;

        if fits_thumbnail && self.wants_thumbnail(ctx, article) {
            let [image_area, title_area] =
                Layout::vertical([Constraint::Length(image_rows), Constraint::Fill(1)])
                    .areas(body_area);

            self.render_thumbnail(config, picker, &article.article_id, image_area, buf);
            Paragraph::new(title)
                .wrap(Wrap { trim: true })
                .render(title_area, buf);
        } else {
            let mut lines = vec![title];
            if article.title.is_some() {
                lines.push(Line::styled(
                    summary_excerpt(article),
                    config.theme.read(&config.theme.article()),
                ));
            }
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .render(body_area, buf);
        }

        render_meta(ctx, article, meta_area, buf);
    }

    /// Whether the card shows a thumbnail (or its placeholder). Requests the thumbnail if this
    /// has not happened yet.
    fn wants_thumbnail(&mut self, ctx: &CardContext, article: &Article) -> bool {
        if !ctx.config.thumbnail_show || article.thumbnail_url.is_none() {
            return false;
        }

        match self.thumbnails.get(&article.article_id) {
            Some(CardThumbnail::Missing) => false,
            Some(_) => true,
            None => {
                let fetching = self
                    .thumbnails
                    .values()
                    .filter(|thumbnail| matches!(thumbnail, CardThumbnail::Fetching))
                    .count();

                // the remaining thumbnails are requested once these have arrived
                if fetching < MAX_FETCHING {
                    ctx.model_data
                        .news_flash_utils()
                        .fetch_thumbnail(article.article_id.to_owned());
                    self.thumbnails
                        .insert(article.article_id.to_owned(), CardThumbnail::Fetching);
                }

                true
            }
        }
    }

    fn render_thumbnail(
        &mut self,
        config: &Config,
        picker: &Picker,
        article_id: &ArticleID,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let size = area.as_size();

        if let Some(CardThumbnail::Loaded { image, protocol }) = self.thumbnails.get_mut(article_id)
        {
            if protocol
                .as_ref()
                .is_none_or(|(encoded_size, _)| *encoded_size != size)
            {
                *protocol =
                    encode_thumbnail(picker, image, size, config).map(|protocol| (size, protocol));
            }

            match protocol {
                Some((_, protocol)) => {
                    Image::new(protocol).render(area, buf);
                    return;
                }
                None => {
                    self.thumbnails
                        .insert(article_id.to_owned(), CardThumbnail::Missing);
                }
            }
        }

        // nothing to show (yet): mark the place of the thumbnail
        let [icon_area] = Layout::vertical([Constraint::Length(1)])
            .flex(Flex::Center)
            .areas(area);
        Line::styled(
            config.icon_set.enclosure_image_icon().to_string(),
            config.theme.inactive(),
        )
        .centered()
        .render(icon_area, buf);
    }
}

fn decode_thumbnail(thumbnail: &Thumbnail) -> Option<DynamicImage> {
    let data = thumbnail.data.as_ref().or(thumbnail.placeholder.as_ref())?;

    ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()
}

/// Encodes the image such that it covers a thumbnail area of the given size completely: what
/// does not fit is cropped.
fn encode_thumbnail(
    picker: &Picker,
    image: &DynamicImage,
    size: Size,
    config: &Config,
) -> Option<Protocol> {
    let font_size = picker.font_size();
    let mut cover = image.resize_to_fill(
        u32::from(size.width) * u32::from(font_size.width),
        u32::from(size.height) * u32::from(font_size.height),
        FilterType::Triangle,
    );

    let corner_radius = to_corner_radius(config, picker);
    if corner_radius > 0 && !matches!(picker.protocol_type(), ProtocolType::Halfblocks) {
        cover = add_drop_shadow(
            &cover,
            config.theme.color_palette().image_drop_shadow,
            0,
            corner_radius,
        );
    }

    picker
        .new_protocol(cover, size, Resize::Fit(None))
        .inspect_err(|error| log::debug!("unable to encode thumbnail: {error}"))
        .ok()
}

/// Beginning of the summary on a single line.
fn summary_excerpt(article: &Article) -> String {
    let summary = html_sanitize(article.summary.as_deref().unwrap_or_default());
    let mut excerpt = String::new();

    for word in summary.split_whitespace() {
        if excerpt.len() > MAX_SUMMARY_LEN {
            break;
        }
        if !excerpt.is_empty() {
            excerpt.push(' ');
        }
        excerpt.push_str(word);
    }

    excerpt
}

/// Last row of a card: read state and feed on the left; tags, flag, mark and age on the right.
fn render_meta(ctx: &CardContext, article: &Article, area: Rect, buf: &mut Buffer) {
    let (config, model_data) = (ctx.config, ctx.model_data);
    let is_read = article.unread == Read::Read;
    let read_aware = |style: Style| {
        if is_read {
            config.theme.read(&style)
        } else {
            style
        }
    };

    let mut status: Vec<Span> = model_data
        .tags_for_article_id()
        .get(&article.article_id)
        .into_iter()
        .flatten()
        .filter_map(|tag_id| model_data.tag_for_tag_id().get(tag_id))
        .map(|tag| {
            let style = match NewsFlashUtils::tag_color(tag) {
                Some(color) => config.theme.tag().fg(color),
                None => config.theme.tag(),
            };
            Span::styled(config.icon_set.tag_icon().to_string(), style)
        })
        .collect();

    if model_data.flagged_articles().contains(&article.article_id) {
        status.push(Span::styled(
            config.icon_set.flagged_icon().to_string(),
            config.theme.flagged(&config.theme.article()),
        ));
    }

    if article.marked == Marked::Marked {
        status.push(Span::styled(
            config.icon_set.marked_icon().to_string(),
            read_aware(config.theme.article()),
        ));
    }

    if !status.is_empty() {
        status.push(Span::raw(" "));
    }

    status.push(Span::styled(
        format_timespan(TimeZone::system(), article.date, Timestamp::now())
            .trim()
            .to_owned(),
        config.theme.inactive(),
    ));

    let status = Line::from(status);

    let feed = Line::from(vec![
        Span::styled(
            if is_read {
                config.icon_set.read_icon()
            } else {
                config.icon_set.unread_icon()
            }
            .to_string(),
            read_aware(config.theme.article()),
        ),
        Span::raw(" "),
        Span::styled(
            html_sanitize(
                model_data
                    .feed_for_feed_id()
                    .get(&article.feed_id)
                    .map(|feed| feed.label.as_str())
                    .unwrap_or("unknown feed"),
            ),
            read_aware(config.theme.feed()),
        ),
    ]);

    let [feed_area, status_area] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(status.width() as u16),
    ])
    .spacing(1)
    .areas(area);

    feed.render(feed_area, buf);
    status.render(status_area, buf);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const FONT_SIZE: FontSize = FontSize::new(10, 20);

    /// 3 columns and 2 rows of cards 30 wide and 13 high
    fn grid() -> CardGrid {
        CardGrid::new(Rect::new(10, 5, 90, 26), FONT_SIZE, 30).unwrap()
    }

    #[rstest]
    // as many columns as fit, sharing the width; rows share the height
    #[case(Rect::new(0, 0, 100, 40), 30, (3, 3), (33, 13))]
    #[case(Rect::new(0, 0, 60, 30), 30, (2, 2), (30, 15))]
    #[case(Rect::new(0, 0, 60, 23), 30, (2, 2), (30, 11))]
    // a 16:9 thumbnail of 28 columns needs 8 rows: this card would be 13 rows high
    #[case(Rect::new(0, 0, 30, 12), 30, (1, 1), (30, 12))]
    // a single row does not grow by more than a third
    #[case(Rect::new(0, 0, 60, 19), 30, (2, 1), (30, 17))]
    // a low area still shows one (low) row
    #[case(Rect::new(0, 0, 60, 8), 30, (2, 1), (30, 8))]
    // a narrow area still shows one column
    #[case(Rect::new(0, 0, 20, 40), 30, (1, 4), (20, 10))]
    // cards have a minimum width
    #[case(Rect::new(0, 0, 64, 20), 1, (4, 2), (16, 10))]
    fn grid_dimensions_test(
        #[case] area: Rect,
        #[case] card_width: u16,
        #[case] expected_columns_and_rows: (usize, usize),
        #[case] expected_card: (u16, u16),
    ) {
        let grid = CardGrid::new(area, FONT_SIZE, card_width).unwrap();

        assert_eq!((grid.columns, grid.rows), expected_columns_and_rows);
        assert_eq!((grid.card.width, grid.card.height), expected_card);
    }

    #[test]
    fn no_grid_without_area_test() {
        assert_eq!(CardGrid::new(Rect::new(0, 0, 0, 10), FONT_SIZE, 30), None);
        assert_eq!(CardGrid::new(Rect::new(0, 0, 10, 0), FONT_SIZE, 30), None);
    }

    #[test]
    fn card_areas_follow_reading_order_test() {
        let grid = grid();

        assert_eq!(grid.card_area(0), Rect::new(10, 5, 30, 13));
        assert_eq!(grid.card_area(2), Rect::new(70, 5, 30, 13));
        assert_eq!(grid.card_area(3), Rect::new(10, 18, 30, 13));
    }

    #[rstest]
    #[case(10, 0, Some(0))]
    #[case(39, 12, Some(0))]
    #[case(40, 12, Some(1))]
    #[case(99, 13, Some(5))]
    // left of, right of and below the grid
    #[case(9, 0, None)]
    #[case(100, 0, None)]
    #[case(10, 26, None)]
    fn slot_at_test(#[case] column: u16, #[case] row_offset: u16, #[case] expected: Option<usize>) {
        assert_eq!(grid().slot_at(column, row_offset), expected);
    }

    #[rstest]
    // the selected card is visible: stay
    #[case(0, 4, 20, 0)]
    #[case(2, 8, 20, 2)]
    // below the visible rows: scroll just far enough
    #[case(0, 6, 20, 1)]
    #[case(0, 19, 20, 5)]
    // above the visible rows
    #[case(4, 3, 20, 1)]
    // fewer articles than before: no empty rows at the end
    #[case(5, 0, 4, 0)]
    #[case(5, 6, 7, 1)]
    #[case(0, 0, 0, 0)]
    fn top_row_test(
        #[case] top_row: usize,
        #[case] selected: usize,
        #[case] len: usize,
        #[case] expected: usize,
    ) {
        assert_eq!(grid().top_row(top_row, selected, len), expected);
    }

    #[rstest]
    #[case(MoveArg::Right, 4, Some(5))]
    #[case(MoveArg::Right, 10, Some(10))]
    #[case(MoveArg::Left, 4, Some(3))]
    #[case(MoveArg::Left, 0, Some(0))]
    #[case(MoveArg::Down(None), 4, Some(7))]
    #[case(MoveArg::Down(Some(2)), 1, Some(7))]
    // the last row has only two cards (9 and 10)
    #[case(MoveArg::Down(None), 8, Some(10))]
    #[case(MoveArg::Down(Some(5)), 0, Some(9))]
    #[case(MoveArg::Down(None), 9, Some(9))]
    #[case(MoveArg::Up(None), 7, Some(4))]
    #[case(MoveArg::Up(None), 2, Some(2))]
    #[case(MoveArg::Up(Some(5)), 7, Some(1))]
    #[case(MoveArg::PageDown, 1, Some(7))]
    #[case(MoveArg::PageUp, 10, Some(4))]
    // a selection beyond the last article is treated as the last article
    #[case(MoveArg::Left, 99, Some(9))]
    #[case(MoveArg::First, 4, None)]
    #[case(MoveArg::Last, 4, None)]
    #[case(MoveArg::NextUnread, 4, None)]
    fn move_target_test(
        #[case] move_arg: MoveArg,
        #[case] selected: usize,
        #[case] expected: Option<usize>,
    ) {
        assert_eq!(grid().move_target(&move_arg, selected, 11), expected);
    }

    #[test]
    fn no_move_target_without_articles_test() {
        assert_eq!(grid().move_target(&MoveArg::Right, 0, 0), None);
    }
}
