//! Temporary mid-page reading mark: margin long-press, drag, toggle, draw and
//! auto-clear on page turn.

use super::*;
use crate::geom::Point;
use crate::gfx::{Canvas, IconRenderer, TextRenderer};
use crate::screens::reader::reading_mark::dot_center;
use crate::store::{MarginSide, ReadingMark};

fn ready_reader(name: &str) -> (Reader, std::sync::mpsc::Receiver<Command>, Theme) {
    let (mut r, commands) = test_reader(name);
    let theme = Theme::for_dpi(150);
    r.pages = 10;
    r.layout = LayoutState::Idle { trying: false };
    r.target = 5;
    r.shown = Some(test_page(1, 5));
    r.cache.insert(test_page(1, 5), (5, 0));
    r.cache.insert(test_page(1, 6), (5, 0));
    (r, commands, theme)
}

#[test]
fn margin_long_press_places_drags_draws_and_toggles_dot() {
    let (mut r, commands, theme) = ready_reader("reading-mark-basic");
    let geometry = r.page_geometry(theme.dpi);
    let left_p = Point::new(geometry.side / 2, 320);

    // Long-press in the left margin places a dot without starting selection.
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(left_p), cx);
        r.on_gesture(Gesture::LongPress(left_p), cx);
        r.on_gesture(Gesture::End(left_p), cx);
        assert!(*cx.needs_redraw);
    });
    assert!(commands.try_iter().all(|c| !matches!(c, Command::Select { .. })));
    let placed = r.reading_mark.mark.clone().expect("dot should be placed");
    assert_eq!(placed.side, MarginSide::Left);
    assert_eq!(placed.page_position, Position("page-5".into()));

    // Drawing paints the dot at its computed center on the matching page.
    let center = dot_center(&placed, r.screen, &geometry, &theme);
    let (mut canvas, mut text, mut icons) = (Canvas::new(600, 800), TextRenderer::new(), IconRenderer::default());
    let mut hints = vec![];
    r.draw(&mut DrawCx::new(&mut canvas, &mut text, &mut icons, &theme, &mut hints));
    assert_eq!(canvas.gray_data()[(center.y * 600 + center.x) as usize], INK);
    assert!(hints.is_empty());

    // Long-press in the right margin moves the dot; dragging shifts it with Fast hint.
    let right_start = Point::new(r.screen.w - geometry.side / 2, 420);
    let right_drag = Point::new(r.screen.w - geometry.side / 2, 540);
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(right_start), cx);
        r.on_gesture(Gesture::LongPress(right_start), cx);
        r.on_gesture(Gesture::Move(right_drag), cx);
    });
    let dragged = r.reading_mark.mark.clone().expect("dot should follow drag");
    assert_eq!(dragged.side, MarginSide::Right);
    assert!(dragged.y_bp > placed.y_bp);

    let mut drag_hints = vec![];
    r.draw(&mut DrawCx::new(&mut canvas, &mut text, &mut icons, &theme, &mut drag_hints));
    assert!(drag_hints.iter().any(|u| u.mode == RefreshMode::Fast));

    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::End(right_drag), cx);
        assert!(*cx.needs_redraw);
    });

    // Long-press inside the text column does not move the dot (routes to selection).
    let text_p = Point::new(300, 260);
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(text_p), cx);
        r.on_gesture(Gesture::LongPress(text_p), cx);
        r.on_gesture(Gesture::End(text_p), cx);
    });
    assert_eq!(r.reading_mark.mark.as_ref(), Some(&dragged));
    assert!(commands.try_iter().any(|c| matches!(c, Command::Select { .. })));

    // Long-pressing near the existing dot removes it.
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(right_drag), cx);
        r.on_gesture(Gesture::LongPress(right_drag), cx);
        r.on_gesture(Gesture::End(right_drag), cx);
    });
    assert!(r.reading_mark.mark.is_none());

    remove_store("reading-mark-basic");
}

#[test]
fn page_turn_auto_clears_reading_mark_and_persists() {
    let (mut r, _commands, theme) = ready_reader("reading-mark-clear");
    let geometry = r.page_geometry(theme.dpi);
    let left_p = Point::new(geometry.side / 2, 400);

    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(left_p), cx);
        r.on_gesture(Gesture::LongPress(left_p), cx);
        r.on_gesture(Gesture::End(left_p), cx);
    });
    r.flush_position().expect("flush saved mark");
    let saved = r.store.book("book").reading_mark.expect("mark saved in BookState");
    assert_eq!(saved.side, MarginSide::Left);
    assert_eq!(saved.page_position, Position("page-5".into()));

    // Turning forward to page 6 auto-clears the mark in memory and on disk.
    tap_at(&mut r, &theme, Point::new(500, 400));
    assert_eq!(r.shown.as_ref().unwrap().number, 6);
    assert!(r.reading_mark.mark.is_none());
    r.flush_position().expect("flush cleared mark");
    assert!(r.store.book("book").reading_mark.is_none());

    // Restoring a mark whose page_position doesn't match the shown page draws nothing.
    r.reading_mark(Some(ReadingMark { side: MarginSide::Left, y_bp: 5000, page_position: Position("page-5".into()) }));
    let center = dot_center(r.reading_mark.mark.as_ref().unwrap(), r.screen, &geometry, &theme);
    let (mut canvas, mut text, mut icons) = (Canvas::new(600, 800), TextRenderer::new(), IconRenderer::default());
    let mut hints = vec![];
    r.draw(&mut DrawCx::new(&mut canvas, &mut text, &mut icons, &theme, &mut hints));
    assert_eq!(canvas.gray_data()[(center.y * 600 + center.x) as usize], 255);

    remove_store("reading-mark-clear");
}
