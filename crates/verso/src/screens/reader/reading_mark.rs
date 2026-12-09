//! Temporary mid-page reading mark: a dot in the left or right margin placed by
//! long-pressing the margin, optionally dragged while holding, toggled off by
//! long-pressing on it, and auto-cleared when turning away from the page.
use super::*;
use crate::geom::Point;
use crate::page_layout::PageGeometry;
use crate::store::{MarginSide, ReadingMark};

/// Dot radius in millimetres (~2.2 mm diameter at 300 DPI).
const DOT_RADIUS_MM: f32 = 1.1;
/// Maximum distance from the text column to the dot centre, so wide margins
/// keep the dot close to the text rather than floating near the screen edge.
const DOT_TEXT_GAP_MM: f32 = 3.5;
/// Vertical hit slop for long-pressing an existing dot to remove it.
const TOGGLE_HIT_MM: f32 = 4.5;

#[derive(Clone, Copy, Debug)]
struct MarkTouch {
    side: MarginSide,
    dragging: bool,
}

#[derive(Default)]
pub(super) struct ReadingMarkState {
    pub mark: Option<ReadingMark>,
    touch: Option<MarkTouch>,
    /// True after a drag moved the mark; flushed on release or sleep/close.
    dirty: bool,
}

impl ReadingMarkState {
    /// Clears any active mark and persists the removal if one was set.
    pub fn clear(&mut self, persistence: &Writer) {
        self.touch = None;
        self.dirty = false;
        if self.mark.take().is_some() {
            persistence.save_reading_mark(None);
        }
    }

    /// Ends an active touch on sleep/close/quit and flushes any unsaved drag.
    pub fn stop_pending(&mut self, persistence: &Writer) {
        self.touch = None;
        if std::mem::take(&mut self.dirty) {
            persistence.save_reading_mark(self.mark.clone());
        }
    }

    /// Handles a touch continuation (`Move`, `End`, `Cancel`) while a margin
    /// long-press is active, and clears stale touch state on a fresh `Down`.
    /// Returns `true` when the gesture was consumed.
    pub fn handle_active_touch(
        &mut self,
        g: &Gesture,
        screen: Rect,
        geometry: &PageGeometry,
        page_position: Option<&Position>,
        persistence: &Writer,
        cx: &mut EventCx,
    ) -> bool {
        if matches!(g, Gesture::Down(_)) {
            self.stop_pending(persistence);
            return false;
        }
        let Some(mut touch) = self.touch else {
            return false;
        };
        match *g {
            Gesture::Move(p) => {
                if let Some(pos) = page_position {
                    let y_bp = y_to_bp(p.y, screen, geometry);
                    let moved = self.mark.as_ref().is_none_or(|m| m.side != touch.side || m.y_bp != y_bp);
                    self.mark = Some(ReadingMark { side: touch.side, y_bp, page_position: pos.clone() });
                    touch.dragging = true;
                    self.touch = Some(touch);
                    self.dirty = true;
                    if moved {
                        cx.redraw();
                    }
                }
            }
            Gesture::End(_) | Gesture::Cancel(_) => {
                let was_dragging = touch.dragging;
                self.touch = None;
                if std::mem::take(&mut self.dirty) {
                    persistence.save_reading_mark(self.mark.clone());
                }
                if was_dragging {
                    // Clean up the Fast-mode drag trail with a crisp Ui pass.
                    cx.redraw();
                }
            }
            _ => {}
        }
        true
    }

    /// Handles a `Gesture::LongPress` over a bare page. Returns `true` when
    /// the point fell in the left or right margin and placed or removed a mark.
    pub fn long_press(
        &mut self,
        p: Point,
        screen: Rect,
        geometry: &PageGeometry,
        page_position: &Position,
        persistence: &Writer,
        cx: &mut EventCx,
    ) -> bool {
        let Some(side) = margin_side(p, screen, geometry) else {
            return false;
        };
        let hit_existing = self.mark.as_ref().is_some_and(|m| {
            m.page_position == *page_position && m.side == side && {
                let c = dot_center(m, screen, geometry, cx.theme);
                (p.y - c.y).abs() <= cx.theme.mm(TOGGLE_HIT_MM)
            }
        });
        if hit_existing {
            self.mark = None;
        } else {
            let y_bp = y_to_bp(p.y, screen, geometry);
            self.mark = Some(ReadingMark { side, y_bp, page_position: page_position.clone() });
        }
        self.touch = Some(MarkTouch { side, dragging: false });
        self.dirty = false;
        persistence.save_reading_mark(self.mark.clone());
        cx.redraw();
        true
    }

