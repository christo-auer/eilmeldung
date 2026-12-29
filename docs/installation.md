# Installation

Follow any of the installation methods below, then run *eilmeldung*. It will guide you through the setup process.

---

## Table of Contents

- [Important: Nerd Fonts](#important-nerd-fonts)
- [Manual Installation](#manual-installation)
- [Via Homebrew](#via-homebrew)
- [Via AUR (Arch)](#via-aur-arch)
- [Via Cargo](#via-cargo)
- [Void Linux](#void-linux)
- [Windows: Scoop](#scoop)
- [Windows: Manual Installation](#windows-manual-installation)
- [Windows: Cargo](#windows-cargo)
- [NetBSD](#netbsd)

---

## Important: Nerd Fonts

**Important**: You need a [Nerd Font](https://github.com/ryanoasis/nerd-fonts) compatible font/terminal for icons to display correctly! There is a ASCII-compatible icon preset, however (see [Icon Set](docs/configuration.md#icon-set)).

---

## Manual Installation

Go to [Latest Releases](https://github.com/christo-auer/eilmeldung/releases/latest), pick the according archive, extract and execute the `eilmeldung` binary.

---

## Via Homebrew

To install via [homebrew](https://brew.sh), tap this repository and install *eilmeldung*:

```bash
brew tap christo-auer/eilmeldung https://github.com/christo-auer/eilmeldung
brew install eilmeldung
```

---

## Via AUR (Arch)

There are three AUR packages

- `eilmeldung` compiles the latest release
- `eilmeldung-git` the `HEAD` of `main`.
- `eilmeldung-bin` installs the statically linked binaries

Use `paru` or `yay` to install.

---

## Via Cargo

In order to compile `eilmeldung` from source, you need `cargo` with a `rust` compiler with at least edition 2024 (e.g., use `rustup` and `rustup default stable`) and some build deps:

| Distribution | Dependencies (Build and Runtime)                                                           |
| ---          | ---                                                                                        |
| Ubuntu       | `# apt install rustup build-essential`<br>install stable rust toolchain as your user: `rustup default stable` |
| Fedora       | `# dnf install cargo rust` |
| Arch         | `# pacman -S cargo base-devel` |

```bash
cargo install eilmeldung --locked
```
To compile the latest unreleased version (`HEAD` in `main`):
```bash
cargo install --locked --git https://github.com/christo-auer/eilmeldung
```

---

## NixOS and Home Manager Module 

*eilmeldung* is available in nixpkgs from 27.11 and in unstable. There is also a home-manager module (thanks to @rachitvrma!). Either install [`pkgs.eilmeldung`](https://search.nixos.org/packages?query=eilmeldung) or use the [home-manager module](https://home-manager-options.extranix.com/?query=eilmeldung). If you quickly want to try out *eilmeldung* run:

```bash
nix run nixpkgs#eilmeldung
```


Home Manager configuration works by defining the settings from the configuration file:

```nix
programs.eilmeldung = {
  enable = true;

  settings = {
    after_sync_commands = [
      "query lastsync"
        "tag rust title:\"rust\""
        "read title:/^Advertisement/"
        "refresh"
    ];
    audio_enclosure_command = "mpv --no-audio {url}";
    feed_list = [
      "query: \"Marked\" marked"
        "query: \"Reviews\" #reviews"
        "feeds"
        "* categories"
        "tags"
    ];
    input_config = {
      mappings = {
        "; i" = [
          "cmd share feh hint"
        ];
        y = [
          "confirm in articles read all"
            "move nextunread"
        ];
      };
    };
    mouse_support = true;
    share_targets = [
      "clipboard"
        "feh feh \"{url}\""
    ];
    startup_commands = [
      "sync"
    ];
    video_enclosure_command = "mpv {url}";
  }

};
```

## Void Linux

Via an unoffical repository:

```bash
echo "repository=https://raw.githubusercontent.com/Event-Horizon-VL/blackhole-vl/repository-x86_64" | sudo tee /etc/xbps.d/20-repository-extra.conf && sudo xbps-install -S eilmeldung
```
---

## Windows 

Recommended terminal is [Windows Terminal](https://github.com/microsoft/terminal) with a NerdFont-patched font.

### Scoop

Install [scoop](https://scoop.sh/) and then

```
  scoop install eilmeldung
```


---

### Windows Manual Installation

Download the latest release bundle for Windows from [releases](https://github.com/christo-auer/eilmeldung/releases), extract it and execute the `eilmeldung.exe`.

---

### Windows Cargo

### Build Dependencies

- Install rust toolchain via PowerShell:

  ```pwsh
  winget install Rustlang.Rustup
  rustup default stable
  rustup target add x86_64-pc-windows-msvc
  ```
- Install Visual Studio Build Tools with the C++ workload, e.g., with:
  ```pwsh
    winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```

### Build via Cargo

Either pull the latest release from `crates.io`:
```pwsh
cargo install --locked eilmeldung --target x86_64-pc-windows-msvc
```
Or pull the version from github:
```pwsh
cargo install --locked --git https://github.com/christo-auer/eilmeldung --target x86_64-pc-windows-msvc
```
If you want to have a dev environment, clone the repo and run `cargo build --target x86_64-pc-windows-msvc` (add `--release` for a release build).

---

## NetBSD

Thanks @0323pin

```bash
pkgin install eilmeldung
```

## Next Steps

After installation, see the [Getting Started Guide](getting-started.md) to set up and configure eilmeldung.
