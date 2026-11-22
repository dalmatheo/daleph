use crate::ipc::IpcCommand;
use daleph_launcher_core::{ClipItem, DesktopApp, LauncherMode, WallpaperItem};
use iced_layershell::to_layer_message;
use std::path::PathBuf;
use std::time::Instant;

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
pub enum Message {
    QueryChanged(String),
    SelectMode(LauncherMode),
    SelectModeIndex(usize),
    CycleMode(bool),
    CycleWallpaperTarget,
    MoveSelection(isize),
    ActivateSelected,
    ActivateIndex(usize),
    DeleteSelectedClip,
    WipeClipboard,
    ClipboardLoaded(Vec<ClipItem>),
    WallpapersLoaded(Vec<WallpaperItem>, Vec<String>),
    AppsRefreshed(Vec<DesktopApp>),
    IconsResolved(Vec<(String, Option<PathBuf>)>),
    ThumbLoaded(String, Option<(u32, u32, Vec<u8>)>),
    RefreshRateLoaded(f32),
    ScrollFrame(Instant),
    FocusSearch,
    Ipc(IpcCommand),
    TrimMemory,
    ClearQuery,
    Close,
}