    /// Draws the margin dot when the current page matches its saved position.
    pub fn draw(&self, cx: &mut DrawCx, screen: Rect, geometry: &PageGeometry, page_position: &Position) {
        if let Some(mark) = &self.mark
            && mark.page_position == *page_position
        {
            let t = cx.theme;
            let radius = dot_radius(t);
            let center = dot_center(mark, screen, geometry, t);
            cx.canvas.fill_circle(center.x as f32, center.y as f32, radius as f32, INK);
        }
        if let Some(touch) = self.touch
            && touch.dragging
        {
            let strip = margin_strip(touch.side, screen, geometry);
            cx.hint(strip, RefreshMode::Fast);
        }
    }
}

pub(super) fn dot_radius(t: &Theme) -> i32 {
    t.mm(DOT_RADIUS_MM).max(3)
}

pub(super) fn margin_side(p: Point, screen: Rect, geometry: &PageGeometry) -> Option<MarginSide> {
    let bottom = screen.h - geometry.bottom;
    if p.y < geometry.top || p.y > bottom || geometry.side <= 0 {
        return None;
    }
    if p.x < geometry.side {
        Some(MarginSide::Left)
    } else if p.x >= screen.w - geometry.side {
        Some(MarginSide::Right)
    } else {
        None
    }
}

fn margin_strip(side: MarginSide, screen: Rect, geometry: &PageGeometry) -> Rect {
    let h = (screen.h - geometry.top - geometry.bottom).max(0);
    let x = match side {
        MarginSide::Left => 0,
        MarginSide::Right => (screen.w - geometry.side).max(0),
    };
    Rect::new(x, geometry.top, geometry.side.max(0), h)
}

pub(super) fn y_to_bp(y: i32, screen: Rect, geometry: &PageGeometry) -> u16 {
    let top = geometry.top;
    let height = (screen.h - geometry.bottom - top).max(1);
    let clamped = (y - top).clamp(0, height);
    ((clamped as f32 / height as f32) * 10_000.0).round() as u16
}

pub(super) fn dot_center(mark: &ReadingMark, screen: Rect, geometry: &PageGeometry, t: &Theme) -> Point {
    let radius = dot_radius(t);
    let offset = (geometry.side / 2).min(t.mm(DOT_TEXT_GAP_MM));
    let x = match mark.side {
        MarginSide::Left => (geometry.side - offset).max(radius + 2),
        MarginSide::Right => (screen.w - geometry.side + offset).min(screen.w - radius - 2),
    };
    let top = geometry.top;
    let bottom = screen.h - geometry.bottom;
    let height = (bottom - top).max(1);
    let raw_y = top + ((mark.y_bp.min(10_000) as f32 / 10_000.0) * height as f32).round() as i32;
    let max_y = (bottom - radius).max(top + radius);
    let y = raw_y.clamp(top + radius, max_y);
    Point::new(x, y)
}

impl Reader {
    /// Restores the book's saved temporary reading mark on open.
    pub fn reading_mark(&mut self, mark: Option<ReadingMark>) {
        self.reading_mark.mark = mark;
    }

    pub(super) fn clear_reading_mark(&mut self) {
        self.reading_mark.clear(&self.persistence);
    }

    pub(super) fn reading_mark_touch(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        let geometry = self.page_geometry(cx.theme.dpi);
        let page_pos = self.shown.as_ref().filter(|p| p.dark == self.dark).map(|p| &p.position);
        self.reading_mark.handle_active_touch(g, self.screen, &geometry, page_pos, &self.persistence, cx)
    }

    pub(super) fn margin_long_press(&mut self, p: Point, cx: &mut EventCx) -> bool {
        if self.layout.busy() {
            return false;
        }
        let Some(page_pos) = self.shown.as_ref().filter(|p| p.dark == self.dark).map(|p| p.position.clone()) else {
            return false;
        };
        let geometry = self.page_geometry(cx.theme.dpi);
        self.reading_mark.long_press(p, self.screen, &geometry, &page_pos, &self.persistence, cx)
    }
}
