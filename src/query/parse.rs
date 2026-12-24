use std::str::FromStr;

use crate::{
    prelude::*,
    query::{QueryAtom, QueryClause},
};

use log::trace;
use logos::Logos;
use news_flash::models::{ArticleBound, ArticleFilter, Marked, Read};
use parse_datetime::parse_datetime_at_date;

impl FromStr for ArticleQuery {
    type Err = QueryParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_query(s, &mut None, &Default::default())
    }
}

impl AugmentedArticleFilter {
    fn from_str_opts(s: &str, options: &QueryParseOptions) -> Result<Self, QueryParseError> {
        let mut article_filter = ArticleFilter::default();
        let article_query = parse_query(s, &mut Some(&mut article_filter), options)?;
        Ok(AugmentedArticleFilter::new(article_filter, article_query))
    }
}

impl FromStr for AugmentedArticleFilter {
    type Err = QueryParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_opts(s, &Default::default())
    }
}

#[derive(Clone, Debug, Default)]
pub struct QueryParseOptions {
    clock: Clock,
}

impl QueryParseOptions {
    #[cfg(test)]
    pub fn new_with_fixed_clock(datetime: jiff::ZonedDateTime) -> Self {
        let clock = Clock::Fixed(datetime);
        Self { clock }
    }
}

#[derive(Clone, Debug, Default)]
pub enum Clock {
    #[cfg(test)]
    Fixed(jiff::ZonedDateTime),
    #[default]
    System,
}

impl Clock {
    pub fn now(&self) -> jiff::ZonedDateTime {
        match self {
            #[cfg(test)]
            Clock::Fixed(now) => now.clone(),
            Clock::System => jiff::ZonedDateTime::now(),
        }
    }
}

#[derive(Debug, thiserror::Error, Clone, PartialEq, Default)]
pub enum QueryParseError {
    #[default]
    #[error("unknown error")]
    UnknownError,

    #[error("invalid token: {1}")]
    LexerError(usize, String),

    #[error("expecting key (title:, newer:, ...) or word to search, got {1} instead")]
    KeyOrWordExpected(usize, String),

    #[error("expecting key after negation (~key:...), got {1} instead")]
    KeyAfterNegationExpected(usize, String),

    #[error("expecting search term (unquoted word, regex or quoted string), got {1} instead")]
    SearchTermExpected(usize, String),

    #[error("expecting tag list (#tag1,#tag2,#tag3,...), got {1} instead")]
    TagListExpected(usize, String),

    #[error("expecting sort order (e.g., \"date <feed\"), got {1} instead")]
    SortOrderExpected(usize, String),

    #[error("multiple sort orders found, only one sort order allowed, got {1} instead")]
    MultipleSortOrdersFound(usize, String),

    #[error("expecting time or relative time, got {1} instead")]
    TimeOrRelativeTimeExpected(usize, String),

    #[error("invalid regular expression: {0}")]
    InvalidRegularExpression(#[from] regex::Error),

    #[error("invalid sort order: {0}")]
    InvalidSortOrder(#[from] SortOrderParseError),
}

impl QueryParseError {
    fn from_lexer(lexer: &mut logos::Lexer<'_, QueryToken>) -> Self {
        QueryParseError::LexerError(lexer.span().start, lexer.slice().to_owned())
    }
}

#[derive(Logos, Debug, PartialEq, strum::EnumIter, strum::EnumMessage, strum::AsRefStr)]
#[logos(skip r"[ \t\n\f]+")]
#[logos(error(QueryParseError, QueryParseError::from_lexer))]
pub enum QueryToken {
    #[token("~", priority = 2)]
    #[strum(serialize = "~", message = "~", detailed_message = "negation ('not')")]
    Negate,

    #[token("*", priority = 2)]
    #[strum(serialize = "*", message = "*", detailed_message = "matches all")]
    KeyTrue,

    #[token("false", priority = 2)]
    #[strum(
        serialize = "false",
        message = "false",
        detailed_message = "matches none"
    )]
    KeyFalse,

