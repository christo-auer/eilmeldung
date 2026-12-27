use std::sync::LazyLock;

use crate::prelude::*;
use directories::*;

pub const CONFIG_FILE: &str = "config.toml";

pub static PROJECT_DIRS: LazyLock<ProjectDirs> =
    LazyLock::new(|| ProjectDirs::from("org", "christo-auer", "eilmeldung").unwrap());

pub static DEFAULT_CONFIG_TOML: &str = include_str!("../../examples/default-config.toml");

pub static DEFAULT_CONFIG_BUILDER: LazyLock<
    config::builder::ConfigBuilder<config::builder::DefaultState>,
> = LazyLock::new(|| {
    config::Config::builder()
        .add_source(config::File::from_str(
            DEFAULT_CONFIG_TOML,
            config::FileFormat::Toml,
        ))
        .add_source(config::File::from_str(
            DEFAULT_CONFIG_ENCLOSURE_COMMAND,
            config::FileFormat::Toml,
        ))
});

pub static DEFAULT_CONFIG: LazyLock<Config> = LazyLock::new(|| {
    DEFAULT_CONFIG_BUILDER
        .clone()
        .build()
        .and_then(config::Config::try_deserialize)
        .expect("invalid default configuration")
});

pub static DEFAULT_CONFIG_ENCLOSURE_COMMAND: &str = {
    #[cfg(target_os = "macos")]
    {
        r#"enclosure_command = "open {url}""#
    }

    #[cfg(any(target_os = "linux", target_os = "netbsd", target_os = "openbsd"))]
    {
        r#"enclosure_command = "xdg-open {url}""#
    }

    #[cfg(target_os = "windows")]
    {
        r#"enclosure_command = "cmd /c start {url}""#
    }
};
