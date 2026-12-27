use std::sync::LazyLock;

use crate::prelude::*;
use directories::*;

pub const CONFIG_FILE: &str = "config.toml";

pub static PROJECT_DIRS: LazyLock<ProjectDirs> =
    LazyLock::new(|| ProjectDirs::from("org", "christo-auer", "eilmeldung").unwrap());

pub static DEFAULT_CONFIG_TOML: &str = include_str!("../../examples/default-config.toml");

pub static DEFAULT_CONFIG: LazyLock<Config> =
    LazyLock::new(|| toml::from_str(DEFAULT_CONFIG_TOML).unwrap());