    #[token("read", priority = 2)]
    #[strum(
        serialize = "read",
        message = "read",
        detailed_message = "read articles"
    )]
    KeyRead,

    #[token("unread", priority = 2)]
    #[strum(
        serialize = "unread",
        message = "unread",
        detailed_message = "unread articles"
    )]
    KeyUnread,

    #[token("marked", priority = 2)]
    #[strum(
        serialize = "marked",
        message = "marked",
        detailed_message = "marked articles"
    )]
    KeyMarked,

    #[token("unmarked", priority = 2)]
    #[strum(
        serialize = "unmarked",
        message = "unmarked",
        detailed_message = "unmarked articles"
    )]
    KeyUnmarked,

    #[token("tagged", priority = 2)]
    #[strum(
        serialize = "tagged",
        message = "tagged",
        detailed_message = "articles with a tag"
    )]
    KeyTagged,

    #[token("flagged", priority = 2)]
    #[strum(
        serialize = "flagged",
        message = "flagged",
        detailed_message = "flagged articles"
    )]
    KeyFlagged,

    #[token("newer:", priority = 2)]
    #[strum(
        serialize = "newer:",
        message = "newer:<time>",
        detailed_message = "articles newer than the defined time"
    )]
    KeyNewer,

    #[token("older:", priority = 2)]
    #[strum(
        serialize = "older:",
        message = "older:<time>",
        detailed_message = "articles older than the defined time"
    )]
    KeyOlder,

    #[token("today", priority = 2)]
    #[strum(
        serialize = "today",
        message = "today",
        detailed_message = "articles from today"
    )]
    KeyToday,

    #[token("lastsync", priority = 2)]
    #[strum(
        serialize = "lastsync",
        message = "lastsync",
        detailed_message = "articles retrieved in the last sync operation"
    )]
    KeyLastSync,

    #[token("syncedbefore:", priority = 2)]
    #[strum(
        serialize = "syncedbefore:",
        message = "syncedbefore:<time>",
        detailed_message = "articles synced before the defined time"
    )]
    KeySyncedBefore,

    #[token("syncedafter:", priority = 2)]
    #[strum(
        serialize = "syncedafter:",
        message = "syncedafter:<time>",
        detailed_message = "articles synced after the defined time"
    )]
    KeySyncedAfter,

    #[token("feed:", priority = 2)]
    #[strum(
        serialize = "feed:",
        message = "feed:<search term>",
        detailed_message = "articles with a feed matching the search term"
    )]
    KeyFeed,

    #[token("category:", priority = 2)]
    #[strum(
        serialize = "category:",
        message = "category:<search term>",
        detailed_message = "articles with in a category (direct parent) matching the search term"
    )]
    KeyCategory,

    #[token("title:", priority = 2)]
    #[strum(
        serialize = "title:",
        message = "title:<search term>",
        detailed_message = "articles with a title matching the search term"
    )]
    KeyTitle,

    #[token("summary:", priority = 2)]
    #[strum(
        serialize = "summary:",
        message = "summary:<search term>",
        detailed_message = "articles with a summary matching the search term"
    )]
    KeySummary,

    #[token("author:", priority = 2)]
    #[strum(
        serialize = "author:",
        message = "author:<search term>",
        detailed_message = "articles with an author matching the search term"
    )]
    KeyAuthor,

    #[token("all:", priority = 2)]
    #[strum(
        serialize = "all:",
        message = "all:<search term>",
        detailed_message = "articles with any field containing the search term"
    )]
    KeyAll,

    #[token("feedurl:", priority = 2)]
    #[strum(
        serialize = "feedurl:",
        message = "feedurl:<search term>",
        detailed_message = "articles with a feed URL containing the search term"
    )]
    KeyFeedUrl,

    #[token("feedweburl:", priority = 2)]
    #[strum(
        serialize = "feedweburl:",
        message = "feedweburl:<search term>",
        detailed_message = "articles with a feed web URL containing the search term"
    )]
    KeyFeedWebUrl,

    #[token("tag:", priority = 2)]
    #[strum(
        serialize = "tag:",
        message = "tag:<tag list>",
        detailed_message = "articles containing all listed tags"
    )]
    KeyTag,

    #[token("sort:", priority = 2)]
    #[strum(
        serialize = "sort:",
        message = "tag:\"<sort order>\"",
        detailed_message = "sorts the articles by the given sort order"
    )]
    Sort,

    #[regex(r#""[^"\n\r\\]*(?:\\.[^"\n\r\\]*)*""#)]
    QuotedString,

    #[regex(r#"[\w]+"#, priority = 1)]
    Word,

    #[regex(r"/[^/\\]*(?:\\.[^/\\]*)*/")]
    Regex,

    #[regex(r#"#[a-zA-Z][a-zA-Z0-9]*(?:,#[a-zA-Z][a-zA-Z0-9]*)*"#)]
    TagList,
}

