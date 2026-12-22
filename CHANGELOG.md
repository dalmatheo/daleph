## v0.0.5 - 2026-12-22

- Fixed Caps Lock, Num Lock, and shortcut handling in `daleph-greeter` while text inputs are focused by tracking Wayland `wl_keyboard::Event::Modifiers` lock state in `layershellev`/`iced_layershell` and listening via `event::listen_with`
- Included `/etc/pam.d/system-login` in `pam_fprintd` auto-detection and sent empty strings instead of `null` for blank interactive PAM prompt replies
- Added `daleph-greeter set-wallpaper` CLI subcommand (with `--no-copy`, `--clear`, and `--config`) to install greeter-readable images or directories under `/etc/daleph` and update `greeter.jsonc`

___

## v0.0.4 - 2026-12-20

- Integrated `hyprsplit-rs` split workspaces into `daleph-hyprland` and `daleph-bar` (auto-detected in `workspaces` with `hyprsplit` module alias and urgency styling)
- Added Caps Lock and Num Lock indicators, PAM fingerprint authentication, per-user last-session memory, failed-attempt cooldown, and password zeroization to `daleph-greeter`
- Updated `Cargo.lock` dependencies for RustSec advisories and enabled automatic AUR publishing on release publication

___

## v0.0.3 - 2026-12-06

- Added `daleph-greeter` Wayland greeter for `greetd` with theme support, background image/directory cycling, and locale/TTY keyboard layout detection & switching
- Added standalone per-package Arch `PKGBUILD`s and `daleph` group meta-package under `packaging/`
- Added automated GitHub Release and independent AUR publishing workflows

___

## v0.0.2 - 2026-11-25

- Added `daleph-launcher` Wayland application launcher with fuzzy/frecency ranking, inline math evaluator, `cliphist` clipboard history, web search, `awww` wallpaper picker, and user script extensions
- Patched `iced_tiny_skia` text alignment, clipping, and partial-damage rects

___

## v0.0.1 - 2026-11-06

- Initial `daleph-bar` multi-monitor Wayland status bar with Hyprland workspaces, clock/calendar popup, StatusNotifierItem tray, Control Center (Wi-Fi, Bluetooth, PipeWire audio, brightness, battery, power), and `org.freedesktop.Notifications` daemon
