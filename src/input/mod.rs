mod input_prompt_action;
mod key;
mod mouse;

pub mod prelude {
    pub use super::input_prompt_action::InputPromptAction;
    pub use super::key::{Key, KeySequence};
    pub use super::mouse::MouseInput;
    pub use super::{InputCommandGenerator, input_reader};
    pub use super::{TermEventForwarding, TermEventHandler};
}

use crate::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use indexmap::IndexMap;
use log::{info, trace};
use ratatui::crossterm::event::{self};
use ratatui::text::{Line, Span, Text};
use ratatui_image::picker::Picker;
use throbber_widgets_tui::{Throbber, ThrobberState, VERTICAL_BLOCK};
use tokio::sync::mpsc::UnboundedSender;

use ratatui::crossterm::event::Event as TermEvent;

pub trait TermEventHandler {
    async fn process_term_event(
        &mut self,
        event: &TermEvent,
    ) -> color_eyre::Result<TermEventForwarding>;
}

#[derive(Debug)]
pub enum TermEventForwarding {
    PassOn,
    Consumed,
}

impl TermEventForwarding {
    pub async fn pass_to(
        self,
        event: &TermEvent,
        next_handler: &mut impl TermEventHandler,
    ) -> color_eyre::Result<TermEventForwarding> {
        if matches!(self, TermEventForwarding::PassOn) {
            Ok(next_handler.process_term_event(event).await?)
        } else {
            Ok(TermEventForwarding::Consumed)
        }
    }
}

struct Mapping {
    keys: KeySequence,
    panel: Option<Panel>,
    commands: CommandSequence,
}

pub struct InputCommandGenerator {
    config: Arc<Config>,
    message_sender: UnboundedSender<Message>,
    key_sequence: KeySequence,
    last_input_instant: Instant,
    input_mappings: Vec<Mapping>,
    panel: Panel,
}

impl TermEventHandler for InputCommandGenerator {
    async fn process_term_event(
        &mut self,
        event: &TermEvent,
    ) -> color_eyre::Result<TermEventForwarding> {
        match event {
            TermEvent::Key(key_event) if key_event.is_press() => {
                self.process_key_event(Some((*key_event).into()))?;
                Ok(TermEventForwarding::Consumed)
            }
            _ => Ok(TermEventForwarding::PassOn),
        }
    }
}

impl MessageReceiver for InputCommandGenerator {
    async fn process_message(&mut self, message: &Message) -> color_eyre::Result<()> {
        match message {
            Message::Event(Event::ApplicationStateChanged(new_state)) => {
                self.panel = (*new_state).into();
                self.update_key_mapping();
                Ok(())
            }
            Message::Command(Command::Help(HelpArg::Input)) => self.show_help_input(),
            Message::Event(Event::Tick) => self.process_key_event(None),
            Message::Event(Event::ConfigReloaded(config)) => {
                self.config = Arc::clone(config);
                self.update_key_mapping();
                Ok(())
            }

            _ => Ok(()),
        }
    }
}

pub fn input_reader(
    message_sender: UnboundedSender<Message>,
    input_event_sender: UnboundedSender<TermEvent>,
) -> color_eyre::Result<()> {
    info!("starting input reader loop");

    // obtain the initial picker and distribute it
    if let Ok(picker) = Picker::from_query_stdio() {
        message_sender.send(Message::Event(Event::ImageProtocolPickerUpdated(picker)))?;
        // for initial drawing a simple redraw suffices
        message_sender.send(Message::Command(Command::Redraw))?;
    }

    loop {
        if !event::poll(Duration::from_millis(100))? {
            if input_event_sender.is_closed() {
                return Ok(());
            }
            continue;
        }
        let event = event::read()?;

        // we have to handle this here as otherwise, input handling hangs
        if let TermEvent::Resize(width, height) = event {
            message_sender.send(Message::Event(Event::Resized(width, height)))?;
            if let Ok(picker) = Picker::from_query_stdio() {
                message_sender.send(Message::Event(Event::ImageProtocolPickerUpdated(picker)))?;
                message_sender.send(Message::Command(Command::Clear))?;
            }
        }

        input_event_sender.send(event)?;
    }
}