impl QueryToken {
    pub(super) fn is_also_word(&self) -> bool {
        !matches!(
            self,
            Self::Negate
                | Self::KeyTrue
                | Self::TagList
                | Self::Regex
                | Self::QuotedString
                | Self::Word
        )
    }
}

fn parse_query(
    query: &str,
    article_filter: &mut Option<&mut ArticleFilter>,
    options: &QueryParseOptions,
) -> Result<ArticleQuery, QueryParseError> {
    use QueryParseError as E;
    use QueryToken as T;
    let mut article_query = ArticleQuery {
        query_string: query.to_string(),
        ..Default::default()
    };

    let mut query_lexer = QueryToken::lexer(query);
    let mut negate = false;

    while let Some(token_result) = query_lexer.next() {
        let token = token_result?;

        // check for negation
        if token == T::Negate {
            if negate {
                return Err(E::KeyAfterNegationExpected(
                    query_lexer.span().start,
                    query_lexer.slice().to_owned(),
                ));
            } else {
                negate = true;
                continue;
            }
        }

        if let Some(query_atom) = match token {
            T::KeyTrue => Some(QueryAtom::True),
            T::KeyFalse => Some(QueryAtom::False),

            key @ (T::KeyRead | T::KeyUnread) => {
                let predicate = match key {
                    T::KeyRead => Read::Read,
                    T::KeyUnread => Read::Unread,
                    _ => unreachable!(),
                };
                let predicate = if negate {
                    negate = false; // handled directly
                    predicate.invert()
                } else {
                    predicate
                };

                match article_filter.as_mut() {
                    Some(article_filter) => {
                        if article_filter.unread.is_some_and(|p| p != predicate) {
                            // always false
                            Some(QueryAtom::False)
                        } else {
                            article_filter.unread = Some(predicate);
                            None
                        }
                    }
                    None => Some(QueryAtom::Read(predicate)),
                }
            }
            key @ (T::KeyMarked | T::KeyUnmarked) => {
                let predicate = match key {
                    T::KeyMarked => Marked::Marked,
                    T::KeyUnmarked => Marked::Unmarked,
                    _ => unreachable!(),
                };
                let predicate = if negate {
                    negate = false; // handled directly
                    predicate.invert()
                } else {
                    predicate
                };

                match article_filter.as_mut() {
                    Some(article_filter) => {
                        if article_filter.marked.is_some_and(|p| p != predicate) {
                            Some(QueryAtom::False)
                        } else {
                            article_filter.marked = Some(predicate);
                            None
                        }
                    }

                    None => Some(QueryAtom::Marked(predicate)),
                }
            }
            T::KeyTagged => Some(QueryAtom::Tagged),
            T::KeyLastSync => Some(QueryAtom::LastSync),
            T::KeyFlagged => Some(QueryAtom::Flagged),

            key @ (T::KeyTitle
            | T::KeySummary
            | T::KeyAuthor
            | T::KeyFeed
            | T::KeyCategory
            | T::KeyFeedUrl
            | T::KeyFeedWebUrl
            | T::KeyAll) => match query_lexer.next() {
                Some(Ok(search_term)) => {
                    let search_term = to_search_term(search_term, &query_lexer)?;
                    Some(match key {
                        T::KeyTitle => QueryAtom::Title(search_term),
                        T::KeySummary => QueryAtom::Summary(search_term),
                        T::KeyAuthor => QueryAtom::Author(search_term),
                        T::KeyFeed => QueryAtom::Feed(search_term),
                        T::KeyCategory => QueryAtom::Category(search_term),
                        T::KeyFeedUrl => QueryAtom::FeedUrl(search_term),
                        T::KeyFeedWebUrl => QueryAtom::FeedWebUrl(search_term),
                        T::KeyAll => QueryAtom::All(search_term),
                        _ => unreachable!(),
                    })
                }
                _ => {
                    return Err(E::SearchTermExpected(
                        query_lexer.span().start,
                        query_lexer.slice().to_owned(),
                    ));
                }
            },

            tag @ (T::KeyTag | T::TagList) => {
                let tag_list_str = match tag {
                    T::KeyTag => match query_lexer.next() {
                        Some(Ok(T::TagList)) => query_lexer.slice(),

                        _ => {
                            return Err(E::TagListExpected(
                                query_lexer.span().start,
                                query_lexer.slice().to_owned(),
                            ));
                        }
                    },
                    T::TagList => query_lexer.slice(),

                    _ => unreachable!(),
                };
                let tag_list: Vec<String> = tag_list_str
                    .split(",")
                    .map(&str::to_string)
                    .map(|mut tag| {
                        tag.remove(0);
                        tag
                    })
                    .collect();

                Some(QueryAtom::Tag(tag_list))
            }

            mut time_key @ (T::KeyNewer
            | T::KeyOlder
            | T::KeyToday
            | T::KeySyncedBefore
            | T::KeySyncedAfter) => {
                let time = if matches!(time_key, T::KeyToday) {
                    time_key = T::KeyNewer;

                    let zoned = parse_datetime_at_date(options.clock.now(), "1 day ago").unwrap();
                    zoned.as_zoned().unwrap().timestamp()
                } else {
                    match query_lexer.next() {
                        Some(Ok(T::QuotedString)) => {
                            let mut time_string = query_lexer.slice().to_string();
                            strip_first_and_last(&mut time_string);
                            let zoned = parse_datetime_at_date(options.clock.now(), &time_string)
                                .map_err(|_| {
                                E::TimeOrRelativeTimeExpected(
                                    query_lexer.span().start,
                                    query_lexer.slice().to_owned(),
                                )
                            })?;
                            zoned.as_zoned().unwrap().timestamp()
                        }

                        _ => {
                            return Err(E::TimeOrRelativeTimeExpected(
                                query_lexer.span().start,
                                query_lexer.slice().to_owned(),
                            ));
                        }
                    }
                };

                if negate {
                    time_key = match time_key {
                        T::KeyNewer => T::KeyOlder,
                        T::KeyOlder => T::KeyNewer,
                        T::KeySyncedBefore => T::KeySyncedAfter,
                        T::KeySyncedAfter => T::KeySyncedBefore,
                        _ => unreachable!(),
                    };
                    negate = false; // handled directly
                }

                match time_key {
                    T::KeyNewer => match article_filter.as_mut() {
                        Some(article_filter) => {
                            article_filter.newer_than =
                                Some(match article_filter.newer_than.as_ref() {
                                    Some(other_time) => ArticleBound {
                                        date: other_time.date.max(time),
                                        article_id: None,
                                    },
                                    None => ArticleBound {
                                        date: time,
                                        article_id: None,
                                    },
                                });
                            None
                        }
                        None => Some(QueryAtom::Newer(time)),
                    },

                    T::KeyOlder => match article_filter.as_mut() {
                        Some(article_filter) => {
                            article_filter.older_than =
                                Some(match article_filter.older_than.as_ref() {
                                    Some(other_time) => ArticleBound {
                                        date: other_time.date.max(time),
                                        article_id: None,
                                    },
                                    None => ArticleBound {
                                        date: time,
                                        article_id: None,
                                    },
                                });
                            None
                        }
                        None => Some(QueryAtom::Older(time)),
                    },
                    T::KeySyncedBefore => match article_filter.as_mut() {
                        Some(article_filter) => {
                            article_filter.synced_before = match article_filter.synced_before {
                                Some(other_time) => Some(other_time.min(time)),
                                None => Some(time),
                            };
                            None
                        }
                        None => Some(QueryAtom::SyncedBefore(time)),
                    },

                    T::KeySyncedAfter => match article_filter.as_mut() {
                        Some(article_filter) => {
                            article_filter.synced_after = match article_filter.synced_after {
                                Some(other_time) => Some(other_time.max(time)),
                                None => Some(time),
                            };
                            None
                        }
                        None => Some(QueryAtom::SyncedAfter(time)),
                    },

                    _ => unreachable!(),
                }
            }

            QueryToken::Sort => match query_lexer.next() {
                Some(Ok(T::QuotedString)) => {
                    let mut sort_order = query_lexer.slice().to_owned();
                    strip_first_and_last(&mut sort_order);
                    if article_query.sort_order.is_none() {
                        article_query.sort_order = Some(SortOrder::from_str(&sort_order)?);
                    } else {
                        return Err(QueryParseError::MultipleSortOrdersFound(
                            query_lexer.span().start,
                            query_lexer.slice().to_owned(),
                        ));
                    }
                    None
                }

                _ => {
                    return Err(QueryParseError::SortOrderExpected(
                        query_lexer.span().start,
                        query_lexer.slice().to_owned(),
                    ));
                }
            },

            QueryToken::Word => Some(QueryAtom::All(SearchTerm::Word(
                query_lexer.slice().to_string(),
            ))),

            _ => {
                return Err(E::KeyOrWordExpected(
                    query_lexer.span().start,
                    query_lexer.slice().to_owned(),
                ));
            }
        } {
            article_query.query.push(if negate {
                QueryClause::Not(query_atom)
            } else {
                QueryClause::Id(query_atom)
            });
        }

        // reset negate flag
        negate = false;
    }

    trace!("query parsed: {:?}", article_query);

    Ok(article_query)
}

