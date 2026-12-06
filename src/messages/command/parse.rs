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

    #[error("article scope expected")]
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
    SortArgExpected,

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

    #[error("sync argument expected")]
    SyncArgExpected,

    #[error("expand argument expected")]
    ExpandArgExpected,

    #[error("collapse argument expected")]
    CollapseArgExpected,

    #[error("focus argument expected")]
    FocusArgExpected,

    #[error("paste position expected")]
    PastePositionExpected,
}

fn expect_word<'a>(s: &mut Option<&'a str>) -> Option<&'a str> {
    let Some(rest) = s else {
        return None;
    };

    let regex = regex::Regex::from_str(r"[ \t]+").unwrap();

    let mut pieces = regex.splitn(rest, 2);

    let word = pieces.next();
    *s = pieces.next();

    word
}

fn expect_from_next_word<T: FromStr>(s: &mut Option<&str>) -> Result<T, CommandParseError>
where
    T::Err: Into<CommandParseError>,
{
    let word = expect_word(s).unwrap_or_default();
    T::from_str(word).map_err(Into::into)
}

fn expect_from_rest<T: FromStr>(s: &mut Option<&str>) -> Result<T, CommandParseError>
where
    T::Err: Into<CommandParseError>,
{
    T::from_str(s.as_deref().unwrap_or_default()).map_err(|e| e.into())
}

fn expect_nothing(s: Option<&str>) -> Result<(), CommandParseError> {
    match s {
        Some(s) => Err(CommandParseError::Unexpected(s.to_owned())),
        None => Ok(()),
    }
}

