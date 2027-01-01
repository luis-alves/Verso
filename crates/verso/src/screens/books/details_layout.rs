//! Structured block layout, pagination, and rendering for the Book Details sheet.
//!
//! Draws a bold serif title header, uppercase section labels with hairline
//! dividers, muted key labels paired with dark values (with hanging-indent
//! wrapping), a compact 2-column reading-stats grid on wider screens, and
//! serif prose paragraphs for the inline synopsis.
use crate::gfx::{Family, HAlign, TextRenderer, TextStyle, Weight};
use crate::i18n::L10n;
use crate::ui::theme::{INK, INK2, INK3, LINE, Theme};
use crate::ui::widget::DrawCx;
use verso_core::geom::Rect;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum DetailBlock {
    Header { title: String, author: String, series: Option<String> },
    Section { title: String, divider: bool },
    KeyValue { label: String, value: String },
    StatGrid(Vec<(String, String)>),
    Prose(String),
    Note(String),
}

/// Splits a localized `"Label: Value"` string at the first ASCII or fullwidth
/// colon, keeping the colon with the label so existing translations work as-is.
pub(super) fn split_label_value(formatted: &str) -> (String, String) {
    if let Some((pos, ch)) = formatted.char_indices().find(|&(_, c)| c == ':' || c == '：') {
        let split = pos + ch.len_utf8();
        (formatted[..split].to_owned(), formatted[split..].trim_start().to_owned())
    } else {
        (String::new(), formatted.to_owned())
    }
}

struct Styles {
    title: TextStyle,
    author: TextStyle,
    series: TextStyle,
    section: TextStyle,
    label: TextStyle,
    value: TextStyle,
    prose: TextStyle,
    note: TextStyle,
    header_author_gap: i32,
    header_series_gap: i32,
    header_pad_bottom: i32,
    header_after_divider: i32,
    section_pad_top: i32,
    section_after_divider: i32,
    section_pad_bottom: i32,
    row_gap: i32,
    col_gap: i32,
    prose_gap: i32,
    two_col_min_w: i32,
}

impl Styles {
    fn for_theme(t: &Theme) -> Self {
        Self {
            title: t.title.gray(INK),
            author: t.body.gray(INK2),
            series: t.small.gray(INK3),
            section: t.section.gray(INK3),
            label: t.small.gray(INK3),
            value: t.small.gray(INK),
            prose: TextStyle::new(t.body.size, Weight::Regular, Family::Serif).gray(INK2),
            note: t.small.gray(INK2),
            header_author_gap: t.mm(1.0),
            header_series_gap: t.mm(0.5),
            header_pad_bottom: t.mm(2.4),
            header_after_divider: t.mm(2.2),
            section_pad_top: t.mm(2.0),
            section_after_divider: t.mm(2.2),
            section_pad_bottom: t.mm(1.0),
            row_gap: t.mm(0.7),
            col_gap: t.mm(3.5),
            prose_gap: t.mm(2.0),
            two_col_min_w: t.mm(85.0),
        }
    }

    fn two_col(&self, width: i32) -> bool {
        width >= self.two_col_min_w
    }

    fn col_width(&self, width: i32) -> i32 {
        if self.two_col(width) { (width - self.col_gap) / 2 } else { width }
    }
}

fn measure_wrapped(text: &mut TextRenderer, s: &str, style: TextStyle, width: i32) -> i32 {
    if s.is_empty() {
        return 0;
    }
    text.measure(s, style, Some(width.max(1) as f32)).1.ceil() as i32
}

fn measure_kv(text: &mut TextRenderer, s: &Styles, label: &str, value: &str, width: i32) -> i32 {
    if label.is_empty() {
        return measure_wrapped(text, value, s.value, width) + s.row_gap;
    }
    let prefix = format!("{label} ");
    let lw = text.width(&prefix, s.label).ceil() as i32;
    let line_h = s.label.line_height().ceil() as i32;
    if lw <= width * 2 / 5 {
        let vh = measure_wrapped(text, value, s.value, (width - lw).max(1));
        vh.max(line_h) + s.row_gap
    } else {
        let lh = measure_wrapped(text, label, s.label, width);
        let vh = measure_wrapped(text, value, s.value, width);
        lh + vh + s.row_gap
    }
}

