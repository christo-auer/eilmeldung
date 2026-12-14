use indexmap::IndexMap;

use crate::{config::toml_mappings, prelude::*};

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct InputConfig {
    pub scroll_amount: usize,
    pub timeout_millis: u64,
    pub mappings: IndexMap<KeySequence, CommandSequence>,
}

impl InputConfig {
    pub async fn validate(&mut self) -> color_eyre::Result<()> {
        Self::default()
            .mappings
            .into_iter()
            .for_each(|(key_seq, cmd_seq)| {
                self.mappings.entry(key_seq).or_insert(cmd_seq);
            });

        self.mappings
            .iter()
            .filter_map(|(key_seq, command_seq)| command_seq.commands.is_empty().then_some(key_seq))
            .cloned()
            .collect::<Vec<KeySequence>>()
            .into_iter()
            .for_each(|key| {
                self.mappings.shift_remove(&key);
            });

        Ok(())
    }
}

fn generate_default_input_commands() -> IndexMap<KeySequence, CommandSequence> {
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
        "enter"     = ["_submit"]
        "esc"       = ["_abort"]
        "C-g"       = ["_abort"]
        "C-u"       = ["_clear"]
        "space"     = ["toggle"]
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
        "R"         = ["confirm in articles read %"]
        "0 r"       = ["confirm in articles read above"]
        "$ r"       = ["confirm in articles read below"]
        "M-r"       = ["cmd read"]
        "u"         = ["unread"]
        "U"         = ["confirm in articles unread %"]
        "0 u"       = ["confirm in articles unread above"]
        "$ u"       = ["confirm in articles unread below"]
        "M-u"       = ["cmd unread"]
        "m"         = ["mark"]
        "M"         = ["confirm in articles mark %"]
        "0 m"       = ["confirm in articles mark above"]
        "$ m"       = ["confirm in articles mark below"]
        "M-m"       = ["cmd mark"]
        "v"         = ["unmark"]
        "V"         = ["confirm in articles unmark %"]
        "0 v"       = ["confirm in articles unmark above"]
        "$ v"       = ["confirm in articles unmark below"]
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
        "0 f"       = ["flag above"]
        "$ f"       = ["flag below"]
        "F"         = ["flag all"]
        "M-f"       = ["cmd flag"]
        "d"         = ["unflag", "in articles move down"]
        "0 d"       = ["unflag above"]
        "$ d"       = ["unflag below"]
        "D"         = ["unflag all"]
        "M-d"       = ["cmd unflag"]
        "i"         = ["flaginvert", "in articles move down"]
        "0 i"       = ["flaginvert above"]
        "$ i"       = ["flaginvert below"]
        "I"         = ["flaginvert all"]
        "M-i"       = ["cmd flaginvert"]

        "1"         = ["show all"]
        "2"         = ["show unread"]
        "3"         = ["show marked"]
        "z"         = ["zen"]
        "/"         = ["_search"]
        "n"         = ["search next"]
        "N"         = ["search prev"]
        "="         = ["cmd filter by"]
        "+ r"       = ["filter clear"]
        "+ +"       = ["filter apply"]
        "\\"        = ["cmd sort by"]
        "| |"       = ["sort reverse"]
        "| r"       = ["sort clear"]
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
        "S"         = ["cmd share"]
        "e"         = ["open enclosure"]
        "E"         = ["cmd open enclosure"]
        "?"         = ["helpinput"]

    ]
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            scroll_amount: 10,
            timeout_millis: 5000,
            mappings: generate_default_input_commands(),
        }
    }
}

impl InputConfig {
    pub fn match_single_key(&self, key: &Key) -> Option<&CommandSequence> {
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
            format!("{:#?}", config_from_toml.input_config.mappings),
            format!("{:#?}", default_config.mappings),
        );
    }
}
