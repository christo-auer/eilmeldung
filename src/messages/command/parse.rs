use std::str::FromStr;

use news_flash::models::Url;
use ratatui::style::{Color, ParseColorError};
use serde::Deserialize;
use strum::EnumMessage;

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

    #[error("open target expected")]
    OpenTargetExpected,

    #[error("sort target expected")]
    SortTargetExpected,

    #[error("expecting a word")]
    WordExpected(String),

    #[error("expecting something: {0}")]
    SomethingExpected(String),

    #[error("unexpected")]
    Unexpected(String),

    #[error("command is deprecated: {0}")]
    Deprecated(String),

    #[error("filter argument expected")]
    FilterArgExpected,

    #[error("search argument expected")]
    SearchArgExpected,

    #[error("add argument expected")]
    AddArgExpected,

    #[error("sync arg expected")]
    SyncArgExpected,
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
            C::Open(..) => C::Open(match args.as_deref() {
                None if eager => return Err(CommandParseError::OpenTargetExpected),
                None => OpenTarget::Article(ActionScope::Current),
                Some(..) => expect_open_target(&mut args, eager)?,
            }),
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

            C::Add(..) => C::Add(Some({
                let add_arg = expect_from_next_word(&mut args, "add argument expected")
                    .map_err(|_| CommandParseError::AddArgExpected)?;

                use AddArg as A;
                match add_arg {
                    A::Feed(..) => {
                        let url = Url::new(expect_from_next_word::<reqwest::Url>(
                            &mut args,
                            "expecting feed URL",
                        )?);
                        A::Feed(Some(url), args)
                    }
                    A::Tag(..) => {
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
                        A::Tag(tag_title, color)
                    }
                    A::Category(..) => {
                        A::Category(expect_something(args, "expecting category name")?)
                    }
                }
            })),

            C::FeedListSync(..) => C::FeedListSync({
                let sync_arg_res = expect_from_next_word(&mut args, "sync arg expected")
                    .map_err(|_| CommandParseError::SyncArgExpected);

                match sync_arg_res {
                    Err(..) if eager => return Err(CommandParseError::SyncArgExpected),
                    Err(..) => SyncArg::New,
                    Ok(sync_arg) => sync_arg,
                }
            }),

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

            C::FeedListRenameEntity(..) => {
                C::FeedListRenameEntity(expect_something(args, "expecting new name")?)
            }

            C::FeedListTagChangeColor(..) => {
                let color: Color = expect_from_next_word(&mut args, "expecting tag color")
                    .map_err(|_| E::ColorExpected(ParseColorError))?;
                expect_nothing(args)?;
                C::FeedListTagChangeColor(color)
            }

            C::FeedListExpandCategories(_) => C::FeedListExpandCategories(
                expect_from_next_word(&mut args, "article scope expected")
                    .map_err(|_| E::ArticleScopeExpected)?,
            ),

            C::Show(..) => C::Show(
                expect_from_next_word::<ArticleScope>(&mut args, "expecting article scope")
                    .map_err(|_| E::ArticleScopeExpected)?,
            ),

            C::Search(..) => C::Search({
                let args_before = args.clone();
                let search_arg = expect_from_next_word(&mut args, "search arg expected");

                use SearchArg as A;
                match search_arg {
                    Err(..) if eager => return Err(E::SearchArgExpected),
                    res @ (Ok(A::Articles(..)) | Err(..)) => {
                        SearchArg::Articles(ArticleQuery::from_str(
                            expect_something(
                                if res.is_ok() { args } else { args_before },
                                "expecting article query",
                            )
                            .map_err(|_| {
                                E::ArticleQueryExpected(QueryParseError::KeyOrWordExpected(
                                    0,
                                    "".to_owned(),
                                ))
                            })?
                            .as_str(),
                        )?)
                    }
                    Ok(A::Feeds(..)) => A::Feeds(Some(SearchTerm::from_str(
                        &expect_something(args, "expecting search term")
                            .map_err(|_| CommandParseError::SearchTermExpected)?,
                    )?)),
                    Ok(search_arg) => search_arg,
                }
            }),

            C::Filter(..) => C::Filter({
                let args_before = args.clone();

                let filter_arg_res = expect_from_next_word(&mut args, "filter arg expected");

                match filter_arg_res {
                    Err(..) if eager => return Err(E::FilterArgExpected),
                    Err(..) => {
                        FilterArg::By(ArticleQuery::from_str(&args_before.unwrap_or_default())?)
                    }
                    Ok(filter_arg) => match filter_arg {
                        FilterArg::By(..) | FilterArg::Sticky(..) if eager => {
                            return Err(CommandParseError::ArticleQueryExpected(
                                QueryParseError::KeyOrWordExpected(0, "".to_owned()),
                            ));
                        }
                        FilterArg::By(..) => {
                            FilterArg::By(ArticleQuery::from_str(&args.unwrap_or_default())?)
                        }
                        FilterArg::Sticky(..) => {
                            FilterArg::Sticky(ArticleQuery::from_str(&args.unwrap_or_default())?)
                        }
                        filter_arg => filter_arg,
                    },
                }
            }),

            C::Sort(..) => C::Sort({
                let sort_arg = expect_from_next_word(&mut args, "sort target expected")
                    .map_err(|_| CommandParseError::SortTargetExpected)?;

                use SortArg as T;
                match sort_arg {
                    T::By(_) if eager => {
                        return Err(CommandParseError::SortOrderExpected(
                            SortOrderParseError::UnknownError,
                        ));
                    }
                    T::By(_) => T::By(expect_from_rest(&mut args)?),
                    target => {
                        expect_nothing(args)?;
                        target
                    }
                }
            }),

            C::ContentImageLoad(..) => C::ContentImageLoad(expect_from_rest(&mut args)?),

            C::Share(..) => {
                let share_target = expect_word(&mut args, "expecting share target")
                    .map_err(|_| E::ShareTargetExpected)?;

                match args {
                    None if eager => return Err(CommandParseError::OpenTargetExpected),
                    None => C::Share(share_target, OpenTarget::Article(ActionScope::Current)),
                    Some(_) => C::Share(share_target, expect_open_target(&mut args, eager)?),
                }
            }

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

            deprecated_command if deprecated_command.is_deprecated() => {
                return Err(CommandParseError::Deprecated(
                    deprecated_command
                        .get_detailed_message()
                        .unwrap()
                        .to_owned(),
                )); // <- this must fail hard
            }

            command_without_args => command_without_args,
        })
    }
}

fn expect_open_target(
    args: &mut Option<String>,
    eager: bool,
) -> Result<OpenTarget, CommandParseError> {
    let former_args = args.clone();
    let open_target = expect_from_next_word(args, "expecting open target");
    Ok(match open_target {
        Ok(OpenTarget::Article(..)) => {
            OpenTarget::Article(ActionScope::from_option_string(args.as_deref())?)
        }
        Ok(OpenTarget::Comments(..)) => {
            OpenTarget::Comments(ActionScope::from_option_string(args.as_deref())?)
        }
        Ok(OpenTarget::Enclosure(..)) => match *args {
            None if !eager => OpenTarget::Enclosure(None),
            None => return Err(CommandParseError::EnclosureTypeExpected),
            Some(..) => OpenTarget::Enclosure(Some(
                expect_from_next_word(args, "enclosure type expected")
                    .map_err(|_| CommandParseError::EnclosureTypeExpected)?,
            )),
        },
        Ok(OpenTarget::Hint(..)) => {
            OpenTarget::Hint(expect_something(args.to_owned(), "URL hint expected")?)
        }
        Err(..) => OpenTarget::Article(ActionScope::from_option_string(former_args.as_deref())?),
    })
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