fn measure_stat_row(
    text: &mut TextRenderer,
    s: &Styles,
    left: &(String, String),
    right: Option<&(String, String)>,
    width: i32,
) -> i32 {
    let cw = s.col_width(width);
    let lh = measure_kv(text, s, &left.0, &left.1, cw);
    let rh = right.map_or(0, |r| measure_kv(text, s, &r.0, &r.1, cw));
    lh.max(rh)
}

fn measure_block(text: &mut TextRenderer, s: &Styles, block: &DetailBlock, width: i32) -> i32 {
    match block {
        DetailBlock::Header { title, author, series } => {
            let mut h = measure_wrapped(text, title, s.title, width);
            if !author.is_empty() {
                h += s.header_author_gap + measure_wrapped(text, author, s.author, width);
            }
            if let Some(series) = series.as_deref().filter(|v| !v.is_empty()) {
                h += s.header_series_gap + measure_wrapped(text, series, s.series, width);
            }
            h + s.header_pad_bottom + s.header_after_divider
        }
        DetailBlock::Section { divider, .. } => {
            let top = if *divider { s.section_pad_top + s.section_after_divider } else { 0 };
            top + s.section.line_height().ceil() as i32 + s.section_pad_bottom
        }
        DetailBlock::KeyValue { label, value } => measure_kv(text, s, label, value, width),
        DetailBlock::StatGrid(items) => {
            let step = if s.two_col(width) { 2 } else { 1 };
            items.chunks(step).map(|row| measure_stat_row(text, s, &row[0], row.get(1), width)).sum()
        }
        DetailBlock::Prose(p) => measure_wrapped(text, p, s.prose, width) + s.prose_gap,
        DetailBlock::Note(n) => measure_wrapped(text, n, s.note, width) + s.row_gap,
    }
}