impl InputCommandGenerator {
    pub fn new(config: Arc<Config>, message_sender: UnboundedSender<Message>) -> Self {
        Self {
            config,
            message_sender,
            key_sequence: KeySequence::default(),
            last_input_instant: Instant::now(),
            input_mappings: Default::default(),
            panel: Panel::FeedList,
        }
    }

    fn generate_input_help(
        &self,
        key_sequence: Option<&KeySequence>,
        mapping: &[&Mapping],
        timeout_ratio: f32,
    ) -> color_eyre::Result<()> {
        if let Some(key_sequence) = key_sequence
            && key_sequence.keys.is_empty()
        {
            return Ok(());
        }

        let key_seq_len = key_sequence.map(|ks| ks.keys.len()).unwrap_or(0);

        let max_key_length = mapping
            .iter()
            .map(|Mapping { keys, .. }| keys.to_string().len().saturating_sub(key_seq_len))
            .max()
            .unwrap_or_default();

        let lines = Text::from(
            mapping
                .iter()
                .map(
                    |Mapping {
                         keys,
                         commands,
                         panel,
                     }| {
                        let mut keys_reduced = keys.keys.clone();

                        keys_reduced.drain(0..key_seq_len);

                        let key_entry = if keys_reduced.is_empty() {
                            let throbber_set = VERTICAL_BLOCK;
                            let len = throbber_set.symbols.len();
                            let throbber = Throbber::default()
                                .throbber_style(self.config.theme.header())
                                .throbber_set(throbber_set)
                                .use_type(throbber_widgets_tui::WhichUse::Spin);
                            let mut throbber_state = ThrobberState::default();
                            throbber_state.calc_step(len as i8);
                            throbber_state
                                .calc_step(-((len as f32 * timeout_ratio + 1.0).floor()) as i8);
                            throbber.to_symbol_span(&throbber_state)
                        } else {
                            let keys = KeySequence { keys: keys_reduced }.to_string();
                            Span::styled(keys, self.config.theme.header())
                        };

                        let panel = Span::styled(
                            panel
                                .as_ref()
                                .map(|panel| format!("({panel}) "))
                                .unwrap_or_default(),
                            self.config.theme.inactive(),
                        );

                        let filler = Span::styled(
                            " ".repeat(max_key_length.saturating_sub(key_entry.width()) + 1),
                            self.config.theme.header(),
                        );

                        Line::from(vec![
                            key_entry,
                            filler,
                            panel,
                            Span::styled(commands.to_string(), self.config.theme.paragraph()),
                        ])
                    },
                )
                .collect::<Vec<Line<'_>>>(),
        );

        match key_sequence {
            Some(key_sequence) => {
                self.message_sender
                    .send(Message::Event(Event::Popup(PopupEvent::ShowHelp(
                        HelpPopupOptions {
                            title: format!("Input: {}", key_sequence),
                            modal: false,
                            search: false,
                        },
                        lines,
                    ))))?
            }
            None => {
                self.message_sender
                    .send(Message::Event(Event::Popup(PopupEvent::ShowHelp(
                        HelpPopupOptions {
                            title: "Input Mappings".to_owned(),
                            modal: true,
                            search: true,
                        },
                        lines,
                    ))))?
            }
        }

        Ok(())
    }

