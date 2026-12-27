use std::sync::Arc;

use ratatui::{
    crossterm::event::{Event as TermEvent, KeyCode},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Padding, Widget},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::prelude::*;

#[derive(getset::CopyGetters)]
pub struct CommandConfirm {
    config: Arc<Config>,
    message_sender: UnboundedSender<Message>,

    command_to_confirm: Option<Command>,
}

impl CommandConfirm {
    pub fn new(config: Arc<Config>, message_sender: UnboundedSender<Message>) -> Self {
        Self {
            config,
            message_sender,
            command_to_confirm: None,
        }
    }

    pub fn is_active(&self) -> bool {
        self.command_to_confirm.is_some()
    }
}

impl Widget for &CommandConfirm {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(if self.is_active() {
                self.config.theme.border_focused()
            } else {
                self.config.theme.border()
            })
            .padding(Padding::horizontal(1))
            .border_type(BorderType::Thick);

        let inner = block.inner(area);

        if let Some(command) = self.command_to_confirm.as_ref() {
            let prompt = Line::from(vec![
                Span::from(format!(" {command}? ")).style(self.config.theme.paragraph()),
                Span::from("(y/n)").style(self.config.theme.header()),
            ]);
            prompt.render(inner, buf);
        }
        block.render(area, buf);
    }
}

impl MessageReceiver for CommandConfirm {
    async fn process_message(&mut self, message: &Message) -> color_eyre::Result<()> {
        let mut needs_redraw = false;
        if let Message::Command(Command::CommandConfirm(command)) = message {
            self.command_to_confirm = Some(command.as_ref().clone());
            needs_redraw = true;
        }

        if let Message::Event(Event::ConfigReloaded(config)) = message {
            self.config = Arc::clone(config);
        }

        if needs_redraw {
            self.message_sender
                .send(Message::Command(Command::Redraw))?;
        }

        Ok(())
    }
}

impl TermEventHandler for CommandConfirm {
    async fn process_term_event(
        &mut self,
        event: &TermEvent,
    ) -> color_eyre::Result<TermEventForwarding> {
        if let TermEvent::Key(key_event) = event
            && self.is_active()
        {
            match key_event.code {
                KeyCode::Char('y') => {
                    if let Some(command) = self.command_to_confirm.take() {
                        self.message_sender.send(Message::Command(command))?;
                    }
                }

                KeyCode::Char('n') | KeyCode::Esc if self.is_active() => {
                    self.command_to_confirm = None;
                }

                _ => {}
            }
            self.message_sender
                .send(Message::Command(Command::Redraw))?;
            return Ok(TermEventForwarding::Consumed);
        }

        Ok(TermEventForwarding::PassOn)
    }
}
