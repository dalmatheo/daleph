mod bar;
mod calendar;
mod events;
mod hyprsplit;
mod messages;
mod monitors;
mod popup;
mod state;
mod streams;
mod system;
#[cfg(test)]
mod tests;
mod toast;
mod tray;
mod tray_reconcile;
mod view;
mod wifi;

pub use messages::Message;
pub use state::App;

use iced::Task;
use std::time::Duration;

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ReloadRequested => self.handle_reload(),
            Message::WorkspaceClicked {
                monitor,
                local,
                raw_id,
                use_hyprsplit,
            } => dispatch_workspace(monitor, local, raw_id, use_hyprsplit),
            Message::ToggleCalendar(_)
            | Message::CalendarPrevious
            | Message::CalendarNext
            | Message::CalendarToday => self.handle_calendar(message),
            Message::Tray(_)
            | Message::TrayActivate(_)
            | Message::TraySecondary(_)
            | Message::TrayContextMenu(..)
            | Message::TrayOpenMenu(..)
            | Message::TrayMenuClick(_)
            | Message::TrayMenuBack => self.handle_tray(message),
            Message::Wifi(msg) => self.handle_wifi(msg),
            Message::System(msg) => self.handle_system(msg),
            other => self.update_window_or_anim(other),
        }
    }

    fn update_window_or_anim(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::EscapePressed => self.handle_escape(),
            Message::ClosePopup => self.handle_close_popup(),
            Message::WindowUnfocused(id) => self.handle_unfocused(id),
            Message::BarHover(bar_idx, id, h) => self.handle_bar_hover(bar_idx, id, h),
            Message::PopupHover(id, h) => self.handle_popup_hover(id, h),
            Message::Frame(now) => self.handle_frame(now),
            Message::PopupReady(id) => self.mark_popup_ready(id),
            Message::ToastReady(id) => self.mark_toast_ready(id),
            Message::WorkspacesOccupied(occ) => self.handle_workspaces_occupied(occ),
            Message::RefreshMonitors => self.request_monitors_refresh(),
            Message::MonitorsSynced(mons, occ, hs) => self.handle_monitors_synced(mons, occ, hs),
            Message::HyprsplitSynced(hs) => self.handle_hyprsplit_synced(hs),
            Message::TrimMemory => self.handle_trim(),
            Message::Noop => Task::none(),
            other => self.handle_module_event(other),
        }
    }

    fn handle_unfocused(&mut self, id: iced::window::Id) -> Task<Message> {
        if self.popup.as_ref().is_some_and(|p| p.id == id) {
            self.handle_close_popup()
        } else {
            Task::none()
        }
    }

    fn handle_bar_hover(
        &mut self,
        bar_idx: usize,
        id: crate::animation::HoverId,
        h: bool,
    ) -> Task<Message> {
        if let Some(bar) = self.bars.get_mut(bar_idx) {
            bar.anim.set_hover(id, h);
        }
        Task::none()
    }

    fn handle_popup_hover(&mut self, id: crate::animation::HoverId, h: bool) -> Task<Message> {
        self.popup_anim.set_hover(id, h);
        Task::none()
    }

    fn handle_frame(&mut self, now: std::time::Instant) -> Task<Message> {
        for bar in &mut self.bars {
            bar.anim.tick_with_nominal(now, self.frame_interval);
        }
        self.popup_anim.tick_with_nominal(now, self.frame_interval);
        Task::none()
    }

    fn handle_trim(&mut self) -> Task<Message> {
        trim_memory();
        Task::none()
    }
}

fn dispatch_workspace(
    monitor: Option<String>,
    local: u32,
    raw_id: u32,
    use_hyprsplit: bool,
) -> Task<Message> {
    Task::perform(
        async move {
            daleph_hyprland::dispatch_workspace_for_monitor(
                monitor.as_deref(),
                local,
                raw_id,
                use_hyprsplit,
            )
            .await
        },
        |result| {
            if let Err(err) = result {
                eprintln!("daleph-bar: could not switch workspace ({err})");
            }
            Message::Noop
        },
    )
}

pub(super) async fn sleep_ms(millis: u64) {
    tokio::time::sleep(Duration::from_millis(millis)).await;
}

pub(crate) fn trim_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: `malloc_trim` is thread-safe and takes no pointers.
    unsafe {
        libc::malloc_trim(0);
    }
}
