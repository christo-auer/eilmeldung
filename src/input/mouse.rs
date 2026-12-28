use std::{fmt::Display, str::FromStr};

use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde::Deserialize;

#[derive(PartialEq, Eq, Debug, Copy, Clone, Hash, Default)]
pub enum MouseInput {
    Ctrl(MouseEventKind),
    Shift(MouseEventKind),
    Alt(MouseEventKind),
    Just(MouseEventKind),
    #[default]
    Unknown,
}

impl MouseInput {
    pub fn parse_mouse_event_kind(value: &str) -> color_eyre::Result<MouseEventKind> {
        Ok(match value {
            "left" => MouseEventKind::Down(MouseButton::Left),
            "right" => MouseEventKind::Down(MouseButton::Right),
            "middle" => MouseEventKind::Down(MouseButton::Middle),
            "scroll_up" | "up" => MouseEventKind::ScrollUp,
            "scroll_down" | "down" => MouseEventKind::ScrollDown,
            "scroll_left" => MouseEventKind::ScrollLeft,
            "scroll_right" => MouseEventKind::ScrollRight,
            _ => {
                return Err(color_eyre::eyre::eyre!(
                    "unable to parse mouse input `{value}`"
                ));
            }
        })
    }

    pub fn kind(self) -> Option<MouseEventKind> {
        use MouseInput as I;
        match self {
            I::Ctrl(kind) | I::Shift(kind) | I::Alt(kind) | I::Just(kind) => Some(kind),
            I::Unknown => None,
        }
    }

    pub fn is_scroll_event(self) -> bool {
        use MouseEventKind as K;
        if let Some(event_kind) = self.kind()
            && matches!(
                event_kind,
                K::ScrollDown | K::ScrollUp | K::ScrollLeft | K::ScrollRight
            )
        {
            return true;
        }
        false
    }
}

impl From<&str> for MouseInput {
    fn from(value: &str) -> Self {
        Self::from_str(value).unwrap_or_default()
    }
}

impl FromStr for MouseInput {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((prefix @ ("C-" | "M-" | "S-"), rest)) = s.split_at_checked(2) {
            // NOTE: kept the trim() for backwards compatibility
            let mouse_input = MouseInput::parse_mouse_event_kind(rest.trim());
            match prefix {
                "C-" => Ok(mouse_input.map(MouseInput::Ctrl)?),
                "M-" => Ok(mouse_input.map(MouseInput::Alt)?),
                "S-" => Ok(mouse_input.map(MouseInput::Shift)?),
                _ => unreachable!(),
            }
        } else {
            Self::parse_mouse_event_kind(s).map(MouseInput::Just)
        }
    }
}

fn mouse_event_kind_to_string(kind: MouseEventKind) -> Option<String> {
    use MouseEventKind as K;
    Some(
        match kind {
            K::Down(MouseButton::Left) => "left",
            K::Down(MouseButton::Right) => "right",
            K::Down(MouseButton::Middle) => "middle",
            K::ScrollDown => "scroll_down",
            K::ScrollUp => "scroll_up",
            K::ScrollLeft => "scroll_left",
            K::ScrollRight => "scroll_right",
            _ => return None,
        }
        .into(),
    )
}

impl From<MouseEvent> for MouseInput {
    fn from(value: MouseEvent) -> Self {
        match value.modifiers {
            KeyModifiers::CONTROL => MouseInput::Ctrl(value.kind),
            KeyModifiers::SHIFT => MouseInput::Shift(value.kind),
            KeyModifiers::ALT => MouseInput::Alt(value.kind),
            KeyModifiers::NONE => MouseInput::Just(value.kind),
            _ => MouseInput::Unknown,
        }
    }
}

impl Display for MouseInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use MouseInput as I;
        match *self {
            I::Ctrl(kind) => write!(
                f,
                "C-{}",
                mouse_event_kind_to_string(kind).unwrap_or("unknown input".into())
            ),
            I::Shift(kind) => write!(
                f,
                "S-{}",
                mouse_event_kind_to_string(kind).unwrap_or("unknown input".into())
            ),
            I::Alt(kind) => write!(
                f,
                "M-{}",
                mouse_event_kind_to_string(kind).unwrap_or("unknown input".into())
            ),
            I::Just(kind) => write!(
                f,
                "{}",
                mouse_event_kind_to_string(kind).unwrap_or("unknown input".into())
            ),
            I::Unknown => write!(f, "unknown mouse input"),
        }
    }
}

impl<'de> Deserialize<'de> for MouseInput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::from_str(&s).map_err(|err| serde::de::Error::custom(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::input::mouse::MouseInput;

    #[test]
    fn mouse_input_from_str() {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct MouseInputParseTest<'a> {
            input: &'a str,
            result: color_eyre::Result<MouseInput>,
        }
        let parse_results = [
            "C-up",
            "M-left",
            "X-right",
            "S-middle",
            "scroll_up",
            "down",
            "C-middle ",
            "scroll_left \t",
            "🦀",
        ]
        .into_iter()
        .map(|input| MouseInputParseTest {
            input,
            result: MouseInput::from_str(input),
        })
        .collect::<Vec<_>>();
        insta::assert_debug_snapshot!(parse_results);
    }
}
