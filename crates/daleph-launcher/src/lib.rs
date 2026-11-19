pub mod apps;
pub mod calc;
pub mod clipboard;
pub mod extensions;
pub mod fuzzy;
pub mod wallpapers;
pub mod web;

mod actions;
mod engine;
#[cfg(test)]
mod tests;

pub use apps::DesktopApp;
pub use clipboard::ClipItem;
pub use engine::LauncherEngine;
pub use extensions::{
    AppsExtension, CalcExtension, ClipboardExtension, CustomExtensionConfig, Extension,
    LauncherConfig, ScriptExtension,
};
pub use wallpapers::{WallpaperExtension, WallpaperItem, WallpaperTarget};
pub use web::{WebEngine, WebSearchExtension};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LauncherMode {
    #[default]
    All,
    Apps,
    Calc,
    Clipboard,
    Web,
    Wallpapers,
    Custom(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinIcon {
    App,
    Calc,
    Clipboard,
    Web,
    Wallpaper,
    Shuffle,
    Terminal,
    Extension,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryIcon {
    IconName(String),
    ClipImage {
        clip_id: String,
        raw_line: String,
    },
    WallpaperThumb {
        thumb_key: String,
        path: std::path::PathBuf,
    },
    Builtin(BuiltinIcon),
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryAction {
    LaunchDesktop {
        app_id: String,
        exec: String,
        terminal: bool,
        working_dir: Option<String>,
    },
    CopyText(String),
    CliphistCopy(String),
    OpenUrl(String),
    SetWallpaper {
        path: std::path::PathBuf,
        monitor: Option<String>,
    },
    SetRandomWallpaper {
        monitor: Option<String>,
    },
    SetRandomWallpapersPerMonitor,
    RunShell {
        command: String,
        copy_output: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub badge: Option<String>,
    pub icon: EntryIcon,
    pub score: i32,
    pub action: EntryAction,
}
