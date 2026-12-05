//! A bubble pinned next to a control (the first-run tour). Unlike iced's tooltip it is always open while
//! wrapped, and clicks reach its own buttons (Next, Skip).
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

/// Which side of the control the bubble sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Below,
    Above,
}

/// Space kept between the bubble and the window edge.
const EDGE: f32 = 12.0;

pub struct Coach<'a, Message> {
    content: Element<'a, Message>,
    bubble: Element<'a, Message>,
    side: Side,
    gap: f32,
}

pub fn coach<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    bubble: impl Into<Element<'a, Message>>,
    side: Side,
    gap: f32,
) -> Coach<'a, Message> {
    Coach { content: content.into(), bubble: bubble.into(), side, gap }
}

/// Where the bubble goes: centred on the control, on `side`, kept `EDGE` inside the window.
pub fn place(control: Rectangle, bubble: Size, window: Size, side: Side, gap: f32) -> Point {
    let max_x = (window.width - bubble.width - EDGE).max(EDGE);
    let x = (control.x + (control.width - bubble.width) / 2.0).clamp(EDGE, max_x);
    let y = match side {
        Side::Below => control.y + control.height + gap,
        Side::Above => control.y - bubble.height - gap,
    };
    let max_y = (window.height - bubble.height - EDGE).max(EDGE);
    Point::new(x, y.clamp(EDGE, max_y))
}

impl<'a, Message> Widget<Message, Theme, Renderer> for Coach<'a, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.bubble)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.content.as_widget(), self.bubble.as_widget()]);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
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
        self.content.as_widget_mut().update(&mut tree.children[0], event, layout, cursor, renderer, clipboard, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn widget::Operation) {
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let mut children = tree.children.iter_mut();
        let content = self.content.as_widget_mut().overlay(children.next()?, layout, renderer, viewport, translation);
        let bounds = layout.bounds();
        let bubble = overlay::Element::new(Box::new(Bubble {
            control: Rectangle { x: bounds.x + translation.x, y: bounds.y + translation.y, ..bounds },
            bubble: &mut self.bubble,
            tree: children.next()?,
            side: self.side,
            gap: self.gap,
        }));
        Some(overlay::Group::with_children(content.into_iter().chain(Some(bubble)).collect()).overlay())
    }
}

struct Bubble<'a, 'b, Message> {
    control: Rectangle,
    bubble: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
    side: Side,
    gap: f32,
}

impl<Message> overlay::Overlay<Message, Theme, Renderer> for Bubble<'_, '_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let node = self.bubble.as_widget_mut().layout(self.tree, renderer, &layout::Limits::new(Size::ZERO, bounds));
        let at = place(self.control, node.size(), bounds, self.side, self.gap);
        node.move_to(at)
    }

    fn draw(&self, renderer: &mut Renderer, theme: &Theme, style: &renderer::Style, layout: Layout<'_>, cursor: mouse::Cursor) {
        self.bubble.as_widget().draw(self.tree, renderer, theme, style, layout, cursor, &layout.bounds());
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let bounds = layout.bounds();
        self.bubble.as_widget_mut().update(self.tree, event, layout, cursor, renderer, clipboard, shell, &bounds);
    }

    fn mouse_interaction(&self, layout: Layout<'_>, cursor: mouse::Cursor, renderer: &Renderer) -> mouse::Interaction {
        self.bubble.as_widget().mouse_interaction(self.tree, layout, cursor, &layout.bounds(), renderer)
    }
}

impl<'a, Message: 'a> From<Coach<'a, Message>> for Element<'a, Message> {
    fn from(c: Coach<'a, Message>) -> Self {
        Element::new(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_is_centred_on_its_control_and_kept_inside_the_window() {
        let window = Size::new(1280.0, 800.0);
        let bubble = Size::new(300.0, 120.0);
        // Centred under a control in the middle.
        let p = place(Rectangle::new(Point::new(500.0, 20.0), Size::new(100.0, 32.0)), bubble, window, Side::Below, 10.0);
        assert_eq!(p, Point::new(400.0, 62.0));
        // A control at the right edge (the account button): the bubble slides left to stay on screen.
        let p = place(Rectangle::new(Point::new(1230.0, 20.0), Size::new(32.0, 32.0)), bubble, window, Side::Below, 10.0);
        assert_eq!(p.x, 1280.0 - 300.0 - EDGE);
        // Above a control near the bottom (the player capsule's lyrics button).
        let p = place(Rectangle::new(Point::new(600.0, 720.0), Size::new(32.0, 32.0)), bubble, window, Side::Above, 10.0);
        assert_eq!(p.y, 720.0 - 120.0 - 10.0);
    }
}
