use indexmap::IndexMap;
use ratatui::crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
};

use crate::{config::toml_mappings, prelude::*};

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(default)]
pub struct MouseConfig {
    pub enable: bool,
    pub content_resize: bool,
    pub toggle_tree_on_click: bool,
    pub scroll_debounce_millis: u64,
    feeds_mappings: IndexMap<MouseInput, CommandSequence>,
    articles_mappings: IndexMap<MouseInput, CommandSequence>,
    content_mappings: IndexMap<MouseInput, CommandSequence>,
}

impl MouseConfig {
    pub fn get_mapping(&self, mouse_input: MouseInput, panel: Panel) -> Option<&CommandSequence> {
        match panel {
            Panel::FeedList => &self.feeds_mappings,
            Panel::ArticleList => &self.articles_mappings,
            Panel::ArticleContent => &self.content_mappings,
        }
        .get(&mouse_input)
    }

    pub fn on_after_load(&mut self) -> color_eyre::Result<()> {
        let default = Self::default();
        Self::prepare_mapping(default.feeds_mappings, &mut self.feeds_mappings);
        Self::prepare_mapping(default.articles_mappings, &mut self.articles_mappings);
        Self::prepare_mapping(default.content_mappings, &mut self.content_mappings);

        if let Err(error) = if self.enable {
            log::info!("Enabling mouse capture");
            execute!(std::io::stdout(), EnableMouseCapture)
        } else {
            log::info!("Disabling mouse capture");
            execute!(std::io::stdout(), DisableMouseCapture)
        } {
            log::error!("{error}");
        }

        Ok(())
    }

    fn prepare_mapping(
        default: IndexMap<MouseInput, CommandSequence>,
        to: &mut IndexMap<MouseInput, CommandSequence>,
    ) {
        default.into_iter().for_each(|(key_seq, cmd_seq)| {
            to.entry(key_seq).or_insert(cmd_seq);
        });
        to.iter()
            .filter_map(|(mouse_input, command_seq)| {
                command_seq.commands.is_empty().then_some(mouse_input)
            })
            .cloned()
            .collect::<Vec<MouseInput>>()
            .into_iter()
            .for_each(|key| {
                to.shift_remove(&key);
            });
    }
}

impl Default for MouseConfig {
    fn default() -> Self {
        MouseConfig {
            enable: true,
            content_resize: true,
            toggle_tree_on_click: true,
            scroll_debounce_millis: 0,
            feeds_mappings: toml_mappings![
                "left" = ["focus panel feeds"]
                "right" = ["confirm in feeds read current"]
                "scroll_down" = ["in feeds move down"]
                "scroll_up" = ["in feeds move up"]
            ],
            articles_mappings: toml_mappings![
                "left" = ["focus panel articles"]
                "right" = ["in articles read"]
                "middle" = ["in articles open", "in articles read"]
                "C-left" = ["in articles open", "in articles read"]
                "scroll_down" = ["in articles move down"]
                "scroll_up" = ["in articles move up"]
            ],
            content_mappings: toml_mappings![
                "left" = ["focus panel content"]
                "middle" = ["scrape"]
                "scroll_down" = ["in content move down"]
                "scroll_up" = ["in content move up"]
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::{Config, mouse::MouseConfig};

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
        let mut default_config = MouseConfig::default();

        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.mouse_config.feeds_mappings),
            ixmap_debug_string(&mut default_config.feeds_mappings),
        );
        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.mouse_config.articles_mappings),
            ixmap_debug_string(&mut default_config.articles_mappings),
        );
        pretty_assertions::assert_eq!(
            ixmap_debug_string(&mut config_from_toml.mouse_config.content_mappings),
            ixmap_debug_string(&mut default_config.content_mappings),
        );
    }
}
