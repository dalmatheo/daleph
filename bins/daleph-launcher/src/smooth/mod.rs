macro_rules! delegate_widget_methods {
    () => {
        fn children(&self) -> Vec<iced::advanced::widget::Tree> {
            vec![iced::advanced::widget::Tree::new(&self.inner)]
        }

        fn diff(&self, tree: &mut iced::advanced::widget::Tree) {
            tree.diff_children(std::slice::from_ref(&self.inner));
        }

        fn size(&self) -> iced::Size<iced::Length> {
            self.inner.as_widget().size()
        }

        fn size_hint(&self) -> iced::Size<iced::Length> {
            self.inner.as_widget().size_hint()
        }

        fn layout(
            &self,
            tree: &mut iced::advanced::widget::Tree,
            renderer: &iced::Renderer,
            limits: &iced::advanced::layout::Limits,
        ) -> iced::advanced::layout::Node {
            self.inner
                .as_widget()
                .layout(&mut tree.children[0], renderer, limits)
        }

        fn draw(
            &self,
            tree: &iced::advanced::widget::Tree,
            renderer: &mut iced::Renderer,
            theme: &iced::Theme,
            style: &iced::advanced::renderer::Style,
            layout: iced::advanced::layout::Layout<'_>,
            cursor: iced::mouse::Cursor,
            viewport: &iced::Rectangle,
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
            tree: &mut iced::advanced::widget::Tree,
            layout: iced::advanced::layout::Layout<'_>,
            renderer: &iced::Renderer,
            operation: &mut dyn iced::advanced::widget::Operation,
        ) {
            self.inner
                .as_widget()
                .operate(&mut tree.children[0], layout, renderer, operation);
        }

        fn mouse_interaction(
            &self,
            tree: &iced::advanced::widget::Tree,
            layout: iced::advanced::layout::Layout<'_>,
            cursor: iced::mouse::Cursor,
            viewport: &iced::Rectangle,
            renderer: &iced::Renderer,
        ) -> iced::mouse::Interaction {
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
            tree: &'b mut iced::advanced::widget::Tree,
            layout: iced::advanced::layout::Layout<'_>,
            renderer: &iced::Renderer,
            translation: iced::Vector,
        ) -> Option<
            iced::advanced::overlay::Element<'b, crate::app::Message, iced::Theme, iced::Renderer>,
        > {
            self.inner
                .as_widget_mut()
                .overlay(&mut tree.children[0], layout, renderer, translation)
        }
    };
}

mod keys;
mod numpad;
mod scroll;
#[cfg(test)]
mod tests;

pub use keys::KeyInterceptor;
pub use scroll::SmoothScroll;
