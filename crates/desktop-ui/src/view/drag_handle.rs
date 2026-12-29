//! Lets a drag start on top of buttons without breaking their clicks.

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

/// Wraps some buttons. A press released on them is still a click; a press that
/// leaves them publishes `on_grab`. Buttons capture the press, so `mouse_area`
/// never sees it.
pub(super) struct DragHandle<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    on_grab: Message,
}

impl<'a, Message, Theme, Renderer> DragHandle<'a, Message, Theme, Renderer> {
    pub(super) fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        on_grab: Message,
    ) -> Self {
        Self {
            content: content.into(),
            on_grab,
        }
    }
}

#[derive(Default)]
struct State {
    pressed: bool,
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for DragHandle<'_, Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        let state = tree.state.downcast_mut::<State>();
        let over = cursor.is_over(layout.bounds());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.pressed = over;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.pressed = false;
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if state.pressed && !over => {
                state.pressed = false;
                shell.publish(self.on_grab.clone());
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<DragHandle<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    fn from(handle: DragHandle<'a, Message, Theme, Renderer>) -> Self {
        Element::new(handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::clipboard;
    use iced::widget::{button, space};
    use iced::{Point, Theme};

    #[derive(Debug, Clone, PartialEq)]
    enum Sent {
        Click,
        Grab,
    }

    const PRESS: Event = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    const RELEASE: Event = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    const INSIDE: Point = Point::new(5.0, 5.0);
    const OUTSIDE: Point = Point::new(200.0, 5.0);

    fn moved(position: Point) -> Event {
        Event::Mouse(mouse::Event::CursorMoved { position })
    }

    /// Sends the events to a handle around one 20 x 20 button.
    fn send(events: &[(Event, Point)]) -> Vec<Sent> {
        let content = button(space().width(20).height(20))
            .padding(0)
            .on_press(Sent::Click);
        let mut handle: Element<'_, Sent, Theme, ()> = DragHandle::new(content, Sent::Grab).into();
        let mut tree = Tree::new(&handle);
        let limits = layout::Limits::new(Size::ZERO, Size::new(300.0, 300.0));
        let node = handle.as_widget_mut().layout(&mut tree, &(), &limits);
        let viewport = Rectangle::with_size(Size::new(300.0, 300.0));

        let mut sent = Vec::new();
        for (event, position) in events {
            handle.as_widget_mut().update(
                &mut tree,
                event,
                Layout::new(&node),
                mouse::Cursor::Available(*position),
                &(),
                &mut clipboard::Null,
                &mut Shell::new(&mut sent),
                &viewport,
            );
        }
        sent
    }

    #[test]
    fn a_click_on_a_button_is_not_a_drag() {
        let events = [
            (PRESS, INSIDE),
            (RELEASE, INSIDE),
            (moved(OUTSIDE), OUTSIDE),
        ];
        assert_eq!(send(&events), vec![Sent::Click]);
    }

    #[test]
    fn leaving_the_buttons_while_pressed_grabs_once() {
        let events = [
            (PRESS, INSIDE),
            (moved(OUTSIDE), OUTSIDE),
            (moved(INSIDE), INSIDE),
            (moved(OUTSIDE), OUTSIDE),
            (RELEASE, OUTSIDE),
        ];
        assert_eq!(send(&events), vec![Sent::Grab]);
    }

    #[test]
    fn a_press_from_somewhere_else_does_not_grab() {
        let events = [
            (PRESS, OUTSIDE),
            (moved(INSIDE), INSIDE),
            (moved(OUTSIDE), OUTSIDE),
            (RELEASE, OUTSIDE),
        ];
        assert!(send(&events).is_empty());
    }
}
