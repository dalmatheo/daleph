use iced::mouse;
use std::time::Instant;

#[derive(Default)]
pub(super) struct SmoothScrollState {
    remaining_x: f32,
    remaining_y: f32,
    pub(super) last_frame: Option<Instant>,
    pub(super) last_cursor: mouse::Cursor,
}

impl SmoothScrollState {
    pub(super) fn has_remaining(&self) -> bool {
        self.remaining_x.abs() > 0.0 || self.remaining_y.abs() > 0.0
    }

    pub(super) fn accumulate(&mut self, dx: f32, dy: f32, cursor: mouse::Cursor) {
        if dx != 0.0 && dx.signum() != self.remaining_x.signum() {
            self.remaining_x = 0.0;
        }
        if dy != 0.0 && dy.signum() != self.remaining_y.signum() {
            self.remaining_y = 0.0;
        }
        self.remaining_x = (self.remaining_x + dx).clamp(-1200.0, 1200.0);
        self.remaining_y = (self.remaining_y + dy).clamp(-1200.0, 1200.0);
        self.last_cursor = cursor;
    }

    pub(super) fn cancel(&mut self) {
        self.remaining_x = 0.0;
        self.remaining_y = 0.0;
        self.last_frame = None;
    }

    pub(super) fn take_decay_step(&mut self, now: Instant) -> (f32, f32) {
        let dt = self
            .last_frame
            .map_or(1.0 / 120.0, |prev| {
                now.saturating_duration_since(prev).as_secs_f32()
            })
            .clamp(0.001, 0.05);
        self.last_frame = Some(now);
        let factor = 1.0 - (-18.0 * dt).exp();
        (
            decay_axis(&mut self.remaining_x, factor),
            decay_axis(&mut self.remaining_y, factor),
        )
    }
}

fn decay_axis(remaining: &mut f32, factor: f32) -> f32 {
    if remaining.abs() < 0.35 {
        std::mem::take(remaining)
    } else {
        let step = *remaining * factor;
        *remaining -= step;
        step
    }
}
