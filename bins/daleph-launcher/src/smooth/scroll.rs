use crate::app::Message;
use iced::advanced::layout::Layout;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::event::{self, Event};
use iced::mouse::{self, ScrollDelta};
use iced::window;
use iced::{Element, Rectangle};
use std::time::Instant;

pub struct SmoothScroll<'a> {
    inner: Element<'a, Message>,
    pixels_per_line: f32,
}

#[derive(Default)]
struct SmoothScrollState {
    remaining_y: f32,
    last_frame: Option<Instant>,
    last_cursor: mouse::Cursor,
}

impl SmoothScrollState {
    fn reset(&mut self) {
        self.remaining_y = 0.0;
        self.last_frame = None;
    }

    fn apply_wheel_impulse(&mut self, dy: f32, cursor: mouse::Cursor) -> f32 {
        if dy != 0.0 && dy.signum() != self.remaining_y.signum() {
            self.remaining_y = 0.0;
        }
        let initial = dy * 0.14;
        let rest = dy - initial;
        self.remaining_y = (self.remaining_y + rest).clamp(-1400.0, 1400.0);
        self.last_cursor = cursor;
        self.last_frame = Some(Instant::now());
        initial
    }

    fn advance_glide(&mut self, now: Instant) -> f32 {
        let dt = self
            .last_frame
            .map_or(1.0 / 144.0, |prev| {
                now.saturating_duration_since(prev).as_secs_f32()
            })
            .clamp(0.001, 0.05);
        self.last_frame = Some(now);

        let factor = 1.0 - (-20.0 * dt).exp();
        if self.remaining_y.abs() < 0.25 {
            std::mem::take(&mut self.remaining_y)
        } else {
            let step = self.remaining_y * factor;
            self.remaining_y -= step;
            step
        }
    }
}

struct EventContext<'a, 'b> {
    layout: Layout<'a>,
    cursor: mouse::Cursor,
    renderer: &'a iced::Renderer,
    clipboard: &'a mut dyn Clipboard,
    shell: &'a mut Shell<'b, Message>,
    viewport: &'a Rectangle,
}

impl<'a> SmoothScroll<'a> {
    pub fn new(inner: impl Into<Element<'a, Message>>, pixels_per_line: f32) -> Self {
        Self {
            inner: inner.into(),
            pixels_per_line: pixels_per_line.max(24.0),
        }
    }

    fn dispatch_pixel_scroll(
        &mut self,
        child: &mut Tree,
        y: f32,
        cursor: mouse::Cursor,
        ctx: &mut EventContext<'_, '_>,
    ) {
        let synth = Event::Mouse(mouse::Event::WheelScrolled {
            delta: ScrollDelta::Pixels { x: 0.0, y },
        });
        let _ = self.inner.as_widget_mut().on_event(
            child,
            synth,
            ctx.layout,
            cursor,
            ctx.renderer,
            ctx.clipboard,
            ctx.shell,
            ctx.viewport,
        );
    }

    fn handle_wheel_lines(&mut self, tree: &mut Tree, y: f32, ctx: &mut EventContext<'_, '_>) {
        let state = tree.state.downcast_mut::<SmoothScrollState>();
        let initial = state.apply_wheel_impulse(y * self.pixels_per_line, ctx.cursor);
        self.dispatch_pixel_scroll(&mut tree.children[0], initial, ctx.cursor, ctx);
        ctx.shell.request_redraw(window::RedrawRequest::NextFrame);
    }

    fn handle_redraw(&mut self, tree: &mut Tree, now: Instant, ctx: &mut EventContext<'_, '_>) {
        let state = tree.state.downcast_mut::<SmoothScrollState>();
        if state.remaining_y.abs() == 0.0 {
            return;
        }
        let step_y = state.advance_glide(now);
        let scroll_cursor = if ctx.cursor.is_over(ctx.layout.bounds()) {
            ctx.cursor
        } else {
            state.last_cursor
        };
        let keep_going = state.remaining_y.abs() > 0.0;
        if !keep_going {
            state.last_frame = None;
        }
        self.dispatch_pixel_scroll(&mut tree.children[0], step_y, scroll_cursor, ctx);
        if keep_going {
            ctx.shell.request_redraw(window::RedrawRequest::NextFrame);
        }
    }

    fn process_event(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        ctx: &mut EventContext<'_, '_>,
    ) -> bool {
        match event {
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: ScrollDelta::Lines { y, .. },
            }) if ctx.cursor.is_over(ctx.layout.bounds()) => {
                self.handle_wheel_lines(tree, *y, ctx);
                return true;
            }
            Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                tree.state.downcast_mut::<SmoothScrollState>().reset();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                self.handle_redraw(tree, *now, ctx);
            }
            _ => {}
        }
        false
    }

    fn forward_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        ctx: EventContext<'_, '_>,
    ) -> event::Status {
        self.inner.as_widget_mut().on_event(
            &mut tree.children[0],
            event,
            ctx.layout,
            ctx.cursor,
            ctx.renderer,
            ctx.clipboard,
            ctx.shell,
            ctx.viewport,
        )
    }
}

impl<'a> Widget<Message, iced::Theme, iced::Renderer> for SmoothScroll<'a> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<SmoothScrollState>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(SmoothScrollState::default())
    }

    delegate_widget_methods!();

    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        let mut ctx = EventContext {
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        };
        if self.process_event(tree, &event, &mut ctx) {
            return event::Status::Captured;
        }
        self.forward_event(tree, event, ctx)
    }
}
