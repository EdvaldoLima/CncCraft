//! How the 2D view follows a scroll: a mouse wheel zooms, two fingers on a trackpad move the view
//! (#79). Zooming on a trackpad is the pinch or ⌘ + scroll, which egui hands over as a zoom of
//! its own (`InputState::zoom_delta`), apart from the scroll.

use egui::{Event, MouseWheelUnit, Vec2};

/// What a frame's scroll does to the view.
#[derive(Debug, PartialEq)]
pub(crate) struct ScrollMove {
    /// The factor to zoom by, about the pointer.
    pub zoom: f32,
    /// How far to move the drawing (points).
    pub pan: Vec2,
}

/// Which kind of device scrolled this frame: `Some(true)` a mouse wheel (it scrolls in lines or
/// pages), `Some(false)` a trackpad, `None` when nothing scrolled. A mouse that scrolls smoothly in
/// points (a Magic Mouse) counts as a trackpad: it is stroked like one.
pub(super) fn wheel_scrolled(events: &[Event]) -> Option<bool> {
    events.iter().rev().find_map(|e| match e {
        Event::MouseWheel { unit, .. } => Some(*unit != MouseWheelUnit::Point),
        _ => None,
    })
}

/// What the smoothed scroll of a frame (`InputState::smooth_scroll_delta`) does. A wheel zooms
/// with its turns and moves sideways with a sideways scroll (a tilting wheel, or ⇧ + wheel); a
/// trackpad's two fingers move the drawing both ways, as they move.
pub(crate) fn scroll_move(scroll: Vec2, wheel: bool) -> ScrollMove {
    if wheel {
        ScrollMove { zoom: (scroll.y * 0.003).exp(), pan: Vec2::new(scroll.x, 0.0) }
    } else {
        ScrollMove { zoom: 1.0, pan: scroll }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel(unit: MouseWheelUnit) -> Event {
        Event::MouseWheel { unit, delta: Vec2::new(0.0, 1.0), modifiers: egui::Modifiers::NONE }
    }

    #[test]
    fn a_wheel_scrolls_in_lines_a_trackpad_in_points() {
        assert_eq!(wheel_scrolled(&[wheel(MouseWheelUnit::Line)]), Some(true));
        assert_eq!(wheel_scrolled(&[wheel(MouseWheelUnit::Page)]), Some(true));
        assert_eq!(wheel_scrolled(&[wheel(MouseWheelUnit::Point)]), Some(false));
        assert_eq!(wheel_scrolled(&[Event::PointerGone]), None, "no scroll this frame: the device seen last still counts");
        assert_eq!(wheel_scrolled(&[wheel(MouseWheelUnit::Line), wheel(MouseWheelUnit::Point)]), Some(false), "the last one counts");
    }

    #[test]
    fn two_fingers_move_the_view_both_ways_and_a_wheel_zooms() {
        assert_eq!(scroll_move(Vec2::new(12.0, -30.0), false), ScrollMove { zoom: 1.0, pan: Vec2::new(12.0, -30.0) });
        let turned = scroll_move(Vec2::new(0.0, 50.0), true);
        assert!(turned.zoom > 1.0 && turned.pan == Vec2::ZERO, "{turned:?}");
        assert!(scroll_move(Vec2::new(0.0, -50.0), true).zoom < 1.0);
        assert_eq!(scroll_move(Vec2::new(40.0, 0.0), true), ScrollMove { zoom: 1.0, pan: Vec2::new(40.0, 0.0) }, "⇧ + wheel moves sideways");
        assert_eq!(scroll_move(Vec2::ZERO, false), ScrollMove { zoom: 1.0, pan: Vec2::ZERO });
    }
}
