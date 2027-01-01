use std::{
    fmt::{Debug, Display},
    hash::Hash,
    ops::Deref,
    str::FromStr,
};

use logos::Logos;
use serde::Deserialize;

#[derive(thiserror::Error, Debug)]
pub enum ModifiedInputParseError {
    #[error("empty key")]
    Empty,

    #[error("invalid key: {0}")]
    InvalidModifier(String),

    #[error("multiple modifiers are not allowed")]
    MultipleModifiers,

    #[error("invalid input: {0}")]
    InvalidInputKey(String),

    #[error("input key expected")]
    InputKeyExpected,
}

#[derive(PartialEq, Eq, Debug, Copy, Clone, Hash)]
pub enum ModifiedInput<T>
where
    T: Debug + PartialEq + Eq + Clone + Copy + Hash,
{
    Ctrl(T),
    Shift(T),
    Alt(T),
    Just(T),
}

impl<T> Display for ModifiedInput<T>
where
    T: Debug + PartialEq + Eq + Clone + Copy + Hash + Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ctrl(key) => write!(f, "C-{key}"),
            Self::Alt(key) => write!(f, "M-{key}"),
            Self::Shift(key) => write!(f, "S-{key}"),
            Self::Just(key) => write!(f, "{key}"),
        }
    }
}

#[derive(logos::Logos)]
enum ModifiedInputToken {
    #[token("C-")]
    Ctrl,

    #[token("M-")]
    Alt,

    #[token("S-")]
    Shift,

    #[regex(r#"[^ \t\n\f-]+|-"#)]
    Just,
}

impl<T> FromStr for ModifiedInput<T>
where
    T: Debug + PartialEq + Eq + Clone + Copy + Hash + FromStr<Err = ModifiedInputParseError>,
{
    type Err = ModifiedInputParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim(); // remove leading/trailing whitespaces
        let mut lexer = ModifiedInputToken::lexer(s);

        let token = lexer
            .next()
            .ok_or(ModifiedInputParseError::Empty)?
            .map_err(|_| ModifiedInputParseError::InvalidModifier(lexer.slice().to_owned()))?;

        let modifier_fn: fn(T) -> ModifiedInput<_> = match token {
            ModifiedInputToken::Just => ModifiedInput::Just,
            ModifiedInputToken::Ctrl => ModifiedInput::Ctrl,
            ModifiedInputToken::Alt => ModifiedInput::Alt,
            ModifiedInputToken::Shift => ModifiedInput::Shift,
        };

        if !matches!(token, ModifiedInputToken::Just) {
            let _ = lexer
                .next()
                .ok_or(ModifiedInputParseError::InputKeyExpected)?
                .map_err(|_| ModifiedInputParseError::InputKeyExpected)?;
        }

        if !lexer.remainder().is_empty() {
            return Err(ModifiedInputParseError::InvalidInputKey(format!(
                "invalid trailing characters in `{s}`: `{}`",
                lexer.remainder()
            )));
        }

        Ok(modifier_fn(T::from_str(lexer.slice())?))
    }
}

impl<T> Deref for ModifiedInput<T>
where
    T: Debug + PartialEq + Eq + Clone + Copy + Hash + FromStr<Err = ModifiedInputParseError>,
{
    type Target = T;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Ctrl(code) => code,
            Self::Alt(code) => code,
            Self::Just(code) => code,
            Self::Shift(code) => code,
        }
    }
}

impl<'de, T> Deserialize<'de> for ModifiedInput<T>
where
    T: Debug + PartialEq + Eq + Clone + Copy + Hash + FromStr<Err = ModifiedInputParseError>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        ModifiedInput::from_str(&s).map_err(serde::de::Error::custom)
    }
}
