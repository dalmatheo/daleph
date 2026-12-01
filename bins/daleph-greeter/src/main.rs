mod app;

use app::{BootArgs, GreeterApp};
use clap::Parser;
use iced_layershell::build_pattern::daemon;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
use iced_layershell::settings::{LayerShellSettings, StartMode};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "daleph-greeter", about = "Themed Wayland greeter for greetd")]
struct Cli {
    /// Optional path to custom greeter.jsonc
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Optional path to custom theme.json
    #[arg(short, long)]
    theme: Option<PathBuf>,

    /// Optional path to a background image or directory
    #[arg(short, long)]
    background: Option<PathBuf>,

    /// Pre-fill username instead of reading saved/default user
    #[arg(short, long)]
    user: Option<String>,

    /// Run in standalone preview mode (without requiring GREETD_SOCK)
    #[arg(long)]
    preview: bool,
}

fn init_locale() {
    let empty = std::ffi::CString::default();
    // SAFETY: called once single-threaded before threads/runtime start.
    unsafe {
        libc::setlocale(libc::LC_TIME, empty.as_ptr());
    }
}

fn configure_runtime_env() {
    for (key, value) in [
        ("ICED_BACKEND", "tiny-skia"),
        ("TOKIO_WORKER_THREADS", "1"),
        ("MALLOC_ARENA_MAX", "2"),
    ] {
        if std::env::var_os(key).is_none() {
            std::env::set_var(key, value);
        }
    }
}

fn greeter_layer_settings() -> LayerShellSettings {
    LayerShellSettings {
        anchor: Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
        layer: Layer::Overlay,
        exclusive_zone: -1,
        keyboard_interactivity: KeyboardInteractivity::Exclusive,
        start_mode: StartMode::AllScreens,
        ..Default::default()
    }
}

fn main() -> iced_layershell::Result {
    init_locale();
    let cli = Cli::parse();
    configure_runtime_env();

    let boot = BootArgs {
        config_path: cli.config,
        theme_path: cli.theme,
        background_path: cli.background,
        initial_user: cli.user,
        preview: cli.preview,
    };

    daemon(
        GreeterApp::namespace,
        GreeterApp::update,
        GreeterApp::view,
        GreeterApp::remove_id,
    )
    .subscription(GreeterApp::subscription)
    .style(GreeterApp::style)
    .layer_settings(greeter_layer_settings())
    .run_with(move || GreeterApp::boot(boot))
}
