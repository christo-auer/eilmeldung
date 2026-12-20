use std::{hash::Hash, str::FromStr};

use indexmap::IndexMap;

use crate::{config::toml_mappings, prelude::*};

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct InputConfig {
    pub scroll_amount: usize,
    pub timeout_millis: u64,

    pub mappings: IndexMap<KeySequence, CommandSequence>,
    pub feeds_mappings: IndexMap<KeySequence, CommandSequence>,
    pub articles_mappings: IndexMap<KeySequence, CommandSequence>,
    pub content_mappings: IndexMap<KeySequence, CommandSequence>,

    pub input_prompt_mappings: IndexMap<Key, InputPromptAction>,
}

impl InputConfig {
    fn override_mappings<K: Hash + Clone + Eq, V: Clone>(
        target_map: &mut IndexMap<K, V>,
        default_map: IndexMap<K, V>,
        is_empty: impl Fn(&V) -> bool,
    ) {
        default_map.into_iter().for_each(|(key_seq, cmd_seq)| {
            target_map.entry(key_seq).or_insert(cmd_seq);
        });

        target_map
            .iter()
            .filter_map(|(key_seq, command_seq)| is_empty(command_seq).then_some(key_seq))
            .cloned()
            .collect::<Vec<K>>()
            .into_iter()
            .for_each(|key| {
                target_map.shift_remove(&key);
            });
    }

    pub fn on_after_load(&mut self) -> color_eyre::Result<()> {
        let default = Self::default();
        Self::override_mappings(&mut self.mappings, default.mappings, |command_seq| {
            command_seq.commands.is_empty()
        });
        Self::override_mappings(
            &mut self.feeds_mappings,
            default.feeds_mappings,
            |command_seq| command_seq.commands.is_empty(),
        );
        Self::override_mappings(
            &mut self.articles_mappings,
            default.articles_mappings,
            |command_seq| command_seq.commands.is_empty(),
        );
        Self::override_mappings(
            &mut self.content_mappings,
            default.content_mappings,
            |command_seq| command_seq.commands.is_empty(),
        );

        Self::override_mappings(
            &mut self.input_prompt_mappings,
            default.input_prompt_mappings,
            |_| false,
        );

        Ok(())
    }
}

