use indexmap::IndexMap;
use ratatui::crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
};

use crate::prelude::*;

#[derive(Clone, Debug, serde::Deserialize)]
pub struct MouseConfig {
    pub enable: bool,
    pub content_resize: bool,
    pub toggle_tree_on_click: bool,
    pub scroll_debounce_millis: u64,
    pub feeds_mappings: IndexMap<MouseInput, CommandSequence>,
    pub articles_mappings: IndexMap<MouseInput, CommandSequence>,
    pub content_mappings: IndexMap<MouseInput, CommandSequence>,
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
        if let Err(error) = if self.enable {
            log::info!("Enabling mouse capture");
            execute!(std::io::stdout(), EnableMouseCapture)
        } else {
            log::info!("Disabling mouse capture");
            execute!(std::io::stdout(), DisableMouseCapture)
        } {
            log::error!("{error}");
        }

        self.feeds_mappings
            .retain(|_, command_sequence| !command_sequence.commands.is_empty());
        self.articles_mappings
            .retain(|_, command_sequence| !command_sequence.commands.is_empty());
        self.content_mappings
            .retain(|_, command_sequence| !command_sequence.commands.is_empty());

        Ok(())
    }
}
