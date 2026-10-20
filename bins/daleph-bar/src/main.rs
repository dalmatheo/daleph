mod animation;
mod app;
mod calendar;
mod config;
mod ipc;
mod locale;
mod modules;
mod ui;

pub use app::Message;

use app::App;
use clap::{Parser, Subcommand};
use iced_layershell::build_pattern::daemon;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity};
use iced_layershell::settings::{LayerShellSettings, StartMode};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "daleph-bar", about = "The Daleph status bar")]
struct Cli {
    #[arg(short, long, help = "Path to custom bar config file")]
    config: Option<PathBuf>,

    #[arg(short, long, help = "Target monitor name")]
    monitor: Option<String>,

    #[arg(
        long = "monitor-id",
        help = "Zero-based monitor index for split workspaces"
    )]
    monitor_id: Option<u32>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Reload,
}

fn main() -> iced_layershell::Result {
    locale::init();
    let cli = Cli::parse();

    if let Some(Command::Reload) = cli.command {
        if let Some(runtime) = light_runtime() {
            let _ = runtime.block_on(ipc::send_reload());
        }
        return Ok(());
    }

    run_gui(cli.monitor, cli.monitor_id.unwrap_or(0), cli.config)
}

/// A single-threaded Tokio runtime. The `reload` client only ever waits on
/// sockets, so the multi-threaded default would be pure overhead.
fn light_runtime() -> Option<tokio::runtime::Runtime> {
    match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => Some(rt),
        Err(err) => {
            eprintln!("daleph-bar: failed to start tokio runtime: {err}");
            None
        }
    }
}

fn apply_gui_env() {
    if std::env::var_os("ICED_BACKEND").is_none() {
        std::env::set_var("ICED_BACKEND", "tiny-skia");
    }
    if std::env::var_os("TOKIO_WORKER_THREADS").is_none() {
        std::env::set_var("TOKIO_WORKER_THREADS", "1");
    }
}

fn bar_layer_settings(bar_height: u32, start_mode: StartMode) -> LayerShellSettings {
    LayerShellSettings {
        anchor: Anchor::Top | Anchor::Left | Anchor::Right,
        exclusive_zone: bar_height as i32,
        size: Some((0, bar_height)),
        keyboard_interactivity: KeyboardInteractivity::None,
        start_mode,
        ..Default::default()
    }
}

fn init_start_mode(monitor: Option<&str>) -> StartMode {
    match monitor {
        Some(mon) => {
            ipc::set_instance(mon);
            StartMode::TargetScreen(mon.to_string())
        }
        None => {
            ipc::set_instance("all");
            StartMode::AllScreens
        }
    }
}

fn load_bar_config(path: Option<&PathBuf>, monitor: Option<String>, id: u32) -> config::BarConfig {
    let mut config = match path {
        Some(p) => config::BarConfig::load_from(p),
        None => config::BarConfig::load(),
    };
    config.monitor = monitor;
    config.monitor_id = id;
    config
}

fn run_gui(
    monitor: Option<String>,
    monitor_id: u32,
    config_path: Option<PathBuf>,
) -> iced_layershell::Result {
    apply_gui_env();
    let start_mode = init_start_mode(monitor.as_deref());
    let config = load_bar_config(config_path.as_ref(), monitor, monitor_id);
    let theme = daleph_theme::ThemeConfig::load();
    let layer_settings = bar_layer_settings(theme.metrics.bar_height as u32, start_mode);

    daemon(App::namespace, App::update, App::view, App::remove_id)
        .subscription(App::subscription)
        .style(App::style)
        .layer_settings(layer_settings)
        .run_with(move || {
            (
                App::boot_with_config(theme, config, config_path),
                App::startup(),
            )
        })
}
