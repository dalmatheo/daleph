use std::time::Instant;

pub(super) struct ScrollState {
    pub frame_dt: f32,
    pub y: f32,
    pub target_y: Option<f32>,
    pub last_frame: Option<Instant>,
}

impl ScrollState {
    pub(super) fn new() -> Self {
        Self {
            frame_dt: 1.0 / 144.0,
            y: 0.0,
            target_y: None,
            last_frame: None,
        }
    }

    pub(super) fn reset(&mut self) {
        self.y = 0.0;
        self.target_y = None;
        self.last_frame = None;
    }

    pub(super) fn advance(&mut self, now: Instant) -> Option<f32> {
        let target = self.target_y?;
        let dt = self
            .last_frame
            .map_or(self.frame_dt, |prev| {
                now.saturating_duration_since(prev).as_secs_f32()
            })
            .clamp(0.001, 0.05);
        self.last_frame = Some(now);

        let diff = target - self.y;
        if diff.abs() < 0.75 {
            self.y = target;
            self.target_y = None;
            self.last_frame = None;
        } else {
            self.y += diff * (1.0 - (-22.0 * dt).exp());
        }
        Some(self.y)
    }
}