fn generate_default_input_mappings() -> IndexMap<KeySequence, CommandSequence> {
    toml_mappings! [
        "up"        = ["move up"]
        "down"      = ["move down"]
        "C-j"       = ["in feeds move down"]
        "C-k"       = ["in feeds move up"]
        "J"         = ["in content move down"]
        "K"         = ["in content move up"]
        "M-j"       = ["in articles move down"]
        "M-k"       = ["in articles move up"]
        "C-h"       = ["move left"]
        "C-l"       = ["move right"]
        "left"      = ["move left"]
        "right"     = ["move right"]
        "j"         = ["move down"]
        "k"         = ["move up"]
        "C-f"       = ["move pagedown"]
        "C-b"       = ["move pageup"]
        "g g"       = ["move first"]
        "G"         = ["move last"]
        "q"         = ["confirm quit"]
        "C-c"       = ["quit"]
        "C-r"       = ["reloadconfig"]
        "x"         = ["scrape"]
        "0 x"       = ["in articles scrape above"]
        "$ x"       = ["in articles scrape below"]
        "M-x"       = ["cmd in articles scrape"]
        "g f"       = ["focus panel feeds"]
        "g a"       = ["focus panel articles"]
        "g c"       = ["focus panel content"]
        ":"         = ["cmd"]
        "l"         = ["focus next"]
        "h"         = ["focus prev"]
        "tab"       = ["focus nextc"]
        "S-backtab" = ["focus prevc"]
        "y"         = ["share clipboard"]
        "o"         = ["open", "in articles read", "in articles move nextunread"]
        "C-o"       = ["open comments"]
        "O"         = ["open article unread", "confirm in articles read %"]
        "s"         = ["sync new"]
        "C-s"       = ["sync unread"]
        "r"         = ["read", "move nextunread"]
        "t"         = ["cmd tag"]
        "T"         = ["cmd untag"]
        "M-r"       = ["cmd read"]
        "u"         = ["unread"]
        "M-u"       = ["cmd unread"]
        "m"         = ["mark"]
        "M-m"       = ["cmd mark"]
        "v"         = ["unmark"]
        "M-v"       = ["cmd unmark"]
        "; ;"       = ["cmd open hint"]
        "; y"       = ["cmd share clipboard"]
        "; s"       = ["cmd share"]
        "; p"       = ["cmd imageload hint"]
        "P"         = ["imageload visible"]
        "C-x"       = ["clear"]
        "C-z"       = ["undo"]

        // resize
        "<" = ["in feeds resize -5"]
        ">" = ["in feeds resize +5"]
        "| <" = ["in feeds resize 0%"]
        "| >" = ["in feeds resize 100%"]
        "| 1" = ["in feeds resize 10%"]
        "| 2" = ["in feeds resize 20%"]
        "| 3" = ["in feeds resize 30%"]
        "| 4" = ["in feeds resize 40%"]
        "| 5" = ["in feeds resize 50%"]
        "| 6" = ["in feeds resize 60%"]
        "| 7" = ["in feeds resize 70%"]
        "| 8" = ["in feeds resize 80%"]
        "| 9" = ["in feeds resize 90%"]
        "| 0" = ["in feeds resize"]

        "[" = ["in articles resize -1"]
        "]" = ["in articles resize +1"]
        "_ _" = ["in articles resize 100%"]
        "- -" = ["in articles resize 0%"]
        "- 1" = ["in articles resize 10%"]
        "- 2" = ["in articles resize 20%"]
        "- 3" = ["in articles resize 30%"]
        "- 4" = ["in articles resize 40%"]
        "- 5" = ["in articles resize 50%"]
        "- 6" = ["in articles resize 60%"]
        "- 7" = ["in articles resize 70%"]
        "- 8" = ["in articles resize 80%"]
        "- 9" = ["in articles resize 90%"]
        "- 0" = ["in feeds resize"]

        // flagging
        "f"         = ["flag", "in articles move down"]
        "d"         = ["unflag", "in articles move down"]
        "i"         = ["flaginvert", "in articles move down"]
        "0 f"       = ["flag above"]
        "$ f"       = ["flag below"]
        "F"         = ["flag all"]
        "M-f"       = ["cmd flag"]
        "0 d"       = ["unflag above"]
        "$ d"       = ["unflag below"]
        "D"         = ["unflag all"]
        "M-d"       = ["cmd unflag"]
        "0 i"       = ["flaginvert above"]
        "$ i"       = ["flaginvert below"]
        "I"         = ["flaginvert all"]
        "M-i"       = ["cmd flaginvert"]

        "1"         = ["show all"]
        "2"         = ["show unread"]
        "3"         = ["show marked"]
        "z"         = ["zen"]
        "C"         = ["cards"]
        "/"         = ["search prompt"]
        "n"         = ["search next"]
        "N"         = ["search prev"]
        "="         = ["cmd filter by"]
        "+ r"       = ["filter clear"]
        "+ +"       = ["filter apply"]
        "\\"        = ["cmd sort by"]
        "| |"       = ["sort reverse"]
        "| r"       = ["sort clear"]
        "S"         = ["cmd share"]
        "e"         = ["open enclosure"]
        "E"         = ["cmd open enclosure"]
        "?"         = ["helpinput"]
    ]
}

fn generate_default_feeds_input_mappings() -> IndexMap<KeySequence, CommandSequence> {
    toml_mappings![
        "space"     = ["toggle"]
        "c w"       = ["cmd change name"]
        "c d"       = ["confirm remove current"]
        "c x"       = ["confirm remove all"]
        "c f"       = ["cmd add feed"]
        "c e"       = ["confirm add feed https://github.com/christo-auer/eilmeldung/releases.atom eilmeldung releases"]
        "c a"       = ["cmd add category"]
        "c u"       = ["cmd change url"]
        "c y"       = ["change yank"]
        "c p"       = ["change paste after"]
        "c P"       = ["change paste before"]
        "c c"       = ["cmd change color"]
        "c s"       = ["confirm sort feeds"]
    ]
}

