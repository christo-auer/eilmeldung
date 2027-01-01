use std::str::FromStr;

use crate::prelude::*;

#[derive(Clone, Eq, PartialEq, Debug, Hash, Default)]
pub struct KeySequence {
    pub keys: Vec<KeyboardInput>,
}

impl std::fmt::Display for KeySequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.keys
                .iter()
                .map(std::string::ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}

impl KeySequence {
    pub fn is_prefix_of(&self, other: &KeySequence) -> bool {
        if self.keys.len() > other.keys.len() {
            return false;
        }

        other
            .keys
            .iter()
            .zip(self.keys.iter())
            .all(|(key_a, key_b)| *key_a == *key_b)
    }
}

impl FromStr for KeySequence {
    type Err = ModifiedInputParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(KeySequence {
            keys: s
                .split_whitespace()
                .map(KeyboardInput::from_str)
                .collect::<Result<Vec<KeyboardInput>, Self::Err>>()?,
        })
    }
}

impl<'de> serde::de::Deserialize<'de> for KeySequence {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        KeySequence::from_str(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_sequence_from_str() {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct KeySequenceParseTest<'a> {
            input: &'a str,
            result: Result<KeySequence, ModifiedInputParseError>,
        }
        let parse_results = [
            "- -",
            "- 0",
            "j j",
            "j ",
            "j  j",
            "j   j",
            "_ _",
            "tab",
            "-\t-",
            "a \t",
            "C - j",
            "tab  backtab \tesc",
            "  tab \t backtab \tesc",
            "tab \t backtab \tesc  ",
            "\t\ttab \t backtab \tesc ",
            "C- j M",
            "C -j M-a",
        ]
        .into_iter()
        .map(|input| KeySequenceParseTest {
            input,
            result: KeySequence::from_str(input),
        })
        .collect::<Vec<_>>();
        insta::assert_debug_snapshot!(parse_results);
    }
}
