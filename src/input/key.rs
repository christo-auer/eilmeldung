use std::{fmt::Display, ops::Deref, str::FromStr};

use crate::{input::modifier::ModifiedInputParseError, prelude::*};

use logos::Logos;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
pub struct KeyboardKeyCode(ratatui::crossterm::event::KeyCode);

impl Deref for KeyboardKeyCode {
    type Target = ratatui::crossterm::event::KeyCode;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<ratatui::crossterm::event::KeyCode> for KeyboardKeyCode {
    fn from(value: ratatui::crossterm::event::KeyCode) -> Self {
        KeyboardKeyCode(value)
    }
}

pub type KeyboardInput = ModifiedInput<KeyboardKeyCode>;

impl FromStr for KeyboardKeyCode {
    type Err = ModifiedInputParseError;
    fn from_str(s: &str) -> Result<KeyboardKeyCode, Self::Err> {
        let s = s.trim(); // remove leading/trailing whitespaces
        let mut lexer = KeyboardKeyCodeToken::lexer(s);

        let token = lexer
            .next()
            .ok_or(ModifiedInputParseError::InputKeyExpected)?
            .map_err(|_| {
                ModifiedInputParseError::InvalidInputKey(format!("invalid key: {}", lexer.slice()))
            })?;

        use KeyboardKeyCodeToken as T;
        use ratatui::crossterm::event::KeyCode as C;

        let key = match token {
            T::Enter => C::Enter,
            T::Space => C::Char(' '),
            T::Tab => C::Tab,
            T::BackTab => C::BackTab,
            T::Backspace => C::Backspace,
            T::Esc => C::Esc,
            T::Left => C::Left,
            T::Right => C::Right,
            T::Up => C::Up,
            T::Down => C::Down,
            T::Insert => C::Insert,
            T::Delete => C::Delete,
            T::Home => C::Home,
            T::End => C::End,
            T::PageUp => C::PageUp,
            T::PageDown => C::PageDown,
            T::F1 => C::F(1),
            T::F2 => C::F(2),
            T::F3 => C::F(3),
            T::F4 => C::F(4),
            T::F5 => C::F(5),
            T::F6 => C::F(6),
            T::F7 => C::F(7),
            T::F8 => C::F(8),
            T::F9 => C::F(9),
            T::F10 => C::F(10),
            T::F11 => C::F(11),
            T::F12 => C::F(12),
            T::Char => C::Char(lexer.slice().chars().nth(0).ok_or(
                ModifiedInputParseError::InvalidInputKey(format!("invalid key: {}", lexer.slice())),
            )?),
        }
        .into();

        if !lexer.remainder().is_empty() {
            return Err(ModifiedInputParseError::InvalidInputKey(format!(
                "invalid trailing character for key `{key}` in `{s}`: `{}`",
                lexer.remainder()
            )));
        }

        Ok(key)
    }
}

#[derive(logos::Logos)]
enum KeyboardKeyCodeToken {
    #[token("enter")]
    Enter,

    #[token("space")]
    Space,

    #[token("tab")]
    Tab,

    #[token("backtab")]
    BackTab,

    #[token("backspace")]
    Backspace,

    #[token("esc")]
    Esc,

    #[token("left")]
    Left,

    #[token("right")]
    Right,

    #[token("up")]
    Up,

    #[token("down")]
    Down,

    #[token("insert")]
    Insert,

    #[token("delete")]
    Delete,

    #[token("home")]
    Home,

    #[token("end")]
    End,

    #[token("page_up")]
    PageUp,

    #[token("page_down")]
    PageDown,

    #[token("f1")]
    F1,

    #[token("f2")]
    F2,

    #[token("f3")]
    F3,

    #[token("f4")]
    F4,

    #[token("f5")]
    F5,

    #[token("f6")]
    F6,

    #[token("f7")]
    F7,

    #[token("f8")]
    F8,

    #[token("f9")]
    F9,

    #[token("f10")]
    F10,

    #[token("f11")]
    F11,

    #[token("f12")]
    F12,