fn generate_default_articles_input_mappings() -> IndexMap<KeySequence, CommandSequence> {
    toml_mappings![
        "R"         = ["confirm read %"]
        "0 r"       = ["confirm read above"]
        "$ r"       = ["confirm read below"]
        "U"         = ["confirm unread %"]
        "0 u"       = ["confirm unread above"]
        "$ u"       = ["confirm unread below"]
        "M"         = ["confirm mark %"]
        "0 m"       = ["confirm mark above"]
        "$ m"       = ["confirm mark below"]
        "V"         = ["confirm unmark %"]
        "0 v"       = ["confirm unmark above"]
        "$ v"       = ["confirm unmark below"]
    ]
}

fn generate_default_content_input_mappings() -> IndexMap<KeySequence, CommandSequence> {
    toml_mappings![
        "J"       = ["in content move pagedown"]
        "K"       = ["in content move pageup"]
    ]
}

fn generate_default_text_prompt_mappings() -> IndexMap<Key, InputPromptAction> {
    vec![
        ("enter", "submit"),
        ("esc", "abort"),
        ("C-g", "abort"),
        ("C-u", "clear"),
        ("tab", "complete"),
        ("backtab", "completeback"),
        ("up", "prev"),
        ("down", "next"),
    ]
    .into_iter()
    .map(|(key, input_prompt_action)| {
        (
            Key::from_str(key).unwrap(),
            InputPromptAction::from_str(input_prompt_action).unwrap(),
        )
    })
    .collect()
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            scroll_amount: 10,
            timeout_millis: 5000,
            mappings: generate_default_input_mappings(),
            feeds_mappings: generate_default_feeds_input_mappings(),
            articles_mappings: generate_default_articles_input_mappings(),
            content_mappings: generate_default_content_input_mappings(),
            input_prompt_mappings: generate_default_text_prompt_mappings(),
        }
    }
}

impl InputConfig {
    fn match_single_key(&self, key: &Key) -> Option<&CommandSequence> {
        self.mappings.get(&KeySequence { keys: vec![*key] })
    }

    pub fn match_single_key_to_single_command(&self, key: &Key) -> Option<&Command> {
        self.match_single_key(key).and_then(|command_sequence| {
            let first = command_sequence.commands.first();
            first.filter(|_| command_sequence.commands.len() == 1)
        })
    }
}
#[cfg(test)]
mod tests {
    use crate::config::{Config, input_config::InputConfig};

    fn ixmap_debug_string<K, V>(ixmap: &mut indexmap::IndexMap<K, V>) -> String
    where
        K: std::fmt::Display + std::fmt::Debug,
        V: std::fmt::Debug,
    {
        ixmap.sort_by_key(|k, _| format!("{}", k));
        format!("{:#?}", ixmap)
    }

    #[test]
    fn default_input_config_matches_default_config_toml() {
        let toml_str = include_str!("../../examples/default-config.toml");
        let mut config_from_toml: Config =
            toml::de::from_str(toml_str).expect("couldn't parse default-config.toml");
        config_from_toml
            .input_config
            .mappings
            .sort_by_key(|k, _| format!("{}", k));

        let mut default_config = InputConfig::default();
        default_config.mappings.sort_by_key(|k, _| format!("{}", k));

        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.input_config.mappings),
            ixmap_debug_string(&mut default_config.mappings),
        );
        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.input_config.feeds_mappings),
            ixmap_debug_string(&mut default_config.feeds_mappings),
        );
        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.input_config.articles_mappings),
            ixmap_debug_string(&mut default_config.articles_mappings),
        );
        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.input_config.content_mappings),
            ixmap_debug_string(&mut default_config.content_mappings),
        );
        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.input_config.input_prompt_mappings),
            ixmap_debug_string(&mut default_config.input_prompt_mappings),
        );
    }
}
