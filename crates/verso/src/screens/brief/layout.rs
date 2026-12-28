//! Pagination and row geometry for `BriefScreen`.
//!
//! Flattens `BriefIndex::sections` into visual slots (section headers and
//! article cards) and packs them onto fixed-height pages without scrolling and
//! without leaving an orphaned section header at the bottom of a page.

use crate::brief::model::{BriefIndex, BriefItem, Severity};
use crate::ui::theme::Theme;
use verso_core::geom::Rect;

/// One laid-out element on a page.
#[derive(Clone, Debug)]
pub(super) enum PageRow {
    SectionHeader { title: String, rect: Rect },
    Item { item: BriefItem, rect: Rect },
}

/// Height of a section header row in millimeters.
const SECTION_H_MM: f32 = 8.0;
/// Height of an item card with a summary line, in millimeters.
const ITEM_SUMMARY_H_MM: f32 = 22.0;
/// Height of an item card without a summary line, in millimeters.
const ITEM_COMPACT_H_MM: f32 = 15.0;
/// Vertical gap between a section's last item and the next section header.
const SECTION_GAP_MM: f32 = 2.5;

fn item_height(item: &BriefItem, t: &Theme) -> i32 {
    if item.summary.trim().is_empty() {
        t.mm(ITEM_COMPACT_H_MM).max(t.row)
    } else {
        t.mm(ITEM_SUMMARY_H_MM).max(t.row2 + t.mm(4.0))
    }
}

/// Packs all non-empty sections of `index` into pages fitting inside `area`.
/// Guarantees that a section header is never orphaned at the bottom of a page:
/// if the header + its first item don't fit on the current page, both move to
/// the next page.
pub(super) fn paginate(index: &BriefIndex, area: Rect, t: &Theme) -> Vec<Vec<PageRow>> {
    let header_h = t.mm(SECTION_H_MM).max(t.mm(6.5));
    let section_gap = t.mm(SECTION_GAP_MM);
    let mut pages: Vec<Vec<PageRow>> = Vec::new();
    let mut cur: Vec<PageRow> = Vec::new();
    let mut y = area.y;

    let flush = |pages: &mut Vec<Vec<PageRow>>, cur: &mut Vec<PageRow>, y: &mut i32| {
        if !cur.is_empty() {
            pages.push(std::mem::take(cur));
            *y = area.y;
        }
    };

    for section in &index.sections {
        if section.items.is_empty() {
            continue;
        }
        let first_h = item_height(&section.items[0], t);
        let top_pad = if cur.is_empty() { 0 } else { section_gap };
        if !cur.is_empty() && y + top_pad + header_h + first_h > area.bottom() {
            flush(&mut pages, &mut cur, &mut y);
        } else {
            y += top_pad;
        }
        let header_rect = Rect::new(area.x, y, area.w, header_h);
        cur.push(PageRow::SectionHeader { title: section.title.clone(), rect: header_rect });
        y += header_h;

        for item in &section.items {
            let h = item_height(item, t);
            if !cur.is_empty() && y + h > area.bottom() {
                flush(&mut pages, &mut cur, &mut y);
            }
            let rect = Rect::new(area.x, y, area.w, h.min(area.bottom() - y).max(1));
            cur.push(PageRow::Item { item: item.clone(), rect });
            y += h;
        }
    }

    flush(&mut pages, &mut cur, &mut y);
    if pages.is_empty() {
        pages.push(Vec::new());
    }
    pages
}

/// Whether `item` should render with a left accent bar and badge.
pub(super) fn is_alert(item: &BriefItem) -> bool {
    item.severity.is_some_and(Severity::is_alert)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brief::model::BriefSection;

    fn item(id: &str, summary: &str) -> BriefItem {
        BriefItem {
            id: id.into(),
            title: format!("Title {id}"),
            source: "Source".into(),
            published_at: "2026-12-24T06:00:00Z".into(),
            severity: None,
            summary: summary.into(),
            article_path: format!("/articles/{id}.md"),
        }
    }

    #[test]
    fn paginate_never_orphans_section_headers() {
        let t = Theme::for_dpi(300);
        let area = Rect::new(40, 120, 1192, 1300);
        let index = BriefIndex {
            generated_at: "2026-12-24T06:00:00Z".into(),
            sections: vec![
                BriefSection {
                    id: "security".into(),
                    title: "Security & Homelab".into(),
                    items: (0..5).map(|i| item(&format!("sec-{i}"), "Summary line.")).collect(),
                },
                BriefSection {
                    id: "tech".into(),
                    title: "Tech & Software".into(),
                    items: (0..5).map(|i| item(&format!("tech-{i}"), "Another summary.")).collect(),
                },
            ],
        };
        let pages = paginate(&index, area, &t);
        assert!(pages.len() >= 2, "expected multiple pages");
        for (p, rows) in pages.iter().enumerate() {
            assert!(
                !matches!(rows.last(), Some(PageRow::SectionHeader { .. })),
                "page {p} ended with an orphaned section header"
            );
            for row in rows {
                let r = match row {
                    PageRow::SectionHeader { rect, .. } | PageRow::Item { rect, .. } => *rect,
                };
                assert!(r.bottom() <= area.bottom(), "row overflowed page {p}");
            }
        }
    }
}