    #[regex(r#"\S"#)]
    Char,
}

impl Display for KeyboardKeyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ratatui::crossterm::event::KeyCode as C;
        let s = match self.0 {
            C::Char(' ') => "space",
            C::Char(char) => &char.to_string(),
            C::Enter => "enter",
            C::Tab => "tab",
            C::BackTab => "backtab",
            C::Backspace => "backspace",
            C::Esc => "esc",

            C::Left => "left",
            C::Right => "right",
            C::Up => "up",
            C::Down => "down",

            C::Insert => "insert",
            C::Delete => "delete",
            C::Home => "home",
            C::End => "end",
            C::PageUp => "page_up",
            C::PageDown => "page_down",

            C::F(1) => "f1",
            C::F(2) => "f2",
            C::F(3) => "f3",
            C::F(4) => "f4",
            C::F(5) => "f5",
            C::F(6) => "f6",
            C::F(7) => "f7",
            C::F(8) => "f8",
            C::F(9) => "f9",
            C::F(10) => "f10",
            C::F(11) => "f11",
            C::F(12) => "f12",

            _ => "unknown keycode",
        };
        write!(f, "{s}",)
    }
}

impl TryFrom<KeyEvent> for KeyboardInput {
    type Error = color_eyre::Report;

    fn try_from(key_event: KeyEvent) -> Result<KeyboardInput, Self::Error> {
        let modifiers = key_event.modifiers;
        // modifiers &= !KeyModifiers::SHIFT; // remove SHIFT bit

        Ok(match modifiers {
            KeyModifiers::ALT => KeyboardInput::Alt(key_event.code.into()),
            KeyModifiers::CONTROL => KeyboardInput::Ctrl(key_event.code.into()),
            KeyModifiers::SHIFT => match key_event.code {
                // shift is already part of these key codes: `A` is shift + `a` and
                // crossterm reports shift + tab as `BackTab` *with* the shift modifier
                code @ (KeyCode::Char(_) | KeyCode::BackTab) => KeyboardInput::Just(code.into()),
                code => KeyboardInput::Shift(code.into()),
            },
            KeyModifiers::NONE => KeyboardInput::Just(key_event.code.into()),
            _ => {
                return Err(color_eyre::eyre::eyre!(
                    "multiple modifiers are not supported"
                ));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyboardInput {
        KeyboardInput::try_from(KeyEvent::new(code, modifiers)).unwrap()
    }

    #[test]
    fn shift_tab_matches_backtab_mapping() {
        // this is how crossterm reports shift + tab
        let shift_tab = key(KeyCode::BackTab, KeyModifiers::SHIFT);

        assert_eq!(shift_tab, KeyboardInput::Just(KeyCode::BackTab.into()));
        assert_eq!(shift_tab, KeyboardInput::from_str("backtab").unwrap());
    }

    #[test]
    fn shifted_chars_have_no_shift_modifier() {
        assert_eq!(
            key(KeyCode::Char('A'), KeyModifiers::SHIFT),
            KeyboardInput::Just(KeyCode::Char('A').into())
        );
    }

    #[test]
    fn other_shifted_keys_keep_shift_modifier() {
        assert_eq!(
            key(KeyCode::F(1), KeyModifiers::SHIFT),
            KeyboardInput::from_str("S-f1").unwrap()
        );
        assert_eq!(
            key(KeyCode::Down, KeyModifiers::SHIFT),
            KeyboardInput::Shift(KeyCode::Down.into())
        );
    }

    #[test]
    fn key_from_str() {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct KeyParseTest<'a> {
            input: &'a str,
            result: Result<KeyboardInput, ModifiedInputParseError>,
        }
        let parse_results = [
            "C-j", "M-K", "X-L", "S-h", "C- j", "C - j", "C -j", "backtab", "backbat", "tab", "a ",
            "unknown", " ", "\t esc", "\t", " t", "🦀", "🇩🇪", 
        ]
        .into_iter()
        .map(|input| KeyParseTest {
            input,
            result: KeyboardInput::from_str(input),
        })
        .collect::<Vec<_>>();
        insta::assert_debug_snapshot!(parse_results);
    }
}
