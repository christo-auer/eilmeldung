use std::{str::FromStr, sync::LazyLock};

use news_flash::models::Url;
use ratatui::style::ParseColorError;
use regex::Regex;
use serde::Deserialize;

use crate::prelude::*;

static SPLIT_WHITESPACE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::from_str(r"[ \t]+").unwrap());

fn expect_word<'a>(s: &mut Option<&'a str>) -> Option<&'a str> {
    let Some(rest) = s else {
        return None;
    };

    let mut pieces = SPLIT_WHITESPACE_REGEX.splitn(rest, 2);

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

fn expect_from_rest<T: FromStr>(s: Option<&str>) -> Result<T, CommandParseError>
where
    T::Err: Into<CommandParseError>,
{
    T::from_str(s.unwrap_or_default()).map_err(|e| e.into())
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
            C::CommandConfirm(_) => {
                let command = Command::parse(args.ok_or(E::CommandExpected)?, eager)?;

                match command {
                    C::Deprecated(..) => command,
                    _ => C::CommandConfirm(Box::new(command)),
                }
            }

            C::In(..) => {
                let panel = expect_from_next_word(&mut args)?;
                let command = Command::parse(args.ok_or(E::CommandExpected)?, eager)?;

                match command {
                    C::Deprecated(..) => command,
                    _ => C::In(panel, Box::new(command)),
                }
            }

            C::Move(..) => C::Move({
                let navigate_arg = expect_from_next_word(&mut args)?;

                match navigate_arg {
                    direction @ (MoveArg::Up(_) | MoveArg::Down(_)) => match args {
                        None if eager => return Err(E::AmountExpected),
                        _ => {
                            let amount = args
                                .map(|args| args.parse::<u16>().map_err(|_| E::AmountExpected))
                                .transpose()?;

                            match direction {
                                MoveArg::Up(_) => MoveArg::Up(amount),
                                MoveArg::Down(_) => MoveArg::Down(amount),
                                _ => unreachable!(),
                            }
                        }
                    },
                    _ => navigate_arg,
                }
            }),

            C::Focus(_) => C::Focus({
                let focus_arg = expect_from_next_word(&mut args)?;

                match focus_arg {
                    FocusArg::Panel(_) => FocusArg::Panel(expect_from_rest(args)?),
                    _ => {
                        expect_nothing(args)?;
                        focus_arg
                    }
                }
            }),

            C::PanelResize(_) => match args {
                None if eager => return Err(E::ResizeArgExpected),
                _ => C::PanelResize(expect_from_rest(args)?),
            },

            action @ (C::ActionSetRead(_)
            | C::ActionSetMarked(_)
            | C::ActionSetFlagged(_)
            | C::ActionSetUnread(_)
            | C::ActionSetUnmarked(_)
            | C::ActionSetUnflagged(_)
            | C::ActionFlagInvert(_)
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
                            _ => Some(expect_from_rest(args)?),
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

            C::Change(..) => C::Change({
                let change_arg = expect_from_next_word(&mut args)?;

                match change_arg {
                    ChangeArg::Color(_) => ChangeArg::Color(Some(expect_from_rest(args)?)),
                    ChangeArg::Name(_) => ChangeArg::Name(match args {
                        None if eager => return Err(E::WordExpected("new name expected".into())),
                        _ => args
                            .ok_or(E::WordExpected("new name expected".into()))?
                            .into(),
                    }),
                    ChangeArg::Url(_) => ChangeArg::Url(Some(Url::new(expect_from_rest(args)?))),
                    ChangeArg::Paste(_) => ChangeArg::Paste(expect_from_rest(args)?),
                    change_arg => change_arg,
                }
            }),

            C::FeedListExpand(_) => C::FeedListExpand(match args {
                None if eager => return Err(E::ExpandArgExpected),
                None => ExpandArg::Current,
                Some(_) => {
                    let expand_arg = expect_from_next_word(&mut args)?;

                    match expand_arg {
                        ExpandArg::Scope(_) => ExpandArg::Scope(
                            expect_from_rest(args).map_err(|_| E::ArticleScopeExpected)?,
                        ),
                        ExpandArg::Current => ExpandArg::Current,
                    }
                }
            }),

            C::FeedListCollapse(_) => C::FeedListCollapse(match args {
                None if eager => return Err(E::CollapseArgExpected),
                None => CollapseArg::Current,
                Some(_) => expect_from_rest(args)?,
            }),

            C::Show(..) => {
                C::Show(expect_from_next_word(&mut args).map_err(|_| E::ArticleScopeExpected)?)
            }

            C::Remove(..) => C::Remove({
                match args {
                    None if eager => return Err(E::RemoveArgExpected),
                    None => RemoveArg::Current,
                    _ => expect_from_rest(args)?,
                }
            }),

            C::Search(..) => C::Search({
                let args_before = args.to_owned();
                let search_arg = expect_from_next_word(&mut args).ok();

                use SearchArg as A;
                match search_arg {
                    None if eager => return Err(E::SearchArgExpected),
                    None => SearchArg::Articles(expect_from_rest(args_before)?),
                    Some(A::Articles(..)) => SearchArg::Articles(expect_from_rest(args)?),
                    Some(A::Feeds(..)) => A::Feeds(Some(
                        expect_from_rest(args).map_err(|_| E::SearchTermExpected)?,
                    )),
                    Some(search_arg) => search_arg,
                }
            }),

            C::ArticleListQuery(_) => C::ArticleListQuery(expect_from_rest(args)?),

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
                    T::By(_) => T::By(expect_from_rest(args)?),
                    target => {
                        expect_nothing(args)?;
                        target
                    }
                }
            }),

            C::ContentImageLoad(..) => C::ContentImageLoad(expect_from_rest(args)?),

            C::Share(..) => {
                let share_target = expect_word(&mut args)
                    .ok_or(E::ShareTargetExpected)?
                    .to_owned();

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

            C::Opml(..) => {
                let opml_arg = expect_from_next_word(&mut args)?;

                let path = args.ok_or(E::FilePathExpected)?.into();

                match opml_arg {
                    OpmlArg::Export => C::Opml(OpmlArg::Export, path),
                    OpmlArg::Import => C::Opml(OpmlArg::Import, path),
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
                C::Deprecated(Box::new(deprecated_command))
            }

            command_without_args => {
                expect_nothing(args)?; // no arguments expecteird
                command_without_args
            }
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

#[cfg(test)]
mod tests {
    use claims::assert_matches;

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
            "move down",
            "move down -1",
            "move down 123",
            "move down 65535",
            "move down alot",
            "move up",
            "move up -1",
            "move up 123",
            "move up 65535",
            "move up alot",
            "expand scope all and some extra stuff",
            "expand scope all",
            "expand scope marked",
            "expand scope unread",
            "expand current",
            "opml export ../feeds.opml",
            "opml export",
            "opml import feeds.opml",
            "opml import",
            "filter apply",
            "filter by unread sort:\"<title\"",
            "filter clear",
            "filter sticky #favourite",
            "filter",
            "filter rust",
            "imageload hint j",
            "imageload hint J",
            "imageload hint",
            "imageload visible",
            "imageload",
            "in articles move up",
            "in content in articles in feeds move down",
            "in content move up",
            "in feeds move up",
            "in somewhere move up",
            "logout",
            "open article",
            "open comments",
            "open enclosure audio",
            "open enclosure image",
            "open enclosure video",
            "open enclosure",
            "open hint jk",
            "open hint J K",
            "open hint JK",
            "open hint J",
            "open hint",
            "open",
            "change paste after",
            "change paste before",
            "change paste",
            "change name new name",
            "change name",
            "change url https://www.example.org",
            "change url",
            "change yank",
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
            "resize 1",
            "resize 1 unit",
            "resize 2 units",
            "resize 3 lengths",
            "resize 4 length",
            "resize 5",
            "resize 6%",
            "resize",
            "resize -1",
            "resize +1 unit",
            "resize -2 units",
            "resize +3 lengths",
            "resize -4 length",
            "resize +5",
            "resize -6%",
            "search articles /.*eilmeldung.*/",
            "search articles rust",
            "search articles",
            "search feeds /.*eilmeldung.*/",
            "search feeds rust",
            "search feeds",
            "search next",
            "search prev",
            "search",
            "search rust",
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
            "change color #ff00",
            "change color #ff0000",
            "change color #ff000x",
            "change color red",
            "change color",
            "unread eilmeldung flagged marked",
            "unread flagged below",
            "unread",
            "move up -1",
            "move up 123",
            "move up 65535",
            "remove current",
            "remove all",
            "remove",
            "remove current and some trailing stuff",
            "toggle",
            "toggle current",
            "nop",
            "undo",
            "undo last",
            "quit",
            "confirm quit",
            "helpinput",
            "help input",
            "redraw",
            "reloadconfig",
            "focus",
            "focus next",
            "focus nextc",
            "focus prev",
            "focus prevc",
            "focus panel articles",
            "focus panel feeds",
            "focus panel content",
            "collapse",
            "collapse current",
            "collapse all",
            "mark unread",
            "mark above",
            "mark below",
            "mark all",
            "mark %",
            "mark .",
            "mark #notmarked",
            "unmark marked read",
            "flag !flagged",
            "unflag flagged",
            "flaginvert unread",
            "flaginvert above",
            "untag #readlater read",
            "scrape %",
            "scrape current",
            "scrape",
            "query lastsync",
            "query flagged",
            "cmd tag",
            "theme",
            "theme dracula",
            "move up",
            "move up 2",
            "move up -2",
            "move down",
            "move down 2",
            "move down -2",
            "move right",
            "move left",
            "move pagedown",
            "move pageup",
            "move first",
            "move last",
            "move",
            "zen",
            "zen meditation",
            "clear",
            "clear path",
            "refresh",
            "refresh now",
            "_search",
            "_abort",
            "_submit",
            "_clear",
        ];

        let parse_results = Vec::from_iter(test_input.iter().map(|s| ParseResult {
            input: s,
            eager: Command::parse(s, true),
            lazy: Command::parse(s, false),
        }));

        insta::assert_debug_snapshot!(parse_results);
    }

    #[test]
    fn test_command_parse_deprecated() {
        let test_input = [
            "feedadd",
            "feedadd https://www.example.org",
            "feedadd https://www.example.org Example",
            "categoryadd",
            "categoryadd blub",
            "tagadd readlater",
            "tagadd readlater #001122",
            "openenclosure",
            "openenclosure audio",
            "openenclosure video",
            "openenclosure image",
            "sortreverse",
            "sortclear",
            "sortfeeds",
            "hintfollow",
            "hintfollow jk",
            "filtersticky unread",
            "filtersticky",
            "filterapply",
            "filterclear",
            "searcharticles",
            "searcharticles rust",
            "searchnext",
            "searchprev",
            "hintshare mastodon jk",
            "expandcategories",
            "expandcategories unread",
            "expandcategories all",
            "collapseall",
            "next",
            "prev",
            "nextc",
            "prevc",
            "importopml feeds.opml",
            "exportopml feeds.opml",
            "up",
            "up 2",
            "down",
            "down 3",
            "pageup",
            "pagedown",
            "gotofirst",
            "gotolast",
            "left",
            "right",
            "nextunread",
            "rename",
            "rename new name",
            "tagchangecolor",
            "tagchangecolor #001122",
            "feedchangeurl",
            "feedchangeurl https://www.examples.org",
            "yank",
            "paste",
            "paste before",
            "paste after",
            "removeall",
            "confirm removeall",
            "in articles removeall",
            "confirm in articles removeall",
            "in articles confirm removeall",
        ];

        for (eager_result, lazy_result) in Vec::from_iter(
            test_input
                .iter()
                .map(|s| (Command::parse(s, true), Command::parse(s, false))),
        ) {
            assert_matches!(eager_result, Ok(Command::Deprecated(..)));
            assert_matches!(lazy_result, Ok(Command::Deprecated(..)));
        }
    }
}
