mod app;

use app::{BootArgs, GreeterApp};
use clap::{Args, Parser, Subcommand};
use daleph_greeter_core::{
    apply_wallpaper, clear_wallpaper, WallpaperError, SYSTEM_GREETER_CONFIG, SYSTEM_GREETER_DIR,
};
use iced_layershell::build_pattern::daemon;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
use iced_layershell::settings::{LayerShellSettings, StartMode};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "daleph-greeter", about = "Themed Wayland greeter for greetd")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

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

#[derive(Subcommand)]
enum Command {
    /// Set or clear the greeter wallpaper image or directory
    #[command(aliases = ["wallpaper", "set-background", "set-bg"])]
    SetWallpaper(SetWallpaperArgs),
}

#[derive(Args)]
struct SetWallpaperArgs {
    /// Path to a wallpaper image file or directory of images
    #[arg(required_unless_present = "clear", conflicts_with = "clear")]
    path: Option<PathBuf>,

    /// Reference the path directly instead of copying into /etc/daleph
    #[arg(long)]
    no_copy: bool,

    /// Remove the configured wallpaper and fall back to the theme backdrop
    #[arg(long)]
    clear: bool,

    /// Optional path to greeter.jsonc (defaults to /etc/daleph/greeter.jsonc)
    #[arg(short, long)]
    config: Option<PathBuf>,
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

fn run_set_wallpaper(args: SetWallpaperArgs, global_config: Option<PathBuf>) -> i32 {
    let custom_cfg = args.config.or(global_config);
    let dest_dir = match &custom_cfg {
        Some(cfg) => cfg.parent().unwrap_or(Path::new(".")).to_path_buf(),
        None => PathBuf::from(SYSTEM_GREETER_DIR),
    };
    let config_path = custom_cfg.unwrap_or_else(|| PathBuf::from(SYSTEM_GREETER_CONFIG));
    let res = if args.clear {
        clear_wallpaper(&config_path, &dest_dir)
    } else if let Some(path) = &args.path {
        apply_wallpaper(path, &config_path, &dest_dir, !args.no_copy)
    } else {
        return 1;
    };
    report_wallpaper_result(res, args.clear, args.path.as_deref())
}

fn report_wallpaper_result(
    res: Result<daleph_greeter_core::WallpaperUpdate, WallpaperError>,
    clear: bool,
    path: Option<&Path>,
) -> i32 {
    match res {
        Ok(update) => print_wallpaper_ok(&update),
        Err(WallpaperError::PermissionDenied { path: target, .. }) => {
            eprintln!("Permission denied writing {}", target.display());
            if clear {
                eprintln!("Try: sudo daleph-greeter set-wallpaper --clear");
            } else if let Some(src) = path {
                eprintln!("Try: sudo daleph-greeter set-wallpaper {}", src.display());
            }
            1
        }
        Err(err) => {
            eprintln!("daleph-greeter: {err}");
            1
        }
    }
}

fn print_wallpaper_ok(update: &daleph_greeter_core::WallpaperUpdate) -> i32 {
    match &update.configured_path {
        Some(target) if update.copied_count > 1 => println!(
            "Installed {} wallpapers to {} (config: {})",
            update.copied_count,
            target.display(),
            update.config_path.display()
        ),
        Some(target) => println!(
            "Set greeter wallpaper to {} (config: {})",
            target.display(),
            update.config_path.display()
        ),
        None => println!(
            "Cleared greeter wallpaper (config: {})",
            update.config_path.display()
        ),
    }
    if let Some(warn) = &update.warning {
        eprintln!("{warn}");
    }
    0
}

fn main() -> iced_layershell::Result {
    init_locale();
    let cli = Cli::parse();
    if let Some(Command::SetWallpaper(args)) = cli.command {
        let code = run_set_wallpaper(args, cli.config);
        std::process::exit(code);
    }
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