    fn process_key_event(&mut self, key: Option<Key>) -> color_eyre::Result<()> {
        let mut aborted = false;
        let mut submit = false;
        let now = Instant::now();

        let command = key
            .as_ref()
            .and_then(|key| self.config.input_config.input_prompt_mappings.get(key));

        match command {
            Some(InputPromptAction::Abort) => {
                aborted = true;
                self.last_input_instant = now;
            }
            Some(InputPromptAction::Submit) => {
                submit = true;
                self.last_input_instant = now;
            }
            _ => {
                if let Some(key) = key {
                    self.last_input_instant = now;
                    self.key_sequence.keys.push(key);
                    trace!("current key_sequence: {:?}", self.key_sequence);
                }
            }
        }

        let duration = now.duration_since(self.last_input_instant);
        let timeout = duration > Duration::from_millis(self.config.input_config.timeout_millis);
        let timeout_ratio =
            duration.as_millis() as f32 / self.config.input_config.timeout_millis as f32;

        // get key sequences which have a matching prefix
        let mut prefix_matches = self
            .input_mappings
            .iter()
            .filter(|Mapping { keys, .. }| self.key_sequence.is_prefix_of(keys))
            .collect::<Vec<_>>();

        prefix_matches.sort_by_key(|Mapping { keys, .. }| keys.keys.len());

        if key.is_none() && !timeout && !self.key_sequence.keys.is_empty() {
            self.generate_input_help(Some(&self.key_sequence), &prefix_matches, timeout_ratio)?;
            return Ok(());
        }

        if let Some(command_sequence) =
            self.input_mappings
                .iter()
                .find_map(|Mapping { keys, commands, .. }| {
                    // find a direct match
                    (keys == &self.key_sequence).then_some(commands)
                })
            && (prefix_matches.len() == 1 || timeout || submit)
        {
            if command_sequence.commands.len() > 1 {
                // create a batch of commands
                self.message_sender
                    .send(Message::Batch(command_sequence.commands.to_vec()))?;
            } else if command_sequence.commands.len() == 1 {
                // send single command
                self.message_sender.send(Message::Command(
                    command_sequence
                        .commands
                        .first()
                        .unwrap_or(&Command::NoOperation)
                        .to_owned(),
                ))?;
            }
            self.key_sequence.keys.clear();
            self.message_sender
                .send(Message::Event(Event::Popup(PopupEvent::HideHelp)))?;
        } else if !self.key_sequence.keys.is_empty()
            && (aborted || timeout || prefix_matches.is_empty())
        {
            let tooltip = if aborted {
                Tooltip::from_str("Aborted", TooltipFlavor::Info)
            } else {
                Tooltip::from_str(
                    format!("Unknown key sequence: {}", self.key_sequence).as_str(),
                    TooltipFlavor::Warning,
                )
            };

            self.message_sender
                .send(Message::Event(Event::Popup(PopupEvent::HideHelp)))?;

            self.key_sequence.keys.clear();

            self.message_sender
                .send(Message::Event(Event::Tooltip(tooltip)))?;
        }

        self.generate_input_help(Some(&self.key_sequence), &prefix_matches, timeout_ratio)?;

        Ok(())
    }

    fn update_key_mapping(&mut self) {
        let panel_mappings = match self.panel {
            Panel::FeedList => &self.config.input_config.feeds_mappings,
            Panel::ArticleList => &self.config.input_config.articles_mappings,
            Panel::ArticleContent => &self.config.input_config.content_mappings,
        };

        let mut mappings = self
            .config
            .input_config
            .mappings
            .iter()
            .map(|(keys, commands)| (keys.to_owned(), (None, commands.to_owned())))
            .collect::<HashMap<KeySequence, (Option<Panel>, CommandSequence)>>();

        for (key_sequence, command_sequence) in panel_mappings {
            mappings.insert(
                key_sequence.clone(),
                (Some(self.panel), command_sequence.clone()),
            );
        }

        self.input_mappings = mappings
            .into_iter()
            .map(|(keys, (panel, commands))| Mapping {
                keys,
                panel,
                commands,
            })
            .collect();
    }

    fn collect_panel_mappings(
        target: &mut Vec<Mapping>,
        source: &IndexMap<KeySequence, CommandSequence>,
        panel: Option<Panel>,
    ) {
        for (keys, commands) in source.iter() {
            target.push(Mapping {
                keys: keys.to_owned(),
                panel,
                commands: commands.to_owned(),
            });
        }
    }

    fn show_help_input(&self) -> Result<(), color_eyre::eyre::Error> {
        let mut mappings = vec![];

        Self::collect_panel_mappings(&mut mappings, &self.config.input_config.mappings, None);

        Self::collect_panel_mappings(
            &mut mappings,
            &self.config.input_config.feeds_mappings,
            Some(Panel::FeedList),
        );

        Self::collect_panel_mappings(
            &mut mappings,
            &self.config.input_config.articles_mappings,
            Some(Panel::ArticleList),
        );

        Self::collect_panel_mappings(
            &mut mappings,
            &self.config.input_config.content_mappings,
            Some(Panel::ArticleContent),
        );

        self.generate_input_help(
            None,
            mappings.iter().collect::<Vec<&Mapping>>().as_slice(),
            0f32,
        )
    }
}
