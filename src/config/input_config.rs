use std::hash::Hash;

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

    pub fn on_after_load(&mut self, default: Self) -> color_eyre::Result<()> {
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
