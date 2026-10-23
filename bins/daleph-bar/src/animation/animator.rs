#[cfg(test)]
use super::types::NOMINAL_FRAME;
use super::types::{AnimId, Easing, HoverId, HOVER_DURATION, MAX_FRAME_DT};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub(super) struct Entry {
    pub(super) progress: f32,
    pub(super) target: f32,
    duration_secs: f32,
    easing: Easing,
}

#[derive(Debug, Default)]
pub struct Animator {
    pub(super) entries: Vec<(AnimId, Entry)>,
    last_frame: Option<Instant>,
}

impl Animator {
    #[inline]
    pub(super) fn get(&self, id: AnimId) -> Option<&Entry> {
        self.entries
            .iter()
            .find_map(|(k, v)| (*k == id).then_some(v))
    }

    #[inline]
    fn get_mut(&mut self, id: AnimId) -> Option<&mut Entry> {
        self.entries
            .iter_mut()
            .find_map(|(k, v)| (*k == id).then_some(v))
    }

    pub fn set(&mut self, id: AnimId, target: f32, duration: Duration, easing: Easing) {
        let target = target.clamp(0.0, 1.0);
        let duration_secs = duration.as_secs_f32().max(0.001);
        if let Some(entry) = self.get_mut(id) {
            entry.target = target;
            entry.duration_secs = duration_secs;
            entry.easing = easing;
        } else if target != 0.0 {
            self.entries.push((
                id,
                Entry {
                    progress: 0.0,
                    target,
                    duration_secs,
                    easing,
                },
            ));
        }
    }

    pub fn set_immediate(&mut self, id: AnimId, value: f32) {
        let value = value.clamp(0.0, 1.0);
        if value == 0.0 {
            self.entries.retain(|(k, _)| *k != id);
            return;
        }
        let snapped = Entry {
            progress: value,
            target: value,
            duration_secs: 0.15,
            easing: Easing::Smoothstep,
        };
        if let Some(entry) = self.get_mut(id) {
            *entry = snapped;
        } else {
            self.entries.push((id, snapped));
        }
    }

    pub fn set_hover(&mut self, id: HoverId, hovered: bool) {
        self.set(
            AnimId::Hover(id),
            if hovered { 1.0 } else { 0.0 },
            HOVER_DURATION,
            Easing::Smoothstep,
        );
    }

    #[inline]
    pub fn value(&self, id: AnimId) -> f32 {
        self.get(id)
            .map_or(0.0, |entry| entry.easing.apply(entry.progress))
    }

    #[inline]
    pub fn hover(&self, id: HoverId) -> f32 {
        self.value(AnimId::Hover(id))
    }

    #[inline]
    pub fn is_animating(&self) -> bool {
        self.entries
            .iter()
            .any(|(_, entry)| entry.progress != entry.target)
    }

    fn reset_clock_if_idle(&mut self) {
        if !self.is_animating() {
            self.last_frame = None;
        }
    }

    pub fn clear_popup(&mut self) {
        self.entries.retain(|(id, _)| {
            !matches!(
                id,
                AnimId::Hover(
                    HoverId::CalendarPrevious
                        | HoverId::CalendarNext
                        | HoverId::CalendarTitle
                        | HoverId::TrayMenuItem(_)
                )
            )
        });
        self.reset_clock_if_idle();
    }

    pub fn fade_out_bar_hovers(&mut self) {
        for (id, entry) in &mut self.entries {
            if matches!(
                id,
                AnimId::Hover(
                    HoverId::Clock | HoverId::System | HoverId::Workspace(_) | HoverId::TrayItem(_)
                )
            ) {
                entry.target = 0.0;
                entry.duration_secs = HOVER_DURATION.as_secs_f32();
                entry.easing = Easing::Smoothstep;
            }
        }
    }

    pub fn clear_tray_items(&mut self) {
        self.entries.retain(|(id, _)| {
            !matches!(
                id,
                AnimId::Hover(HoverId::TrayItem(_)) | AnimId::TrayOpen(_)
            )
        });
        self.reset_clock_if_idle();
    }

    pub fn clear_workspaces(&mut self) {
        self.entries.retain(|(id, _)| {
            !matches!(
                id,
                AnimId::WorkspaceActive(_) | AnimId::WorkspaceOccupied(_)
            )
        });
        self.reset_clock_if_idle();
    }

    pub fn tick_with_nominal(&mut self, now: Instant, nominal_frame: Duration) {
        let elapsed = self.last_frame.map_or(nominal_frame, |last| {
            now.saturating_duration_since(last).min(MAX_FRAME_DT)
        });
        self.last_frame = Some(now);
        let dt = elapsed.as_secs_f32();

        for (_, entry) in &mut self.entries {
            advance_entry(entry, dt);
        }
        self.entries
            .retain(|(_, entry)| entry.progress != 0.0 || entry.target != 0.0);
        self.reset_clock_if_idle();
    }

    #[cfg(test)]
    pub fn tick(&mut self, now: Instant) {
        self.tick_with_nominal(now, NOMINAL_FRAME);
    }
}

fn advance_entry(entry: &mut Entry, dt: f32) {
    if entry.progress == entry.target {
        return;
    }
    let step = dt / entry.duration_secs;
    if entry.progress < entry.target {
        entry.progress = (entry.progress + step).min(entry.target);
    } else {
        entry.progress = (entry.progress - step).max(entry.target);
    }
}
