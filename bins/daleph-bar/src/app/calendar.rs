use super::state::{App, Popup, PopupAlign, PopupContent};
use super::Message;
use crate::calendar::{popup_size, Calendar};
use crate::config::WeekStart;
use crate::locale;
use iced::Task;

impl App {
    pub(super) fn handle_calendar(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleCalendar(bar_idx) => self.toggle_calendar(bar_idx),
            Message::CalendarPrevious => self.step_calendar(Calendar::previous_month),
            Message::CalendarNext => self.step_calendar(Calendar::next_month),
            Message::CalendarToday => self.step_calendar(Calendar::jump_to_today),
            _ => Task::none(),
        }
    }

    fn toggle_calendar(&mut self, bar_idx: usize) -> Task<Message> {
        let open = matches!(
            &self.popup,
            Some(Popup {
                content: PopupContent::Calendar(_),
                ..
            })
        ) && self.popup_bar == Some(bar_idx);
        if open {
            self.close_popup()
        } else {
            self.open_calendar(bar_idx)
        }
    }

    fn step_calendar(&mut self, action: fn(&mut Calendar)) -> Task<Message> {
        if let Some(Popup {
            content: PopupContent::Calendar(cal),
            ..
        }) = &mut self.popup
        {
            action(cal);
        }
        Task::none()
    }

    fn open_calendar(&mut self, bar_idx: usize) -> Task<Message> {
        let sunday_first = match self.config.week_start {
            WeekStart::Auto => locale::week_starts_on_sunday(),
            WeekStart::Monday => false,
            WeekStart::Sunday => true,
        };
        self.open_popup(
            bar_idx,
            PopupContent::Calendar(Calendar::now(sunday_first)),
            popup_size(&self.theme),
            PopupAlign::Center,
        )
    }
}
