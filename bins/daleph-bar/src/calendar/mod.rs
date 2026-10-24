mod grid;
mod layout;
#[cfg(test)]
mod tests;
mod view;

pub use layout::popup_size;

use crate::locale;

#[derive(Debug, Clone)]
pub struct Calendar {
    pub(super) year: i32,
    pub(super) month: u32,
    pub(super) sunday_first: bool,
}

impl Calendar {
    pub fn now(sunday_first: bool) -> Self {
        let (year, month, _) = locale::today();
        Self {
            year,
            month,
            sunday_first,
        }
    }

    pub fn previous_month(&mut self) {
        if self.month == 1 {
            self.month = 12;
            self.year -= 1;
        } else {
            self.month -= 1;
        }
    }

    pub fn next_month(&mut self) {
        if self.month == 12 {
            self.month = 1;
            self.year += 1;
        } else {
            self.month += 1;
        }
    }

    pub fn jump_to_today(&mut self) {
        let (year, month, _) = locale::today();
        self.year = year;
        self.month = month;
    }
}
