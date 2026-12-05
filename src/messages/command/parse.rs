use std::str::FromStr;

use news_flash::models::Url;
use ratatui::style::{Color, ParseColorError};
use serde::Deserialize;

use crate::prelude::*;

#[derive(thiserror::Error, Debug)]
pub enum CommandParseError {
    #[error("expecting command")]
    CommandExpected,

    #[error("expecting command name: {0}")]
    CommandNameExpected(#[from] strum::ParseError),

    #[error("amount expected")]
    AmountExpected,

    #[error("expecting tag")]
    TagExpected,

    #[error("article scope")]
    ArticleScopeExpected,

    #[error("expecting color: {0}")]
    ColorExpected(#[from] ParseColorError),

    #[error("expecting URL: {0}")]
    URLExpected(#[from] url::ParseError),

    #[error("expecting panel")]
    PanelExpected,

    #[error("expecting position")]
    PositionExpected,

    #[error("action scope expected")]
    ActionScopeExpected,

    #[error("expecting article search query: {0}")]
    ArticleQueryExpected(#[from] QueryParseError),

    #[error("expecting share target")]
    ShareTargetExpected,

    #[error("expecting pipe target")]
    PipeTargetExpected,

    #[error("shell command expected")]
    ShellCommandExpected,

    #[error("expecting file path")]
    FilePathExpected,

    #[error("sort order expected: {0}")]
    SortOrderExpected(#[from] SortOrderParseError),

    #[error("enclosure type expected")]
    EnclosureTypeExpected,

    #[error("expecting `NOW` as parameter for confirmation")]
    ConfirmationExpected,

    #[error("search term expected (quoted string, regex or single word)")]
    SearchTermExpected,

    #[error("URL hint expected")]
    UrlHintExpected,

    #[error("Valid theme name expected")]
    ThemeNameExpected,

    #[error("Resize argument expected")]
    ResizeArgExpected,

    #[error("visible or hint <URL-hint> expected: {0}")]
    LoadImageArgExpected(String),

    #[error("expecting a word")]
    WordExpected(String),

    #[error("expecting something: {0}")]
    SomethingExpected(String),

    #[error("unexpected")]
    Unexpected(String),
}

fn split_off_first(s: &str) -> (String, Option<String>) {
    let trimmed = s.trim();
    let end_pos = trimmed.find(" ");

    let first = match end_pos {
        Some(pos) => &trimmed[..pos],
        None => trimmed,
    };

    let args = end_pos
        .map(|pos| (trimmed[pos + 1..]).to_owned())
        .to_owned();

    (first.trim().to_owned(), args)
}

fn expect_word(s: &mut Option<String>, to_expect: &str) -> Result<String, CommandParseError> {
    let Some(args) = s.as_mut() else {
        return Err(CommandParseError::WordExpected(to_expect.to_owned()));
    };

    let (word, tail) = split_off_first(args.as_str());

    *s = tail;

    Ok(word)
}

fn expect_something(s: Option<String>, to_expect: &str) -> Result<String, CommandParseError> {
    s.ok_or(CommandParseError::SomethingExpected(to_expect.to_owned()))
}

fn expect_from_next_word<T: FromStr>(
    s: &mut Option<String>,
    to_expect: &str,
) -> Result<T, CommandParseError>
where
    T::Err: Into<CommandParseError>,
{
    let word = expect_word(s, to_expect);
    T::from_str(word.as_deref().unwrap_or_default()).map_err(|e| e.into())
}

fn expect_from_rest<T: FromStr>(s: &mut Option<String>) -> Result<T, CommandParseError>
where
    T::Err: Into<CommandParseError>,
{
    T::from_str(s.as_deref().unwrap_or_default()).map_err(|e| e.into())
}

fn expect_nothing(s: Option<String>) -> Result<(), CommandParseError> {
    match s {
        Some(s) => Err(CommandParseError::Unexpected(s)),
        None => Ok(()),
    }
}

impl Command {
    pub fn parse(s: &str, eager: bool) -> Result<Self, CommandParseError> {
        use CommandParseError as E;

        let mut args = if s.is_empty() {
            None
        } else {
            Some(s.to_owned())
        };

        let command: Command = expect_from_next_word(&mut args, "expecting command")?;

        use Command as C;
        Ok(match command {
            C::CommandConfirm(_) => {
                let Some(args) = args else {
                    return Err(E::CommandExpected);
                };
                C::CommandConfirm(Box::new(Command::parse(&args, eager)?))
            }

            C::In(..) => {
                let panel: Panel =
                    expect_from_next_word(&mut args, "expecting panel: feeds, articles, content")?;

                let Some(args) = args else {
                    return Err(E::CommandExpected);
                };

                C::In(panel, Box::new(Command::parse(&args, eager)?))
            }

            navigate @ (C::NavigateUp(_) | C::NavigateDown(_)) => {
                let amount = args
                    .map(|args| args.parse::<u16>().map_err(|_| E::AmountExpected))
                    .transpose()?;

                match navigate {
                    C::NavigateDown(_) => C::NavigateDown(amount),
                    C::NavigateUp(_) => C::NavigateUp(amount),
                    _ => unreachable!(),
                }
            }

            C::PanelFocus(_) => {
                let panel: Panel =
                    expect_from_next_word(&mut args, "expecting panel: feeds, articles, content")?;
                C::PanelFocus(panel)
            }

            C::PanelResize(_) => {
                let resize_arg = expect_from_rest::<ResizeArg>(&mut args)?;
                C::PanelResize(resize_arg)
            }

            C::ActionSetRead(..) => {
                let action_scope: ActionScope = match args {
                    None => {
                        if eager {
                            return Err(E::ActionScopeExpected);
                        } else {
                            ActionScope::Current
                        }
                    }
                    _ => ActionScope::from_option_string(args.as_deref())?,
                };

                C::ActionSetRead(action_scope)
            }

            C::ActionSetUnread(..) => {
                C::ActionSetUnread(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionOpenInBrowser(..) => {
                C::ActionOpenInBrowser(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionOpenCommentsInBrowser(..) => {
                C::ActionOpenCommentsInBrowser(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionSetMarked(..) => {
                C::ActionSetMarked(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionSetUnmarked(..) => {
                C::ActionSetUnmarked(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionSetFlagged(..) => {
                C::ActionSetFlagged(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionSetUnflagged(..) => {
                C::ActionSetUnflagged(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionFlagInvert(..) => {
                C::ActionFlagInvert(ActionScope::from_option_string(args.as_deref())?)
            }
            C::ActionScrape(..) => {
                C::ActionScrape(ActionScope::from_option_string(args.as_deref())?)
            }
            tag_command @ (C::ActionTagArticles(..) | C::ActionUntagArticles(..)) => {
                let tag =
                    expect_word(&mut args, "expecting tag name").map_err(|_| E::TagExpected)?;

                match tag_command {
                    C::ActionTagArticles(..) => {
                        C::ActionTagArticles(ActionScope::from_option_string(args.as_deref())?, tag)
                    }
                    C::ActionUntagArticles(..) => C::ActionUntagArticles(
                        ActionScope::from_option_string(args.as_deref())?,
                        tag,
                    ),
                    _ => unreachable!(),
                }
            }

            C::FeedListFeedAdd(..) => {
                let url = Url::new(expect_from_next_word::<reqwest::Url>(
                    &mut args,
                    "expecting feed URL",
                )?);
                C::FeedListFeedAdd(Some(url), args)
            }

            C::FeedListFeedChangeUrl(..) => {
                let url = Url::new(expect_from_next_word::<reqwest::Url>(
                    &mut args,
                    "expecting feed URL",
                )?);
                expect_nothing(args)?;
                C::FeedListFeedChangeUrl(Some(url))
            }

            C::FeedListPasteFeedOrCategory(..) => {
                let position =
                    expect_from_next_word::<PastePosition>(&mut args, "expecting paste position")
                        .map_err(|_| E::PositionExpected)?;
                expect_nothing(args)?;
                C::FeedListPasteFeedOrCategory(position)
            }

            C::FeedListCategoryAdd(..) => {
                C::FeedListCategoryAdd(expect_something(args, "expecting category name")?)
            }

            C::FeedListRenameEntity(..) => {
                C::FeedListRenameEntity(expect_something(args, "expecting new name")?)
            }

            C::FeedListTagChangeColor(..) => {
                let color: Color = expect_from_next_word(&mut args, "expecting tag color")
                    .map_err(|_| E::ColorExpected(ParseColorError))?;
                expect_nothing(args)?;
                C::FeedListTagChangeColor(color)
            }

            C::TagAdd(..) => {
                let tag_title = expect_word(&mut args, "expecting tag name")?;
                let color: Option<Color> = match args {
                    None => {
                        if eager {
                            return Err(E::ColorExpected(ParseColorError));
                        } else {
                            None
                        }
                    }
                    _ => Some(expect_from_next_word(&mut args, "expecting tag color")?),
                };
                expect_nothing(args)?;
                C::TagAdd(tag_title, color)
            }

            C::FeedListExpandCategories(_) => C::FeedListExpandCategories(
                expect_from_next_word(&mut args, "article scope expected")
                    .map_err(|_| E::ArticleScopeExpected)?,
            ),

            C::Show(..) => C::Show(
                expect_from_next_word::<ArticleScope>(&mut args, "expecting article scope")
                    .map_err(|_| E::ArticleScopeExpected)?,
            ),

            C::ArticleOpenEnclosure(..) => match args {
                None if !eager => C::ArticleOpenEnclosure(None),
                None => return Err(E::EnclosureTypeExpected),
                Some(..) => C::ArticleOpenEnclosure(Some(
                    expect_from_next_word(&mut args, "enclosure type expected")
                        .map_err(|_| E::EnclosureTypeExpected)?,
                )),
            },

            C::ArticleListSearch(..) => C::ArticleListSearch(ArticleQuery::from_str(
                expect_something(args, "expecting article query")
                    .map_err(|_| {
                        E::ArticleQueryExpected(QueryParseError::KeyOrWordExpected(
                            0,
                            "".to_owned(),
                        ))
                    })?
                    .as_str(),
            )?),

            C::Search(..) => C::Search(Some(
                expect_from_next_word::<SearchTerm>(&mut args, "expecting search term")
                    .map_err(|_| E::SearchTermExpected)?,
            )),

            filter @ (C::ArticleListFilterSet(..) | C::ArticleListFilterSetSticky(..)) => {
                let query = ArticleQuery::from_str(
                    expect_something(args, "expecting article query")
                        .map_err(|_| {
                            E::ArticleQueryExpected(QueryParseError::KeyOrWordExpected(
                                0,
                                "".to_owned(),
                            ))
                        })?
                        .as_str(),
                )?;

                match filter {
                    C::ArticleListFilterSet(..) => C::ArticleListFilterSet(query),
                    C::ArticleListFilterSetSticky(..) => C::ArticleListFilterSetSticky(query),
                    _ => unreachable!(),
                }
            }

            C::ArticleListQuery(..) => C::ArticleListQuery(ArticleQuery::from_str(
                expect_something(args, "expecting article query")
                    .map_err(|_| {
                        E::ArticleQueryExpected(QueryParseError::KeyOrWordExpected(
                            0,
                            "".to_owned(),
                        ))
                    })?
                    .as_str(),
            )?),

            C::ArticleListSort(..) => C::ArticleListSort(SortOrder::from_str(
                expect_something(args, "expecting sort order")
                    .map_err(|_| {
                        E::SortOrderExpected(SortOrderParseError::OrderDirectionOrKeyExpected(
                            0,
                            "".to_owned(),
                        ))
                    })?
                    .as_str(),
            )?),

            C::ContentFollowHint(..) => C::ContentFollowHint(expect_word(&mut args, "URL hint")?),

            C::ContentImageLoad(..) => C::ContentImageLoad(expect_from_rest(&mut args)?),

            C::ContentShareHint(..) => {
                let share_target = expect_word(&mut args, "expecting share target")
                    .map_err(|_| E::ShareTargetExpected)?;
                let hint = expect_word(&mut args, "URL hint").map_err(|_| E::UrlHintExpected)?;

                C::ContentShareHint(share_target, hint)
            }

            C::ArticleShare(..) => C::ArticleShare(
                expect_word(&mut args, "expecting share target")
                    .map_err(|_| E::ShareTargetExpected)?,
            ),

            C::Pipe(..) => {
                let in_target = expect_from_next_word(&mut args, "in pipe target expected")
                    .map_err(|_| E::PipeTargetExpected)?;

                let out_target = expect_from_next_word(&mut args, "out pipe target expected")
                    .map_err(|_| E::PipeTargetExpected)?;

                let command = expect_something(args, "expecting shell command")
                    .map_err(|_| E::ShellCommandExpected)?;

                C::Pipe(in_target, out_target, command)
            }

            cmd @ (C::ExportOpml(..) | C::ImportOpml(..)) => {
                let path = expect_something(args, "expecting file path")
                    .map_err(|_| E::FilePathExpected)?;

                match cmd {
                    C::ExportOpml(..) => C::ExportOpml(path),
                    C::ImportOpml(..) => C::ImportOpml(path),
                    _ => unreachable!(),
                }
            }

            C::ChangeTheme(_) => match args {
                None if eager => return Err(E::ThemeNameExpected),
                None => C::ChangeTheme(None),
                mut args => {
                    let theme_name = expect_word(&mut args, "expecting valid theme name")
                        .map_err(|_| E::ThemeNameExpected)?;
                    expect_nothing(args)?;
                    C::ChangeTheme(Some(theme_name))
                }
            },

            C::Logout(..) => {
                let word = expect_word(
                    &mut args,
                    "expecting confirmation `NOW` if you are really sure",
                )
                .map_err(|_| E::ConfirmationExpected)?;
                expect_nothing(args)?;
                C::Logout(word)
            }

            C::CommandLineOpen(..) => C::CommandLineOpen(args),

            command_without_args => command_without_args,
        })
    }
}

impl<'de> Deserialize<'de> for Command {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;

        Command::parse(&s, false).map_err(|err| serde::de::Error::custom(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use crate::messages::command::{Command, parse::CommandParseError};

    #[derive(Debug)]
    #[allow(dead_code)]
    struct ParseResult<'a> {
        input: &'a str,
        eager: Result<Command, CommandParseError>,
        lazy: Result<Command, CommandParseError>,
    }

    #[test]
    fn test_command_parse() {
        let test_input = [
            "LOGOUT NOW",
            "LOGOUT no...",
            "LOGOUT",
            "add category blogs",
            "add category",
            "add feed http://example.org/feed.rss example.org news",
            "add feed http://example.org/feed.rss",
            "add feed https://example.com",
            "add feed not-a-url",
            "add feed",
            "add tag favourite magenta unexpected-word",
            "add tag favourite magenta",
            "add tag favourite",
            "add tag",
            "add",
            "confirm confirm confirm nop",
            "confirm something",
            "confirm",
            "down -1",
            "down 123",
            "down 65535",
            "expandcategories all and some extra stuff",
            "expandcategories all",
            "expandcategories marked",
            "expandcategories unread",
            "expandcategories",
            "exportopml ../feeds.opml",
            "exportopml",
            "filter apply",
            "filter by unread sort:\"<title\"",
            "filter clear",
            "filter sticky #favourite",
            "filter",
            "imageload hint J",
            "imageload hint",
            "imageload visible",
            "imageload",
            "importopml feeds.opml",
            "importopml",
            "in articles up",
            "in content in articles in feeds down",
            "in content up",
            "in feeds up",
            "in somewhere up",
            "logout",
            "open article",
            "open comments",
            "open enclosure audio",
            "open enclosure image",
            "open enclosure video",
            "open enclosure",
            "open hint J K",
            "open hint J",
            "open hint",
            "open",
            "openenclosure",
            "paste after",
            "paste before",
            "paste",
            "pipe html md cat",
            "pipe md md base64",
            "pipe md md",
            "pipe null md echo '<b>404</b>'",
            "pipe x null pwd",
            "read above",
            "read all",
            "read below",
            "read current",
            "read eilmeldung",
            "read",
            "resize 1 unit",
            "resize 2 units",
            "resize 3 lengths",
            "resize 4 length",
            "resize 5",
            "resize 6%",
            "resize",
            "search articles /.*eilmeldung.*/",
            "search articles rust",
            "search articles",
            "search feeds /.*eilmeldung.*/",
            "search feeds rust",
            "search feeds",
            "search next",
            "search prev",
            "search",
            "share clipboard comments all",
            "share instapaper",
            "share mastodon article",
            "share reddit",
            "share telegram",
            "share",
            "show all",
            "show marked",
            "show unread",
            "sort by <feed",
            "sort by >date",
            "sort by",
            "sort clear",
            "sort feeds",
            "sort reverse",
            "sort",
            "sync new",
            "sync unread",
            "sync",
            "tag favourite",
            "tag later below",
            "tag",
            "tagchangecolor #ff00",
            "tagchangecolor #ff0000",
            "tagchangecolor #ff000x",
            "tagchangecolor red",
            "tagchangecolor",
            "unread eilmeldung flagged marked",
            "unread flagged below",
            "unread",
            "up -1",
            "up 123",
            "up 65535",
        ];

        let parse_results = Vec::from_iter(test_input.iter().map(|s| ParseResult {
            input: s,
            eager: Command::parse(s, true),
            lazy: Command::parse(s, false),
        }));

        insta::assert_debug_snapshot!(parse_results);
    }
}
