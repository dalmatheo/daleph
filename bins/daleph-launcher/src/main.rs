mod app;
mod ipc;
mod smooth;

use app::App;
use clap::{Parser, ValueEnum};
use daleph_launcher_core::{LauncherConfig, LauncherMode};
use daleph_theme::ThemeConfig;
use iced_layershell::build_pattern::daemon;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
use iced_layershell::settings::{LayerShellSettings, StartMode};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliMode {
    All,
    Apps,
    Calc,
    Clipboard,
    Web,
    #[value(aliases = ["wp", "wallpaper"])]
    Wallpapers,
}

impl From<CliMode> for LauncherMode {
    fn from(m: CliMode) -> Self {
        match m {
            CliMode::All => LauncherMode::All,
            CliMode::Apps => LauncherMode::Apps,
            CliMode::Calc => LauncherMode::Calc,
            CliMode::Clipboard => LauncherMode::Clipboard,
            CliMode::Web => LauncherMode::Web,
            CliMode::Wallpapers => LauncherMode::Wallpapers,
        }
    }
}

#[derive(Parser)]
#[command(
    name = "daleph-launcher",
    about = "Fuzzel-style themed Wayland launcher for Daleph"
)]
struct Cli {
    /// Initial launcher mode (all, apps, calc, clipboard, web)
    #[arg(short, long, value_enum, default_value_t = CliMode::All)]
    mode: CliMode,

    /// Start pre-warmed silently in the background for instant (< 5 ms) opens
    #[arg(long)]
    daemon: bool,

    /// Exit process when closed instead of staying resident in the background
    #[arg(long)]
    once: bool,

    /// Shut down a running resident daleph-launcher daemon
    #[arg(long)]
    quit: bool,

    /// Optional path to custom launcher.jsonc
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Optional path to custom theme.json
    #[arg(short, long)]
    theme: Option<PathBuf>,
}

/// Fast path (~0.1 ms): forwards `--quit`, deduplicates `--daemon`, or toggles
/// an already-running resident instance. Returns `true` if handled.
fn try_handle_existing_instance(cli: &Cli, mode: LauncherMode) -> bool {
    if cli.quit {
        let _ = ipc::quit_existing();
        return true;
    }
    if cli.daemon {
        let path = ipc::socket_path();
        return path.exists() && std::os::unix::net::UnixStream::connect(path).is_ok();
    }
    ipc::toggle_existing(mode)
}

/// Defaults to `tiny-skia` (with our patched Argb8888 page-aligned lazy SHM
/// softbuffer) and tunes tokio/glibc arenas for low idle RAM and fast startup.
/// Set `ICED_BACKEND=wgpu` explicitly if GPU rendering is desired.
fn configure_runtime_env() {
    for (key, value) in [
        ("ICED_BACKEND", "tiny-skia"),
        ("TOKIO_WORKER_THREADS", "1"),
        ("MALLOC_ARENA_MAX", "2"),
        ("MALLOC_TRIM_THRESHOLD_", "65536"),
        ("MALLOC_MMAP_THRESHOLD_", "65536"),
    ] {
        if std::env::var_os(key).is_none() {
            std::env::set_var(key, value);
        }
    }
}

fn load_configs(cli: &Cli) -> (ThemeConfig, LauncherConfig) {
    let theme = match &cli.theme {
        Some(path) => ThemeConfig::load_from(path),
        None => ThemeConfig::load(),
    };
    let config = match &cli.config {
        Some(path) => LauncherConfig::load_from(path),
        None => LauncherConfig::load(),
    };
    (theme, config)
}

/// Always boots the layer shell in `StartMode::Background`.
/// Surfaces are created dynamically with explicit window IDs, ensuring
/// they can be cleanly closed, destroyed, and freed when hidden (0 idle CPU,
/// 0 mapped surfaces).
fn build_layer_settings() -> LayerShellSettings {
    LayerShellSettings {
        anchor: Anchor::empty(),
        layer: Layer::Overlay,
        exclusive_zone: -1,
        keyboard_interactivity: KeyboardInteractivity::Exclusive,
        start_mode: StartMode::Background,
        ..Default::default()
    }
}

fn run_launcher(cli: Cli, mode: LauncherMode) -> iced_layershell::Result {
    let (theme, config) = load_configs(&cli);
    let theme_path = cli.theme;
    let open_immediately = !cli.daemon;
    let stay_resident = !cli.once;
    let settings = build_layer_settings();

    daemon(App::namespace, App::update, App::view, App::remove_id)
        .subscription(App::subscription)
        .style(App::style)
        .layer_settings(settings)
        .run_with(move || {
            App::boot(
                theme,
                theme_path,
                config,
                mode,
                open_immediately,
                stay_resident,
            )
        })
}

fn main() -> iced_layershell::Result {
    let cli = Cli::parse();
    let mode: LauncherMode = cli.mode.into();
    if try_handle_existing_instance(&cli, mode) {
        return Ok(());
    }

    configure_runtime_env();

    std::thread::spawn(app::prewarm_font_system);

    let res = run_launcher(cli, mode);
    ipc::cleanup();
    res
}