pub fn strip_first_and_last(s: &mut String) {
    s.remove(0);
    s.remove(s.len() - 1);
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use jiff::{
        Timestamp, ZonedDateTime,
        tz::{Offset, TimeZone},
    };

    use claims::assert_matches;
    use news_flash::models::{Marked, Read};

    use crate::query::{
        ArticleQuery, AugmentedArticleFilter, QueryAtom, QueryClause,
        parse::{QueryParseError, QueryParseOptions},
    };

    #[derive(Debug)]
    #[allow(dead_code)]
    struct ParseResult<'a> {
        input: &'a str,
        result: Result<AugmentedArticleFilter, QueryParseError>,
    }

    #[test]
    fn test_query_parse() {
        let test_input = [
            "*",
            "~*",
            "~~*",
            "false",
            "~false",
            "read",
            "unread",
            "~read",
            "~unread",
            "marked",
            "unmarked",
            "~marked",
            "~unmarked",
            "flagged",
            "~flagged",
            "tagged",
            "~tagged",
            "newer:\"2026-12-20\"",
            "~newer:\"2026-12-20\"",
            "older:\"2026-12-20\"",
            "~older:\"2026-12-20\"",
            "newer:\"2026-12-20\" older:\"2026-12-20\"",
            "lastsync",
            "syncedbefore:\"2026-12-20\"",
            "~syncedbefore:\"2026-12-20\"",
            "syncedafter:\"2026-12-20\"",
            "~syncedafter:\"2026-12-20\"",
            "syncedbefore:\"2026-12-20\" syncedafter:\"2026-12-20\"",
            "feed:example",
            "feed:\"Example\"",
            "feed:/.*example.*/",
            "category:example",
            "category:\"Example 123\"",
            "category:/.*example.*/",
            "title:example",
            "title:\"Example 123\"",
            "title:/.*example.*/",
            "author:example",
            "author:\"Example 123\"",
            "author:/.*example.*/",
            "all:example",
            "all:\"Example 123\"",
            "all:/.*example.*/",
            "feedurl:example",
            "feedurl:\"https://example.org\"",
            "feedurl:/.*example.*/",
            "feedweburl:example",
            "feedweburl:\"https://example.org\"",
            "feedweburl:/.*example.*/",
            "tag:#abc",
            "tag:abc",
            "#abc",
            "~tag:abc",
            "~#abc",
            "tag:#abc,#xyz,#uvw",
            "#abc #uvw #xyz",
            "tag:#abc,#xyz #uvw #stu",
            "example",
            "\"example\"",
            "/example/",
            "title:/",
            "title:\"",
            "title:abc xyz",
            "marked flagged unread",
            "~marked flagged ~unread",
            "~marked flagged ~unread",
            "read ~read",        // eff. false
            "marked unmarked",   // eff. false
            "unmarked unmarked", // idempotent
            "read read",         // idempotent
            "read ~unread",      // eff. idempotent
            "read unread read",  // eff. false
            "title:example read marked newer:\"2026-12-20\"",
            "newer:\"2026-12-20\" newer:\"2026-12-21\"", // newer wins
            "older:\"2026-12-20\" older:\"2026-12-21\"", // older wins
            "unread sort:\"<date\"",
            "unread sort:\"<date >feed\"",
            "unread sort:\"date feed\"",
            "sort:\"<date >feed <author\"",
            "title:unread",       // key as search term (allowed)
            "title:*",            // true as search term (not allowed)
            "title:#xyz",         // tag as search term (not allowed)
            "title:\"unread\"",   // key as search term (allowed)
            "title:/(?i)unread/", // regex
            "newer:unread",
        ];

        let fixed_clock = ZonedDateTime::new(
            Timestamp::from_str("2026-12-20T00:00:00Z").unwrap(),
            TimeZone::fixed(Offset::constant(0)),
        );
        let options = QueryParseOptions::new_with_fixed_clock(fixed_clock);
        let parse_results = Vec::from_iter(test_input.iter().map(|s| ParseResult {
            input: s,
            result: AugmentedArticleFilter::from_str_opts(s, &options),
        }));

        insta::assert_debug_snapshot!(parse_results);
    }

    // commands (`filter by`, `read`, `mark`, ...) parse queries without an article filter
    #[test]
    fn test_query_parse_negation_without_article_filter() {
        let parse = |s| ArticleQuery::from_str(s).unwrap().query;

        assert_matches!(
            parse("~read").as_slice(),
            [QueryClause::Id(QueryAtom::Read(Read::Unread))]
        );
        assert_matches!(
            parse("~unread").as_slice(),
            [QueryClause::Id(QueryAtom::Read(Read::Read))]
        );
        assert_matches!(
            parse("~marked").as_slice(),
            [QueryClause::Id(QueryAtom::Marked(Marked::Unmarked))]
        );
        assert_matches!(
            parse("~unmarked").as_slice(),
            [QueryClause::Id(QueryAtom::Marked(Marked::Marked))]
        );
    }
}
