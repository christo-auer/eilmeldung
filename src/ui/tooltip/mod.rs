use ratatui::text::Line;
use tokio::sync::mpsc::UnboundedSender;

use crate::prelude::*;

pub mod prelude {
    pub use super::{Tooltip, TooltipFlavor, tooltip};
}

#[derive(Copy, Clone, Debug)]
pub enum TooltipFlavor {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct Tooltip<'a> {
    pub contents: Line<'a>,
    pub flavor: TooltipFlavor,
}

impl<'a> Tooltip<'a> {
    pub fn new(contents: Line<'a>, flavor: TooltipFlavor) -> Self {
        Self { contents, flavor }
    }

    pub fn from_str(content: &str, flavor: TooltipFlavor) -> Self {
        Self {
            contents: Line::from(content.to_string()),
            flavor,
        }
    }

    pub fn to_line(&self, config: &Config) -> Line<'a> {
        let style = match self.flavor {
            TooltipFlavor::Info => config.theme.tooltip_info(),
            TooltipFlavor::Warning => config.theme.tooltip_warning(),
            TooltipFlavor::Error => config.theme.tooltip_error(),
        };

        let icon = match self.flavor {
            TooltipFlavor::Info => config.icon_set.info_icon(),
            TooltipFlavor::Warning => config.icon_set.warning_icon(),
            TooltipFlavor::Error => config.icon_set.error_icon(),
        };

        let mut contents = self.contents.clone();

        contents.spans.insert(0, Span::from(format!("{icon} ")));
        contents.style(style)
    }
}

pub fn tooltip<'a, T: Into<&'a str>>(
    message_sender: &UnboundedSender<Message>,
    content: T,
    flavor: TooltipFlavor,
) -> color_eyre::Result<()> {
    let content: &str = content.into();
    message_sender.send(Message::Event(Event::Tooltip(Tooltip::from_str(
        content, flavor,
    ))))?;

    match flavor {
        TooltipFlavor::Warning => log::warn!("{}", content,),
        TooltipFlavor::Error => log::error!("{}", content,),
        _ => {}
    }

    Ok(())
}
