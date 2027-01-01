use std::{fmt::Display, ops::Deref, str::FromStr};

use crate::{input::modifier::ModifiedInputParseError, prelude::*};

use logos::Logos;
use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
pub struct MouseKeyCode(MouseEventKind);

impl Deref for MouseKeyCode {
    type Target = ratatui::crossterm::event::MouseEventKind;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<MouseEventKind> for MouseKeyCode {
    fn from(value: MouseEventKind) -> Self {
        MouseKeyCode(value)
    }
}

impl TryFrom<MouseEvent> for MouseInput {
    type Error = color_eyre::Report;

    fn try_from(mouse_event: MouseEvent) -> Result<Self, Self::Error> {
        let modifiers = mouse_event.modifiers;

        Ok(match modifiers {
            KeyModifiers::ALT => MouseInput::Alt(mouse_event.kind.into()),
            KeyModifiers::CONTROL => MouseInput::Ctrl(mouse_event.kind.into()),
            KeyModifiers::SHIFT => MouseInput::Shift(mouse_event.kind.into()),
            KeyModifiers::NONE => MouseInput::Just(mouse_event.kind.into()),
            _ => {
                return Err(color_eyre::eyre::eyre!(
                    "multiple modifiers are not supported"
                ));
            }
        })
    }
}

pub type MouseInput = ModifiedInput<MouseKeyCode>;

#[derive(logos::Logos)]
enum MouseKeyCodeToken {
    #[token("left")]
    ButtonLeft,

    #[token("right")]
    ButtonRight,

    #[token("middle")]
    ButtonMiddle,

    #[token("up")]
    #[token("scroll_up")]
    ScrollUp,

    #[token("down")]
    #[token("scroll_down")]
    ScrollDown,

    #[token("scroll_left")]
    ScrollLeft,

    #[token("scroll_right")]
    ScrollRight,
}

impl FromStr for MouseKeyCode {
    type Err = ModifiedInputParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim(); // remove leading/trailing whitespaces
        let mut lexer = MouseKeyCodeToken::lexer(s);

        let token = lexer
            .next()
            .ok_or(ModifiedInputParseError::InputKeyExpected)?
            .map_err(|_| {
                ModifiedInputParseError::InvalidInputKey(format!(
                    "invalid mouse input key: {}",
                    lexer.slice()
                ))
            })?;

        if !lexer.remainder().is_empty() {
            return Err(ModifiedInputParseError::InvalidInputKey(format!(
                "invalid trailing characters in `{s}``: `{}`",
                lexer.remainder()
            )));
        }

        use MouseEventKind as K;
        use MouseKeyCodeToken as T;
        Ok(match token {
            T::ButtonLeft => K::Down(MouseButton::Left),
            T::ButtonRight => K::Down(MouseButton::Right),
            T::ButtonMiddle => K::Down(MouseButton::Middle),
            T::ScrollDown => K::ScrollDown,
            T::ScrollUp => K::ScrollUp,
            T::ScrollLeft => K::ScrollLeft,
            T::ScrollRight => K::ScrollRight,
        }
        .into())
    }
}

impl Display for MouseKeyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use MouseEventKind as K;
        let s = match self.0 {
            K::Down(MouseButton::Left) => "left",
            K::Down(MouseButton::Right) => "right",
            K::Down(MouseButton::Middle) => "middle",
            K::ScrollDown => "scroll_down",
            K::ScrollUp => "scroll_up",
            K::ScrollLeft => "scroll_left",
            K::ScrollRight => "scroll_right",
            _ => "unknown mouse key code",
        };

        write!(f, "{}", s)
    }
}

impl MouseKeyCode {
    pub fn is_scroll_event(&self) -> bool {
        matches!(
            &**self,
            MouseEventKind::ScrollDown
                | MouseEventKind::ScrollUp
                | MouseEventKind::ScrollLeft
                | MouseEventKind::ScrollRight
        )
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::input::{modifier::ModifiedInputParseError, mouse::MouseInput};

    #[test]
    fn mouse_input_from_str() {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct MouseInputParseTest<'a> {
            input: &'a str,
            result: Result<MouseInput, ModifiedInputParseError>,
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
            "up up",
            "C -up",
            "C- up",
            "C - up",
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
