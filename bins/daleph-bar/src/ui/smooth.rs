use super::smooth_state::SmoothScrollState;
use crate::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::event::{self, Event};
use iced::mouse::{self, ScrollDelta};
use iced::window;
use iced::{Element, Length, Rectangle, Size};
use std::time::Instant;

pub(super) struct SmoothScroll<'a> {
    inner: Element<'a, Message>,
    pixels_per_line: f32,
}

struct EventCtx<'a, 'b> {
    layout: Layout<'a>,
    cursor: mouse::Cursor,
    renderer: &'a iced::Renderer,
    clipboard: &'a mut dyn Clipboard,
    shell: &'a mut Shell<'b, Message>,
    viewport: &'a Rectangle,
}

impl<'a> SmoothScroll<'a> {
    pub(super) fn new(inner: impl Into<Element<'a, Message>>, pixels_per_line: f32) -> Self {
        Self {
            inner: inner.into(),
            pixels_per_line: pixels_per_line.max(24.0),
        }
    }

    fn forward_event(
        &mut self,
        child: &mut Tree,
        event: Event,
        cursor: mouse::Cursor,
        ctx: &mut EventCtx<'_, '_>,
    ) -> event::Status {
        self.inner.as_widget_mut().on_event(
            child,
            event,
            ctx.layout,
            cursor,
            ctx.renderer,
            ctx.clipboard,
            ctx.shell,
            ctx.viewport,
        )
    }

    fn apply_redraw_step(
        &mut self,
        child: &mut Tree,
        state: &mut SmoothScrollState,
        now: Instant,
        ctx: &mut EventCtx<'_, '_>,
    ) {
        let (x, y) = state.take_decay_step(now);
        let synth = Event::Mouse(mouse::Event::WheelScrolled {
            delta: ScrollDelta::Pixels { x, y },
        });
        let cur = if ctx.cursor.is_over(ctx.layout.bounds()) {
            ctx.cursor
        } else {
            state.last_cursor
        };
        let _ = self.forward_event(child, synth, cur, ctx);
        if state.has_remaining() {
            ctx.shell.request_redraw(window::RedrawRequest::NextFrame);
        } else {
            state.last_frame = None;
        }
    }

    fn intercept_event(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        ctx: &mut EventCtx<'_, '_>,
    ) -> bool {
        let state = tree.state.downcast_mut::<SmoothScrollState>();
        match *event {
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: ScrollDelta::Lines { x, y },
            }) if ctx.cursor.is_over(ctx.layout.bounds()) => {
                let px = self.pixels_per_line;
                state.accumulate(x * px, y * px, ctx.cursor);
                ctx.shell.request_redraw(window::RedrawRequest::NextFrame);
                true
            }
            Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                state.cancel();
                false
            }
            Event::Window(window::Event::RedrawRequested(now)) if state.has_remaining() => {
                self.apply_redraw_step(&mut tree.children[0], state, now, ctx);
                false
            }
            _ => false,
        }
    }
}

impl<'a> Widget<Message, iced::Theme, iced::Renderer> for SmoothScroll<'a> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<SmoothScrollState>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(SmoothScrollState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.inner
            .as_widget()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.inner.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.inner
            .as_widget()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.inner.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        self.inner
            .as_widget_mut()
            .overlay(&mut tree.children[0], layout, renderer, translation)
    }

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
        let mut ctx = EventCtx {
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        };
        if self.intercept_event(tree, &event, &mut ctx) {
            return event::Status::Captured;
        }
        self.forward_event(&mut tree.children[0], event, cursor, &mut ctx)
    }
}
