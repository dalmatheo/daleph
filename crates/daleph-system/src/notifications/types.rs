use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NotificationUrgency {
    Low,
    #[default]
    Normal,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationAction {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NotificationMedia {
    File(String),
    TempFile(String),
    AnimatedFrames {
        dir: String,
        frames: Vec<String>,
        frame_ms: u32,
    },
    IconName(String),
    RawRgbaFile {
        path: String,
        width: u32,
        height: u32,
    },
}

impl NotificationMedia {
    pub(super) fn cleanup_temp(&self) {
        match self {
            Self::TempFile(path) | Self::RawRgbaFile { path, .. } => {
                let _ = std::fs::remove_file(path);
            }
            Self::AnimatedFrames { dir, .. } => {
                let _ = std::fs::remove_dir_all(dir);
            }
            Self::File(_) | Self::IconName(_) => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: u32,
    pub app_name: String,
    pub summary: String,
    pub body: String,
    pub urgency: NotificationUrgency,
    pub actions: Vec<NotificationAction>,
    #[serde(default)]
    pub app_icon: Option<NotificationMedia>,
    #[serde(default)]
    pub icon: Option<NotificationMedia>,
    #[serde(default)]
    pub body_image: Option<NotificationMedia>,
    pub timestamp_secs: u64,
    pub expire_ms: u32,
    pub toast_visible: bool,
    pub read: bool,
}

impl NotificationItem {
    pub(super) fn cleanup_temp_files(&self) {
        for media in [&self.app_icon, &self.icon, &self.body_image]
            .into_iter()
            .flatten()
        {
            media.cleanup_temp();
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NotificationsStatus {
    pub available: bool,
    #[serde(default)]
    pub is_primary_host: bool,
    pub dnd: bool,
    #[serde(default)]
    pub unread_count: usize,
    pub items: Vec<NotificationItem>,
}

impl NotificationsStatus {
    pub fn unread_count(&self) -> usize {
        if self.unread_count > 0 {
            self.unread_count
        } else {
            self.items.iter().filter(|n| !n.read).count()
        }
    }

    pub fn visible_toasts(&self) -> Vec<&NotificationItem> {
        if self.dnd {
            return Vec::new();
        }
        self.items
            .iter()
            .filter(|n| n.toast_visible)
            .take(4)
            .collect()
    }
}
