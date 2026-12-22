# Daleph

A Wayland and Hyprland desktop shell written in Rust using Iced and `wlr-layer-shell`.

![Daleph desktop](assets/screenshot.png)

## Components

- **daleph-bar**: multi-monitor status bar with Hyprland workspaces (with automatic `hyprsplit-rs` split-workspace integration), clock and calendar popup, StatusNotifierItem system tray, Control Center (Wi-Fi, Bluetooth, PipeWire audio, brightness, battery, power), and a native `org.freedesktop.Notifications` daemon supporting remote images and animated GIF/WebP previews.
- **daleph-launcher**: application launcher daemon and client with fuzzy/frecency ranking, inline math evaluator, `cliphist` clipboard history, web search, `awww` wallpaper picker, and user script extensions.
- **daleph-greeter**: Wayland `greetd` login screen with theme support, background image/directory cycling, automatic locale/TTY keyboard layout detection and switching, session selection, and power controls.

## Layout

```text
daleph/
├── assets/         screenshots
├── bins/           daleph-bar, daleph-launcher, daleph-greeter
├── config/         sample JSON/JSONC configs and greetd setup files
├── crates/         shared headless libraries (theme, hyprland, tray, wifi, system, launcher, greeter)
├── packaging/      Arch PKGBUILDs (local group/per-package and AUR templates in packaging/aur/)
├── scripts/        release helper scripts
├── vendor/         local patches for softbuffer, system-tray, iced_layershell, layershellev, iced_tiny_skia
├── CHANGELOG.md
├── Cargo.toml
├── LICENSE
└── install.sh
```

## Installation

> **Note:** Official and distribution packaging (AUR and distro repositories) is still on the way. Automated GitHub Releases and independent AUR publishing workflows (`daleph-bar`, `daleph-launcher`, `daleph-greeter`, and `daleph`) are set up in `.github/workflows/`; until published, download release binaries from GitHub Releases, build from source, or use the local Arch `PKGBUILD`s under `packaging/`.

### Arch Linux (local PKGBUILDs)

Each component has its own standalone `PKGBUILD`, alongside a `daleph` split/group `PKGBUILD` that builds and installs the full suite:

```sh
# Install the entire daleph package group (daleph + bar + launcher + greeter)
./install.sh
# or: (cd packaging/daleph && makepkg -si)

# Or install individual packages
./install.sh bar        # (cd packaging/daleph-bar && makepkg -si)
./install.sh launcher   # (cd packaging/daleph-launcher && makepkg -si)
./install.sh greeter    # (cd packaging/daleph-greeter && makepkg -si)
```

### From Source

```sh
cargo build --release --locked
```

Binaries are written to `target/release/{daleph-bar,daleph-launcher,daleph-greeter}`.

## Configuration

User configuration lives in `~/.config/daleph/`:

- `theme.json`: shared palette, opacity, and size metrics across all binaries (`config/theme.json`)
- `bar.jsonc`: left/center/right modules, calendar week start, and toast timeout (`config/bar.jsonc`)
- `launcher.jsonc`: built-in tabs, prefixes, wallpaper directory, and custom script extensions (`config/launcher.jsonc`)
- `greeter.jsonc`: background image/directory, keyboard layouts, and session scan paths (`config/greeter.jsonc`)

Useful commands:

```sh
daleph-bar reload                  # reload bar config without restarting
daleph-launcher --daemon           # run launcher background daemon
daleph-greeter --preview           # preview the greeter inside a running session
sudo daleph-greeter set-wallpaper /path/to/wallpaper.png   # set greeter image or directory (--no-copy, --clear)
sudo ./config/greetd/daleph-greeter-setup.sh   # install /etc/greetd config and enable greetd.service
```

## Development

Follow [CODING_STYLE.md](CODING_STYLE.md) when modifying Rust code under `crates/` and `bins/`.

```sh
cargo test --workspace --locked
cargo clippy --no-deps --workspace --all-targets -- -D warnings
```

## License

MIT