impl Command {
    pub fn parse(s: &str, eager: bool) -> Result<Self, CommandParseError> {
        use Command as C;
        use CommandParseError as E;

        let mut args = if s.is_empty() { None } else { Some(s.trim()) };

        let command: Command = expect_from_next_word(&mut args)?;

        Ok(match command {
            C::CommandConfirm(_) => C::CommandConfirm(Box::new(Command::parse(
                args.ok_or(E::CommandExpected)?,
                eager,
            )?)),

            C::In(..) => C::In(
                expect_from_next_word(&mut args)?,
                Box::new(Command::parse(args.ok_or(E::CommandExpected)?, eager)?),
            ),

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

            C::Focus(_) => C::Focus({
                let focus_arg = expect_from_next_word(&mut args)?;

                match focus_arg {
                    FocusArg::Panel(_) => FocusArg::Panel(expect_from_rest(&mut args)?),
                    _ => {
                        expect_nothing(args)?;
                        focus_arg
                    }
                }
            }),

            C::PanelResize(_) => match args {
                None if eager => return Err(E::ResizeArgExpected),
                _ => C::PanelResize(expect_from_rest(&mut args)?),
            },

            action @ (C::ActionSetRead(_)
            | C::ActionSetMarked(_)
            | C::ActionSetFlagged(_)
            | C::ActionSetUnread(_)
            | C::ActionSetUnmarked(_)
            | C::ActionSetUnflagged(_)
            | C::ActionScrape(_)) => {
                let action_scope: ActionScope = match args {
                    None => {
                        if eager {
                            return Err(E::ActionScopeExpected);
                        } else {
                            ActionScope::Current
                        }
                    }
                    _ => ActionScope::from_option_string(args)?,
                };

                match action {
                    C::ActionSetRead(_) => C::ActionSetRead(action_scope),
                    C::ActionSetUnread(_) => C::ActionSetUnread(action_scope),
                    C::ActionSetMarked(_) => C::ActionSetMarked(action_scope),
                    C::ActionSetUnmarked(_) => C::ActionSetUnmarked(action_scope),
                    C::ActionSetFlagged(_) => C::ActionSetFlagged(action_scope),
                    C::ActionSetUnflagged(_) => C::ActionSetUnflagged(action_scope),
                    C::ActionFlagInvert(..) => C::ActionFlagInvert(action_scope),
                    C::ActionScrape(..) => C::ActionScrape(action_scope),
                    _ => unreachable!(),
                }
            }

            C::Open(..) => C::Open(match args {
                None if eager => return Err(E::OpenTargetExpected),
                None => OpenTarget::Article(ActionScope::Current),
                Some(..) => expect_open_target(&mut args, eager)?,
            }),
            tag_command @ (C::ActionTagArticles(..) | C::ActionUntagArticles(..)) => {
                let tag = expect_word(&mut args).ok_or(E::TagExpected)?;

                match args {
                    None if eager => return Err(E::ActionScopeExpected),
                    _ => match tag_command {
                        C::ActionTagArticles(..) => C::ActionTagArticles(
                            ActionScope::from_option_string(args)?,
                            tag.to_owned(),
                        ),
                        C::ActionUntagArticles(..) => C::ActionUntagArticles(
                            ActionScope::from_option_string(args)?,
                            tag.to_owned(),
                        ),
                        _ => unreachable!(),
                    },
                }
            }

            C::Add(..) => C::Add(Some({
                let add_arg = expect_from_next_word(&mut args)?;

                use AddArg as A;
                match add_arg {
                    A::Feed(..) => {
                        let url = Url::new(expect_from_next_word::<reqwest::Url>(&mut args)?);
                        A::Feed(Some(url), args.map(Into::into))
                    }
                    A::Tag(..) => {
                        let tag_title = expect_word(&mut args).ok_or(E::TagExpected)?;
                        let color: Option<Color> = match args {
                            None if eager => return Err(E::ColorExpected(ParseColorError)),
                            None => None,
                            _ => Some(expect_from_rest(&mut args)?),
                        };
                        A::Tag(tag_title.to_owned(), color)
                    }
                    A::Category(..) => A::Category(
                        args.ok_or(E::WordExpected("category name expected".into()))?
                            .into(),
                    ),
                }
            })),

            C::FeedListSync(..) => C::FeedListSync({
                match args {
                    None if eager => return Err(E::SyncArgExpected),
                    None => SyncArg::New,
                    Some(_) => expect_from_next_word(&mut args)?,
                }
            }),

            C::FeedListFeedChangeUrl(..) => {
                C::FeedListFeedChangeUrl(Some(Url::new(expect_from_rest(&mut args)?)))
            }

            C::FeedListPasteFeedOrCategory(..) => {
                C::FeedListPasteFeedOrCategory(expect_from_rest(&mut args)?)
            }

            C::FeedListRenameEntity(..) => C::FeedListRenameEntity(match args {
                None if eager => return Err(E::WordExpected("new name expected".into())),
                _ => args
                    .ok_or(E::WordExpected("new name expected".into()))?
                    .into(),
            }),

            C::FeedListTagChangeColor(..) => {
                C::FeedListTagChangeColor(expect_from_rest(&mut args)?)
            }

            C::FeedListExpand(_) => C::FeedListExpand(match args {
                None if eager => return Err(E::ExpandArgExpected),
                None => ExpandArg::Current,
                Some(_) => {
                    let expand_arg = expect_from_next_word(&mut args)?;

                    match expand_arg {
                        ExpandArg::Scope(_) => ExpandArg::Scope(
                            expect_from_rest(&mut args).map_err(|_| E::ArticleScopeExpected)?,
                        ),
                        ExpandArg::Current => ExpandArg::Current,
                    }
                }
            }),

            C::FeedListCollapse(_) => C::FeedListCollapse(match args {
                None if eager => return Err(E::CollapseArgExpected),
                None => CollapseArg::Current,
                Some(_) => expect_from_rest(&mut args)?,
            }),

            C::Show(..) => {
                C::Show(expect_from_next_word(&mut args).map_err(|_| E::ArticleScopeExpected)?)
            }

            C::Search(..) => C::Search({
                let mut args_before = args.to_owned();
                let search_arg = expect_from_next_word(&mut args).ok();

                use SearchArg as A;
                match search_arg {
                    None if eager => return Err(E::SearchArgExpected),
                    None => SearchArg::Articles(expect_from_rest(&mut args_before)?),
                    Some(A::Articles(..)) => SearchArg::Articles(expect_from_rest(&mut args)?),
                    Some(A::Feeds(..)) => A::Feeds(Some(
                        expect_from_rest(&mut args).map_err(|_| E::SearchTermExpected)?,
                    )),
                    Some(search_arg) => search_arg,
                }
            }),

            C::Filter(..) => C::Filter({
                let args_before = args.to_owned();

                let filter_arg_res = expect_from_next_word(&mut args).ok();

                match filter_arg_res {
                    None if eager => return Err(E::FilterArgExpected),
                    None => FilterArg::By(ArticleQuery::from_str(args_before.unwrap_or_default())?),
                    Some(filter_arg) => match filter_arg {
                        FilterArg::By(..) | FilterArg::Sticky(..) if eager => {
                            return Err(E::ArticleQueryExpected(
                                QueryParseError::KeyOrWordExpected(0, "".to_owned()),
                            ));
                        }
                        FilterArg::By(..) => {
                            FilterArg::By(ArticleQuery::from_str(args.unwrap_or_default())?)
                        }
                        FilterArg::Sticky(..) => {
                            FilterArg::Sticky(ArticleQuery::from_str(args.unwrap_or_default())?)
                        }
                        filter_arg => filter_arg,
                    },
                }
            }),

            C::Sort(..) => C::Sort({
                let sort_arg = expect_from_next_word(&mut args)?;

                use SortArg as T;
                match sort_arg {
                    T::By(_) if eager => {
                        return Err(E::SortOrderExpected(SortOrderParseError::UnknownError));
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
                let share_target = args.ok_or(E::ShareTargetExpected)?.into();

                match args {
                    None if eager => return Err(E::OpenTargetExpected),
                    None => C::Share(share_target, OpenTarget::Article(ActionScope::Current)),
                    Some(_) => C::Share(share_target, expect_open_target(&mut args, eager)?),
                }
            }

            C::Pipe(..) => {
                let in_target = expect_from_next_word(&mut args)?;
                let out_target = expect_from_next_word(&mut args)?;
                let command = args.ok_or(E::ShellCommandExpected)?.into();
                C::Pipe(in_target, out_target, command)
            }

            cmd @ (C::ExportOpml(..) | C::ImportOpml(..)) => {
                let path = args.ok_or(E::FilePathExpected)?.into();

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
                    let theme_name = expect_word(&mut args).ok_or(E::ThemeNameExpected)?.into();
                    expect_nothing(args)?;
                    C::ChangeTheme(Some(theme_name))
                }
            },

            C::Logout(..) => {
                let word = expect_word(&mut args)
                    .ok_or(E::ConfirmationExpected)?
                    .into();
                expect_nothing(args)?;
                C::Logout(word)
            }

            C::CommandLineOpen(..) => C::CommandLineOpen(args.map(Into::into)),

            deprecated_command if deprecated_command.is_deprecated() => {
                return Err(E::Deprecated(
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
    args: &mut Option<&str>,
    eager: bool,
) -> Result<OpenTarget, CommandParseError> {
    let former_args = args.to_owned();
    let open_target = expect_from_next_word(args);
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
            Some(..) => OpenTarget::Enclosure(Some(expect_from_next_word(args)?)),
        },
        Ok(OpenTarget::Hint(..)) => {
            OpenTarget::Hint(args.ok_or(CommandParseError::UrlHintExpected)?.into())
        }
        Err(..) => OpenTarget::Article(ActionScope::from_option_string(former_args)?),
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
