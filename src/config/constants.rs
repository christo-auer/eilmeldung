use std::sync::LazyLock;

use directories::*;

pub const CONFIG_FILE: &str = "config.toml";

pub static PROJECT_DIRS: LazyLock<ProjectDirs> =
    LazyLock::new(|| ProjectDirs::from("org", "christo-auer", "eilmeldung").unwrap());

pub static DEFAULT_CONFIG_TOML: &str = include_str!("../../examples/default-config.toml");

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
