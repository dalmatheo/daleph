use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HoverId {
    Clock,
    System,
    Workspace(u32),
    CalendarPrevious,
    CalendarNext,
    CalendarTitle,
    TrayItem(u32),
    TrayMenuItem(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimId {
    Hover(HoverId),
    WorkspaceActive(u32),
    WorkspaceOccupied(u32),
    ClockOpen,
    SystemOpen,
    TrayOpen(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Smoothstep,
    EaseOutCubic,
}

impl Easing {
    pub(super) fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Smoothstep => t * t * (3.0 - 2.0 * t),
            Easing::EaseOutCubic => {
                let inv = 1.0 - t;
                1.0 - inv * inv * inv
            }
        }
    }
}

pub const HOVER_DURATION: Duration = Duration::from_millis(120);
pub const WORKSPACE_ACTIVE_DURATION: Duration = Duration::from_millis(160);
pub const WORKSPACE_OCCUPIED_DURATION: Duration = Duration::from_millis(180);
pub const OPEN_INDICATOR_DURATION: Duration = Duration::from_millis(120);

#[cfg(test)]
pub(super) const NOMINAL_FRAME: Duration = Duration::from_millis(16);
pub(super) const MAX_FRAME_DT: Duration = Duration::from_millis(50);
