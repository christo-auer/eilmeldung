use indexmap::IndexMap;

use crate::prelude::*;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct InputConfig {
    pub scroll_amount: usize,
    pub timeout_millis: u64,

    pub mappings: IndexMap<KeySequence, CommandSequence>,
    pub feeds_mappings: IndexMap<KeySequence, CommandSequence>,
    pub articles_mappings: IndexMap<KeySequence, CommandSequence>,
    pub content_mappings: IndexMap<KeySequence, CommandSequence>,

    pub input_prompt_mappings: IndexMap<KeyboardInput, InputPromptAction>,
}

impl InputConfig {
    fn match_single_key(&self, key: &KeyboardInput) -> Option<&CommandSequence> {
        self.mappings.get(&KeySequence { keys: vec![*key] })
    }

    pub fn match_single_key_to_single_command(&self, key: &KeyboardInput) -> Option<&Command> {
        self.match_single_key(key).and_then(|command_sequence| {
            let first = command_sequence.commands.first();
            first.filter(|_| command_sequence.commands.len() == 1)
        })
    }

    pub(crate) fn on_after_load(&mut self) -> color_eyre::Result<()> {
        self.mappings
            .retain(|_, command_sequence| !command_sequence.commands.is_empty());
        self.feeds_mappings
            .retain(|_, command_sequence| !command_sequence.commands.is_empty());
        self.articles_mappings
            .retain(|_, command_sequence| !command_sequence.commands.is_empty());
        self.content_mappings
            .retain(|_, command_sequence| !command_sequence.commands.is_empty());
        Ok(())
    }
}