/// Finds the longest char-boundary prefix of `rest` whose rendered height fits
/// in `max_h`, snapping back to whitespace when doing so keeps at least half
/// the slice so words stay whole across page breaks.
fn fit_prose_prefix(text: &mut TextRenderer, rest: &str, style: TextStyle, width: i32, max_h: i32) -> usize {
    let boundaries: Vec<usize> = rest.char_indices().map(|(i, _)| i).chain(std::iter::once(rest.len())).collect();
    let mut low = 1;
    let mut high = boundaries.len() - 1;
    while low < high {
        let mid = (low + high).div_ceil(2);
        if text.measure(&rest[..boundaries[mid]], style, Some(width.max(1) as f32)).1 <= max_h as f32 {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    let mut end = boundaries[low];
    if end < rest.len()
        && let Some((ws, ch)) = rest[..end].char_indices().rev().find(|(_, c)| c.is_whitespace())
        && ws >= end / 2
    {
        end = ws + ch.len_utf8();
    }
    end
}

fn min_follow_height(text: &mut TextRenderer, s: &Styles, block: &DetailBlock, width: i32) -> i32 {
    match block {
        DetailBlock::Prose(_) => s.prose.line_height().ceil() as i32 * 2,
        DetailBlock::StatGrid(items) => match items.first() {
            Some(first) => measure_stat_row(text, s, first, if s.two_col(width) { items.get(1) } else { None }, width),
            None => 0,
        },
        other => measure_block(text, s, other, width),
    }
}

/// Breaks `blocks` into pages that fit inside `area`, avoiding orphaned section
/// headings and leading dividers on new pages.
pub(super) fn paginate(
    blocks: &[DetailBlock],
    text: &mut TextRenderer,
    t: &Theme,
    area: Rect,
    _l10n: L10n,
) -> Vec<Vec<DetailBlock>> {
    let s = Styles::for_theme(t);
    let width = area.w.max(1);
    let page_h = area.h.max(1);
    let mut pages: Vec<Vec<DetailBlock>> = Vec::new();
    let mut current: Vec<DetailBlock> = Vec::new();
    let mut rem = page_h;

    let flush = |pages: &mut Vec<Vec<DetailBlock>>, current: &mut Vec<DetailBlock>, rem: &mut i32| {
        if !current.is_empty() {
            pages.push(std::mem::take(current));
            *rem = page_h;
        }
    };

    for (i, block) in blocks.iter().enumerate() {
        match block {
            DetailBlock::Section { title, divider } => {
                let mut div = *divider && !current.is_empty();
                let section = DetailBlock::Section { title: title.clone(), divider: div };
                let sec_h = measure_block(text, &s, &section, width);
                let next_min = blocks.get(i + 1).map_or(0, |b| min_follow_height(text, &s, b, width));
                if !current.is_empty() && sec_h + next_min > rem {
                    flush(&mut pages, &mut current, &mut rem);
                    div = false;
                }
                let placed = DetailBlock::Section { title: title.clone(), divider: div };
                let h = measure_block(text, &s, &placed, width);
                current.push(placed);
                rem = (rem - h).max(0);
            }
            DetailBlock::StatGrid(items) => {
                if items.is_empty() {
                    continue;
                }
                let full_h = measure_block(text, &s, block, width);
                if full_h <= rem {
                    current.push(block.clone());
                    rem -= full_h;
                    continue;
                }
                let step = if s.two_col(width) { 2 } else { 1 };
                let mut chunk_items: Vec<(String, String)> = Vec::new();
                for row in items.chunks(step) {
                    let row_h = measure_stat_row(text, &s, &row[0], row.get(1), width);
                    if row_h > rem && (!chunk_items.is_empty() || !current.is_empty()) {
                        if !chunk_items.is_empty() {
                            current.push(DetailBlock::StatGrid(std::mem::take(&mut chunk_items)));
                        }
                        flush(&mut pages, &mut current, &mut rem);
                    }
                    chunk_items.extend(row.iter().cloned());
                    rem = (rem - row_h).max(0);
                }
                if !chunk_items.is_empty() {
                    current.push(DetailBlock::StatGrid(chunk_items));
                }
            }
            DetailBlock::Prose(p) => {
                let mut rest = p.as_str();
                let two_lines = s.prose.line_height().ceil() as i32 * 2;
                while !rest.is_empty() {
                    let full_h = measure_wrapped(text, rest, s.prose, width);
                    if full_h + s.prose_gap <= rem || full_h <= rem {
                        current.push(DetailBlock::Prose(rest.to_owned()));
                        rem = (rem - full_h - s.prose_gap).max(0);
                        break;
                    }
                    if rem < two_lines && !current.is_empty() {
                        flush(&mut pages, &mut current, &mut rem);
                        continue;
                    }
                    let end = fit_prose_prefix(text, rest, s.prose, width, rem);
                    let piece = rest[..end].trim_end();
                    if !piece.is_empty() {
                        current.push(DetailBlock::Prose(piece.to_owned()));
                    }
                    let tail = rest[end..].trim_start();
                    if tail.is_empty() {
                        rem = (rem - measure_wrapped(text, piece, s.prose, width) - s.prose_gap).max(0);
                        break;
                    }
                    flush(&mut pages, &mut current, &mut rem);
                    rest = tail;
                }
            }
            other => {
                let h = measure_block(text, &s, other, width);
                if h > rem && !current.is_empty() {
                    flush(&mut pages, &mut current, &mut rem);
                }
                current.push(other.clone());
                rem = (rem - h).max(0);
            }
        }
    }

    if !current.is_empty() || pages.is_empty() {
        pages.push(current);
    }
    pages
}

fn draw_wrapped(cx: &mut DrawCx, text: &str, style: TextStyle, area: Rect) -> i32 {
    if text.is_empty() || area.h <= 0 {
        return 0;
    }
    let h = measure_wrapped(cx.text, text, style, area.w);
    let draw_h = h.min(area.h);
    if draw_h > 0 {
        cx.text.draw_lines(cx.canvas, text, style, Rect { h: draw_h, ..area }, HAlign::Left, 0);
    }
    h
}

fn draw_kv(cx: &mut DrawCx, s: &Styles, label: &str, value: &str, area: Rect) -> i32 {
    if area.h <= 0 {
        return 0;
    }
    if label.is_empty() {
        return draw_wrapped(cx, value, s.value, area) + s.row_gap;
    }
    let prefix = format!("{label} ");
    let lw = cx.text.width(&prefix, s.label).ceil() as i32;
    let line_h = s.label.line_height().ceil() as i32;
    if lw <= area.w * 2 / 5 {
        let lh = line_h.min(area.h);
        if lh > 0 {
            cx.text.line_measured(cx.canvas, &prefix, s.label, Rect::new(area.x, area.y, lw, lh));
        }
        let vh = draw_wrapped(cx, value, s.value, Rect::new(area.x + lw, area.y, (area.w - lw).max(1), area.h));
        vh.max(line_h) + s.row_gap
    } else {
        let lh = draw_wrapped(cx, label, s.label, area);
        let vh = draw_wrapped(cx, value, s.value, Rect::new(area.x, area.y + lh, area.w, (area.h - lh).max(0)));
        lh + vh + s.row_gap
    }
}

/// Renders one paginated slice of blocks top-down inside `area`.
pub(super) fn draw_page(blocks: &[DetailBlock], cx: &mut DrawCx, area: Rect) {
    let s = Styles::for_theme(cx.theme);
    let mut y = area.y;
    let bottom = area.bottom();
    let x = area.x;
    let w = area.w.max(1);
    let rest = |top: i32| Rect::new(x, top, w, (bottom - top).max(0));

    for block in blocks {
        if y >= bottom {
            break;
        }
        match block {
            DetailBlock::Header { title, author, series } => {
                y += draw_wrapped(cx, title, s.title, rest(y));
                if !author.is_empty() {
                    y += s.header_author_gap;
                    y += draw_wrapped(cx, author, s.author, rest(y));
                }
                if let Some(series) = series.as_deref().filter(|v| !v.is_empty()) {
                    y += s.header_series_gap;
                    y += draw_wrapped(cx, series, s.series, rest(y));
                }
                y += s.header_pad_bottom;
                if y < bottom {
                    cx.hline(y, x, area.right(), cx.theme.hairline, LINE);
                }
                y += s.header_after_divider;
            }
            DetailBlock::Section { title, divider } => {
                if *divider {
                    y += s.section_pad_top;
                    if y < bottom {
                        cx.hline(y, x, area.right(), cx.theme.hairline, LINE);
                    }
                    y += s.section_after_divider;
                }
                let h = s.section.line_height().ceil() as i32;
                let draw_h = h.min((bottom - y).max(0));
                if draw_h > 0 {
                    cx.line(&cx.l10n.upper(title), s.section, Rect::new(x, y, w, draw_h), HAlign::Left);
                }
                y += h + s.section_pad_bottom;
            }
            DetailBlock::KeyValue { label, value } => {
                y += draw_kv(cx, &s, label, value, rest(y));
            }
            DetailBlock::StatGrid(items) => {
                let two = s.two_col(w);
                let cw = s.col_width(w);
                let step = if two { 2 } else { 1 };
                for row in items.chunks(step) {
                    if y >= bottom {
                        break;
                    }
                    let h = (bottom - y).max(0);
                    let lh = draw_kv(cx, &s, &row[0].0, &row[0].1, Rect::new(x, y, cw, h));
                    let rh =
                        row.get(1).map_or(0, |r| draw_kv(cx, &s, &r.0, &r.1, Rect::new(x + cw + s.col_gap, y, cw, h)));
                    y += lh.max(rh);
                }
            }
            DetailBlock::Prose(p) => {
                y += draw_wrapped(cx, p, s.prose, rest(y)) + s.prose_gap;
            }
            DetailBlock::Note(n) => {
                y += draw_wrapped(cx, n, s.note, rest(y)) + s.row_gap;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer};

    fn sample_blocks() -> Vec<DetailBlock> {
        let kv = |l: &str, v: &str| DetailBlock::KeyValue { label: l.into(), value: v.into() };
        vec![
            DetailBlock::Header {
                title: "Metabolical".into(),
                author: "Robert H. Lustig".into(),
                series: Some("Health · Book 1".into()),
            },
            DetailBlock::Section { title: "Book info".into(), divider: false },
            kv("Published:", "8 Mar 2021"),
            kv("Publisher:", "Harper Wave"),
            kv("Language:", "English"),
            kv("ISBN:", "9780063027732"),
            DetailBlock::Section { title: "Length & file".into(), divider: true },
            kv("Length:", "~411 pages · ~148,100 words · ~7 h 1 min"),
            kv("Status:", "72%"),
            kv("Annotations:", "2 highlights"),
            kv("Format:", "EPUB · 7.2 MB · Added 19 Dec 2026"),
            kv("File:", "/mnt/us/books/Metabolical - Robert H. Lustig.epub"),
            DetailBlock::Section { title: "Reading stats".into(), divider: true },
            DetailBlock::StatGrid(vec![
                ("Time read:".into(), "5 h 59 min".into()),
                ("Reading pace:".into(), "201 words/min".into()),
                ("Pages read:".into(), "235".into()),
                ("Days read:".into(), "3".into()),
                ("Daily average:".into(), "2 h".into()),
                ("Estimated total:".into(), "7 h 54 min".into()),
                ("First read:".into(), "29 Dec 2026".into()),
            ]),
            DetailBlock::Section { title: "Synopsis".into(), divider: true },
            DetailBlock::Prose(
                "The New York Times bestselling author of Fat Chance explains the eight pathologies that underlie all chronic disease, documents how processed food has impacted them to ruin our health, economy, and environment over the past 50 years, and proposes an urgent manifesto and strategy to cure both us and the planet."
                    .into(),
            ),
            DetailBlock::Prose(
                "Dr. Robert Lustig, a pediatric neuroendocrinologist who has long been on the cutting edge of medicine and science, challenges our current healthcare paradigm which has gone off the rails."
                    .into(),
            ),
        ]
    }

    #[test]
    fn splits_ascii_and_fullwidth_colons() {
        assert_eq!(split_label_value("Published: 8 Mar 2021"), ("Published:".into(), "8 Mar 2021".into()));
        assert_eq!(split_label_value("出版：2021"), ("出版：".into(), "2021".into()));
        assert_eq!(split_label_value("No colon here"), (String::new(), "No colon here".into()));
    }

    #[test]
    fn paginate_avoids_leading_dividers_orphans_and_fits_height() {
        let t = Theme::for_screen(1860, 2480, 300);
        let area = Rect::new(0, 0, 1700, 1500);
        let mut text = TextRenderer::new();
        let blocks = sample_blocks();
        let pages = paginate(&blocks, &mut text, &t, area, L10n::default());
        assert!(!pages.is_empty());
        let s = Styles::for_theme(&t);
        for (idx, page) in pages.iter().enumerate() {
            assert!(
                !matches!(page.first(), Some(DetailBlock::Section { divider: true, .. })),
                "page {idx} starts with a divider"
            );
            assert!(
                !matches!(page.last(), Some(DetailBlock::Section { .. })),
                "page {idx} ends with an orphan section"
            );
            let total_h: i32 = page.iter().map(|b| measure_block(&mut text, &s, b, area.w)).sum();
            assert!(total_h <= area.h + s.prose_gap, "page {idx} overflows: {total_h} > {}", area.h);
        }

        // Narrow screen uses single-column stats.
        let narrow = Rect::new(0, 0, 600, 800);
        assert!(!s.two_col(narrow.w));
        assert!(s.two_col(area.w));

        // Drawing never panics and writes ink inside area.
        let mut canvas = Canvas::new(area.w as u32, area.h as u32);
        canvas.fill(crate::ui::theme::PAPER);
        let mut icons = IconRenderer::default();
        let mut hints = Vec::new();
        draw_page(&pages[0], &mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints), area);
        assert!(canvas.gray_data().iter().any(|&p| p < crate::ui::theme::PAPER));
    }
}
