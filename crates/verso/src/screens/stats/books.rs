//! Reading Stats' Books tab: every book read or finished (`All`, most time
//! first), only those finished (`Finished`, latest finish first), or — when
//! weekly reading pace is configured — books in the pace folder (`Weekly`,
//! with a finish/on-time/streak summary), a page at a time. A book deleted in
//! Verso keeps its name from `stats/books.json` and a `Removed` tag (its
//! reading state went with it); a book finished without time recorded here
//! (before statistics, or imported from KOReader) shows its finish date
//! rather than `0 min · 0 pages`.
//!
//! Tapping a book opens its Book Stats sheet: a bottom sheet in portrait, a
//! side sheet in landscape, with its totals, date span and daily average,
//! optional estimated total time, sitting summary, a compact Mon–Sun strip
//! for its latest reading week (where height permits), and its sessions,
//! newest first, paged. A book with time recorded has a Reset button beside
//! the sessions' label, which asks the screen to reset its statistics.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use super::overview::{Sizes, draw_kpis};
use super::{compact, days, duration, grouped, line_h, long_date, pages, session_h, short_date, short_duration};
use crate::gfx::{HAlign, Icon, Weight};
use crate::i18n::L10n;
use crate::platform::RefreshMode;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{FILL, INK, INK_FILL, INK2, INK3, LINE, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::{Button, ButtonKind, Pager, PagerEvent, Segmented, Sheet};
use verso_core::geom::Rect;
use verso_core::stats::Day;
use verso_core::stats::aggregate::{BookLine, Entry, Filter, History};
use verso_core::store::BookStateIds;

/// Filter pills on Reading Stats → Books. `Weekly` is shown only when weekly
/// reading pace is enabled with a folder configured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BooksFilter {
    #[default]
    All,
    Finished,
    Weekly,
}

const WEEKDAY_SHORTS: [&str; 7] = [
    "weekday-short-1",
    "weekday-short-2",
    "weekday-short-3",
    "weekday-short-4",
    "weekday-short-5",
    "weekday-short-6",
    "weekday-short-7",
];

const WEEKDAY_INITIALS: [&str; 7] = [
    "weekday-initial-1",
    "weekday-initial-2",
    "weekday-initial-3",
    "weekday-initial-4",
    "weekday-initial-5",
    "weekday-initial-6",
    "weekday-initial-7",
];

fn filter_options(has_weekly: bool) -> &'static [BooksFilter] {
    if has_weekly {
        &[BooksFilter::All, BooksFilter::Finished, BooksFilter::Weekly]
    } else {
        &[BooksFilter::All, BooksFilter::Finished]
    }
}

fn filter_labels(has_weekly: bool, l10n: L10n) -> Vec<Cow<'static, str>> {
    filter_options(has_weekly)
        .iter()
        .map(|f| match f {
            BooksFilter::All => l10n.t("stats-filter-all"),
            BooksFilter::Finished => l10n.t("stats-filter-finished"),
            BooksFilter::Weekly => l10n.t("stats-filter-weekly"),
        })
        .collect()
}

/// Summary of finished books in the weekly pace folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct WeeklySummary {
    pub finished: usize,
    /// Finished Mon–Sat.
    pub on_time: usize,
    /// Finished on Sunday (catch-up).
    pub sunday: usize,
    /// Consecutive calendar weeks ending this week (or last) with >= 1 finish.
    pub streak_weeks: usize,
}

pub(super) fn weekly_summary(books: &[&BookLine], today: Day) -> WeeklySummary {
    let mut summary = WeeklySummary::default();
    let mut weeks = HashSet::new();
    for b in books {
        if b.finished || !b.finished_dates.is_empty() {
            summary.finished += 1;
        }
        for &d in &b.finished_dates {
            weeks.insert(d.monday());
        }
        if let Some(&last) = b.finished_dates.last() {
            let weekday = (last.0 - last.monday().0) as u8 + 1;
            if weekday <= 6 {
                summary.on_time += 1;
            } else {
                summary.sunday += 1;
            }
        }
    }
    let mut w = today.monday();
    if !weeks.contains(&w) {
        w = Day(w.0 - 7);
    }
    while weeks.contains(&w) {
        summary.streak_weeks += 1;
        w = Day(w.0 - 7);
    }
    summary
}

/// Average and longest sitting duration in seconds among timed entries.
pub(super) fn sitting_summary(entries: &[Entry<'_>]) -> Option<(u64, u64)> {
    let (mut count, mut sum, mut max) = (0u64, 0u64, 0u64);
    for e in entries {
        if e.session.secs > 0 {
            count += 1;
            sum += e.session.secs;
            max = max.max(e.session.secs);
        }
    }
    (count > 0).then(|| (sum / count, max))
}

/// Mon–Sun reading seconds for the book's latest active week.
pub(super) fn weekday_totals(entries: &[Entry<'_>]) -> Option<(Day, [u64; 7])> {
    let latest = entries.iter().filter(|e| e.session.secs > 0).map(|e| e.day).max()?;
    let monday = latest.monday();
    let mut totals = [0u64; 7];
    for e in entries {
        if e.session.secs > 0 && e.day.monday() == monday {
            let idx = (e.day.0 - monday.0).clamp(0, 6) as usize;
            totals[idx] += e.session.secs;
        }
    }
    Some((monday, totals))
}

fn format_weekly_summary(s: WeeklySummary, l10n: L10n) -> String {
    let mut parts = vec![l10n.count("stats-weekly-summary-finished", s.finished)];
    if s.on_time > 0 {
        parts.push(l10n.fmt("stats-weekly-summary-ontime", &[("count", s.on_time.into())]));
    }
    if s.sunday > 0 {
        parts.push(l10n.fmt("stats-weekly-summary-sunday", &[("count", s.sunday.into())]));
    }
    if s.streak_weeks > 0 {
        parts.push(l10n.count("stats-weekly-summary-streak", s.streak_weeks));
    }
    parts.join(" · ")
}

/// Where everything goes; see `BooksTab::place`.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Layout {
    count: Rect,
    /// Optional 1-line summary bar shown under the filters on the `Weekly` tab.
    summary: Rect,
    /// Full list rect (used by `All` and `Finished`).
    pub(super) list: Rect,
    /// Slightly shorter list rect (used by `Weekly`, below `summary`).
    list_weekly: Rect,
}

pub struct BooksTab {
    pub filter: BooksFilter,
    pub(super) filters: Segmented,
    pub(super) pager: Pager,
    pub(super) sheet: Option<BookSheet>,
    /// The ids with a reading state, read with the history: a book deleted
    /// in Verso has none.
    kept: BookStateIds,
    /// Book ids inside the configured weekly pace folder, when enabled.
    weekly_ids: Option<HashSet<String>>,
    /// Remaining minutes `(mins, estimated)` for in-progress books.
    remaining_mins: HashMap<String, (u64, bool)>,
    /// The listed book a touch started on.
    pressed: Option<usize>,
    press: Press,
    pub(super) l: Layout,
    pub(super) row_h: i32,
    screen: Rect,
    area: Rect,
}

impl BooksTab {
    pub fn new(
        kept: BookStateIds,
        weekly_ids: Option<HashSet<String>>,
        remaining_mins: HashMap<String, (u64, bool)>,
        l10n: L10n,
    ) -> Self {
        let labels = filter_labels(weekly_ids.is_some(), l10n);
        let label_refs: Vec<&str> = labels.iter().map(Cow::as_ref).collect();
        Self {
            filter: BooksFilter::All,
            filters: Segmented::texts(&label_refs, 0),
            pager: Pager::new(1),
            sheet: None,
            kept,
            weekly_ids,
            remaining_mins,
            pressed: None,
            press: Press::default(),
            l: Layout::default(),
            row_h: 1,
            screen: Rect::default(),
            area: Rect::default(),
        }
    }

    pub fn place(&mut self, t: &Theme, area: Rect, screen: Rect) {
        self.screen = screen;
        self.area = area;
        let compact = compact(t, screen);
        let short = screen.h < t.mm(100.0);
        let z = Sizes::new(t, compact);
        let top = Rect { h: z.seg_h, ..area };
        let filters_w = t.mm(if self.weekly_ids.is_some() { 54.0 } else { 40.0 }).min(area.w * 60 / 100);
        let filters = Rect { w: filters_w, ..top };
        self.filters.place(filters);
        let pager_h = t.mm(if short { 9.5 } else { 10.5 });
        let list_y = top.bottom() + t.mm(1.6);
        let summary_h = line_h(t.small) + t.mm(1.0);
        let summary = Rect::new(area.x, list_y, area.w, summary_h);
        let list_weekly_y = summary.bottom() + t.mm(0.8);
        let pager = Rect::new(area.x, area.bottom() - pager_h, area.w, pager_h);
        self.pager.place(pager, t);
        self.row_h = t.mm(if short {
            12.2
        } else if compact {
            13.6
        } else {
            14.5
        });
        self.l = Layout {
            count: Rect { x: filters.right() + t.mm(3.0), w: top.right() - filters.right() - t.mm(3.0), ..top },
            summary,
            list: Rect::new(area.x, list_y, area.w, pager.y - list_y),
            list_weekly: Rect::new(area.x, list_weekly_y, area.w, (pager.y - list_weekly_y).max(self.row_h)),
        };
    }

    fn active_list(&self) -> Rect {
        if self.filter == BooksFilter::Weekly { self.l.list_weekly } else { self.l.list }
    }

    pub fn per_page(&self) -> usize {
        (self.active_list().h / self.row_h).max(1) as usize
    }

    /// Returns the books listed under `self.filter`.
    pub(super) fn listed<'a>(&self, history: &'a History) -> Vec<&'a BookLine> {
        match self.filter {
            BooksFilter::All => history.books(Filter::All).to_vec(),
            BooksFilter::Finished => history.books(Filter::Finished).to_vec(),
            BooksFilter::Weekly => {
                let Some(ids) = self.weekly_ids.as_ref() else { return Vec::new() };
                let mut books: Vec<&BookLine> =
                    history.books(Filter::All).iter().copied().filter(|b| ids.contains(&b.id)).collect();
                books.sort_by(|a, b| {
                    a.finished
                        .cmp(&b.finished)
                        .then_with(|| {
                            if a.finished {
                                b.finished_dates.last().cmp(&a.finished_dates.last())
                            } else {
                                b.last_read.cmp(&a.last_read)
                            }
                        })
                        .then_with(|| b.totals.secs.cmp(&a.totals.secs))
                });
                books
            }
        }
    }

    /// Lists `filter`'s books from the first page.
    pub fn set_filter(&mut self, filter: BooksFilter, history: &History) {
        let filter = if filter == BooksFilter::Weekly && self.weekly_ids.is_none() { BooksFilter::All } else { filter };
        self.filter = filter;
        let opts = filter_options(self.weekly_ids.is_some());
        self.filters.selected = opts.iter().position(|&f| f == filter).unwrap_or(0);
        self.pager.set(0, self.listed(history).len().div_ceil(self.per_page()));
    }

    /// The page holding the `first`th book.
    pub fn show_first(&mut self, first: usize, history: &History) {
        let pages = self.listed(history).len().div_ceil(self.per_page());
        self.pager.set(first / self.per_page(), pages);
    }

    pub fn first_shown(&self) -> usize {
        self.pager.page * self.per_page()
    }

    pub fn open_book(&mut self, t: &Theme, id: &str, history: &History, l10n: L10n) {
        let Some(book) = history.book(id) else { return };
        let removed = !self.is_kept(id);
        let sessions = history.session_indices(id);
        let remaining = self.remaining_mins.get(id).copied();
        self.sheet = Some(BookSheet::new(t, self.screen, book, sessions, history, remaining, removed, l10n));
    }

    /// After the files were read again: books may have been deleted or
    /// imported meanwhile. Keeps the page and the sheet open, but drops a
    /// held row: another book may sit at its index now.
    pub fn reload(
        &mut self,
        history: &History,
        kept: BookStateIds,
        weekly_ids: Option<HashSet<String>>,
        remaining_mins: HashMap<String, (u64, bool)>,
        l10n: L10n,
    ) {
        let had_weekly = self.weekly_ids.is_some();
        self.kept = kept;
        self.weekly_ids = weekly_ids;
        self.remaining_mins = remaining_mins;
        if had_weekly != self.weekly_ids.is_some() {
            let labels = filter_labels(self.weekly_ids.is_some(), l10n);
            let label_refs: Vec<&str> = labels.iter().map(Cow::as_ref).collect();
            self.filters = Segmented::texts(&label_refs, 0);
            if self.filter == BooksFilter::Weekly && self.weekly_ids.is_none() {
                self.filter = BooksFilter::All;
            }
            let opts = filter_options(self.weekly_ids.is_some());
            self.filters.selected = opts.iter().position(|&f| f == self.filter).unwrap_or(0);
            if self.area.w > 0 {
                let filters_w =
                    (self.l.count.x - self.area.x - 12).max(1).min(if self.weekly_ids.is_some() { 540 } else { 400 });
                let filters = Rect { x: self.area.x, y: self.l.count.y, w: filters_w, h: self.l.count.h };
                self.filters.place(filters);
            }
        }
        self.pressed = None;
        self.press = Press::default();
        self.show_first(self.first_shown(), history);
        if let Some(id) = self.sheet.as_ref().map(|s| s.id.clone()) {
            match history.book(&id) {
                Some(_) => {
                    let removed = !self.is_kept(&id);
                    let sessions = history.session_indices(&id);
                    let entries = history.sessions_at(&sessions);
                    let sittings = sitting_summary(&entries);
                    let week = weekday_totals(&entries);
                    let remaining = self.remaining_mins.get(&id).copied();
                    let sheet = self.sheet.as_mut().unwrap();
                    sheet.removed = removed;
                    sheet.sessions = sessions;
                    sheet.sittings = sittings;
                    sheet.week = week;
                    sheet.remaining = remaining;
                }
                None => self.sheet = None,
            }
        }
    }

    pub(super) fn is_kept(&self, id: &str) -> bool {
        self.kept.contains(id)
    }

    /// The rows of the page shown, by index in the list.
    fn rows(&self, count: usize) -> Vec<(usize, Rect)> {
        let list = self.active_list();
        let first = self.first_shown();
        let row = |k: usize| Rect { y: list.y + k as i32 * self.row_h, h: self.row_h, ..list };
        (first..(first + self.per_page()).min(count)).enumerate().map(|(k, i)| (i, row(k))).collect()
    }

    /// A page button pages the open sheet's sessions, or else the list.
    pub fn on_key(&mut self, key: crate::platform::KeyAction) -> bool {
        match &mut self.sheet {
            Some(sheet) => sheet.pager.on_key(key).is_some(),
            None => self.pager.on_key(key).is_some(),
        }
    }

    /// What shows pressed or open: the filters, the pager, the held row,
    /// and the open book sheet.
    #[allow(clippy::type_complexity)]
    pub fn visual_state(
        &self,
    ) -> (
        usize,
        (usize, usize, bool, bool, bool),
        Option<usize>,
        bool,
        Option<(bool, (usize, usize, bool, bool, bool), bool)>,
    ) {
        (
            self.filters.selected,
            self.pager.visual_state(),
            self.pressed,
            self.press.is_down(),
            self.sheet.as_ref().map(|s| s.visual_state()),
        )
    }

    /// The book whose Reset button was tapped, if one was.
    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme, history: &History, l10n: L10n) -> Option<String> {
        if let Some(sheet) = &mut self.sheet {
            match sheet.on_gesture(g) {
                Some(SheetEvent::Close) => self.sheet = None,
                Some(SheetEvent::Reset) => return Some(sheet.id.clone()),
                None => {}
            }
            return None;
        }
        if let Some(i) = self.filters.on_gesture(g) {
            let opts = filter_options(self.weekly_ids.is_some());
            if let Some(&f) = opts.get(i) {
                self.set_filter(f, history);
            }
            return None;
        }
        let list = self.active_list();
        if let Gesture::Swipe { dir, from, .. } = *g
            && list.contains(from)
            && matches!(dir, Direction::Left | Direction::Right)
        {
            self.pressed = None;
            self.press = Press::default();
            self.pager.on_swipe(dir);
            return None;
        }
        if matches!(self.pager.on_gesture(g), Some(PagerEvent::Changed(_))) {
            return None;
        }
        let books = self.listed(history);
        if let Gesture::Down(p) = *g {
            self.pressed = self.rows(books.len()).into_iter().find(|(_, r)| r.contains(p)).map(|(i, _)| i);
        }
        let i = self.pressed?;
        let row = self.rows(books.len()).into_iter().find(|&(j, _)| j == i).map(|(_, r)| r).unwrap_or_default();
        if self.press.on_gesture(g, row) == Some(PressEvent::Tap)
            && let Some(book) = books.get(i)
        {
            let id = book.id.clone();
            self.open_book(t, &id, history, l10n);
        }
        if !self.press.is_down() {
            self.pressed = None;
        }
        None
    }

    pub fn draw(&mut self, cx: &mut DrawCx, history: &History) {
        let t = cx.theme;
        let l10n = cx.l10n;
        self.filters.draw(cx);
        let books = self.listed(history);
        self.pager.set(self.pager.page, books.len().div_ceil(self.per_page()));
        let count = match self.filter {
            BooksFilter::All => l10n.count("stats-books-count", books.len()),
            BooksFilter::Finished => l10n.count("stats-books-finished-count", books.len()),
            BooksFilter::Weekly => l10n.count("stats-books-weekly-count", books.len()),
        };
        cx.line(&count, t.small.gray(INK2), self.l.count, HAlign::Right);
        if self.filter == BooksFilter::Weekly {
            let summary = weekly_summary(&books, history.today());
            cx.line(&format_weekly_summary(summary, l10n), t.small.gray(INK2), self.l.summary, HAlign::Left);
        }
        let most = books.iter().map(|b| b.totals.secs).max().unwrap_or(0).max(1);
        let rows = self.rows(books.len());
        for (k, &(i, r)) in rows.iter().enumerate() {
            let book = books[i];
            let removed = !self.is_kept(&book.id);
            let pressed = self.pressed == Some(i) && self.press.is_down();
            let row =
                Row { book, removed, filter: self.filter, most, today: history.today(), last: k + 1 == rows.len() };
            row.draw(cx, r, pressed);
        }
        if books.is_empty() {
            let note = match self.filter {
                BooksFilter::All => l10n.t("stats-books-empty-all"),
                BooksFilter::Finished => l10n.t("stats-books-empty-finished"),
                BooksFilter::Weekly => l10n.t("stats-books-empty-weekly"),
            };
            let list = self.active_list();
            cx.paragraph(&note, t.body.gray(INK2), list.inset_xy(0, list.h / 3), HAlign::Center);
        }
        self.pager.draw(cx);
        if let Some(sheet) = &mut self.sheet {
            sheet.draw(cx, history);
        }
    }
}

/// A book's name, or what stands for it when no record names it.
pub(super) fn title(book: &BookLine, l10n: L10n) -> Cow<'_, str> {
    if book.title.is_empty() { l10n.t("stats-untitled") } else { Cow::Borrowed(&book.title) }
}

/// `Finished 14 Oct 2026`, or `Finished` on a day nobody knows.
fn finished(book: &BookLine, l10n: L10n) -> String {
    match book.finished_dates.last() {
        Some(&day) => l10n.fmt("stats-finished-on", &[("date", long_date(day, l10n).into())]),
        None => l10n.t("stats-status-finished").into_owned(),
    }
}

/// Where the book stands now. A book unfinished with finishes before is
/// being read again (a re-read, or a finish undone after one).
fn status(book: &BookLine, l10n: L10n) -> Cow<'static, str> {
    match (book.finished, book.finished_dates.is_empty()) {
        (true, _) => l10n.t("stats-status-finished"),
        (false, true) => l10n.t("status-reading"),
        (false, false) => l10n.t("stats-status-rereading"),
    }
}

/// One book in the list.
struct Row<'a> {
    book: &'a BookLine,
    removed: bool,
    filter: BooksFilter,
    /// The most time any listed book has, for the bars.
    most: u64,
    today: Day,
    last: bool,
}

/// What a book's row says on the right, big then small: its time and
/// whether it is finished, under `Finished` its latest finish and time, or
/// under `Weekly` its finish date and whether it landed Mon–Sat or Sunday.
/// A book without time recorded says so rather than `0 min`.
pub(super) fn right_side(b: &BookLine, filter: BooksFilter, today: Day, l10n: L10n) -> (String, String) {
    let time = |none: &str| if b.totals.secs > 0 { short_duration(b.totals.secs, l10n) } else { none.to_owned() };
    let no_time = l10n.t("stats-no-time-logged");
    match filter {
        BooksFilter::All if b.totals.secs == 0 => (l10n.t("stats-status-finished").into_owned(), no_time.into_owned()),
        BooksFilter::All => (time(""), status(b, l10n).into_owned()),
        BooksFilter::Finished => {
            let day = b
                .finished_dates
                .last()
                .map_or_else(|| l10n.t("stats-status-finished").into_owned(), |&d| short_date(d, today, l10n));
            (day, time(&no_time))
        }
        BooksFilter::Weekly => {
            if b.finished {
                match b.finished_dates.last() {
                    Some(&d) => {
                        let weekday = (d.0 - d.monday().0) as u8 + 1;
                        let outcome = if weekday <= 6 {
                            let label = l10n.t(WEEKDAY_SHORTS[(weekday - 1) as usize]);
                            l10n.fmt("stats-weekly-on-time", &[("day", label.into())])
                        } else {
                            l10n.t("stats-weekly-sunday").into_owned()
                        };
                        (short_date(d, today, l10n), outcome)
                    }
                    None => (l10n.t("stats-status-finished").into_owned(), time(&no_time)),
                }
            } else if b.totals.secs == 0 {
                (status(b, l10n).into_owned(), no_time.into_owned())
            } else {
                (time(""), status(b, l10n).into_owned())
            }
        }
    }
}

impl Row<'_> {
    fn draw(&self, cx: &mut DrawCx, r: Rect, pressed: bool) {
        let t = cx.theme;
        let l10n = cx.l10n;
        let b = self.book;
        let (fg, fg2) = if pressed {
            cx.fill(r, INK_FILL);
            cx.hint(r, RefreshMode::Fast);
            (PAPER, PAPER)
        } else {
            (INK, INK2)
        };
        if !self.last && !pressed {
            cx.fill(Rect { y: r.bottom() - t.hairline, h: t.hairline, ..r }, LINE);
        }
        let bold = t.body.weight(Weight::SemiBold).gray(fg);
        let (main, sub) = right_side(b, self.filter, self.today, l10n);
        let chevron = t.icon_small;
        let right_w = cx.text.width(&main, bold).max(cx.text.width(&sub, t.caption)).ceil() as i32;
        let right = Rect::new(r.right() - chevron - t.mm(1.4) - right_w, r.y, right_w, r.h);
        cx.icon(
            Icon::ChevronRight,
            Rect { x: r.right() - chevron, w: chevron, ..r },
            chevron,
            if pressed { PAPER } else { INK2 },
        );
        let (main_h, sub_h) = (line_h(t.body), line_h(t.caption));
        let y = r.center().y - (main_h + sub_h) / 2;
        cx.line(&main, bold, Rect { y, h: main_h, ..right }, HAlign::Right);
        cx.line(&sub, t.caption.gray(fg2), Rect { y: y + main_h, h: sub_h, ..right }, HAlign::Right);
        // The left side: the title (and tag), the author and totals, a bar.
        let left = Rect { w: right.x - t.mm(2.5) - r.x, ..r };
        let bar = self.filter == BooksFilter::All && b.totals.secs > 0;
        let block = line_h(t.body) + t.mm(0.45) + line_h(t.small) + if bar { t.mm(1.7) } else { 0 };
        let mut y = r.center().y - block / 2;
        let tag = l10n.t("stats-removed-tag");
        let tag_style = t.caption.weight(Weight::SemiBold).gray(fg2);
        let tag_w = if self.removed { cx.text.width(&tag, tag_style).ceil() as i32 + 2 * t.mm(1.0) } else { 0 };
        let name = title(b, l10n);
        let room = left.w - if self.removed { tag_w + t.mm(1.2) } else { 0 };
        let name_w = (cx.text.width(&name, bold).ceil() as i32).min(room).max(0);
        cx.line(&name, bold, Rect::new(left.x, y, name_w, main_h), HAlign::Left);
        if self.removed {
            let h = line_h(t.caption);
            let pill = Rect::new(left.x + name_w + t.mm(1.2), y + (main_h - h) / 2, tag_w, h);
            cx.canvas.stroke_rounded_rect(
                pill,
                t.mm(0.7) as f32,
                t.hairline as f32,
                if pressed { PAPER } else { INK3 },
            );
            cx.line(&tag, tag_style, pill, HAlign::Center);
        }
        y += main_h + t.mm(0.45);
        let mut parts: Vec<String> = Vec::new();
        if !b.authors.is_empty() {
            parts.push(verso_core::gfx::isolate_bidi(&b.authors).into_owned());
        }
        if b.totals.secs > 0 {
            parts.push(pages(b.totals.pages, l10n));
            parts.push(l10n.fmt("stats-days-compact", &[("days", b.days_read.into())]));
        } else {
            parts.push(finished(b, l10n));
        }
        cx.line(&parts.join(" · "), t.small.gray(fg2), Rect::new(left.x, y, left.w, line_h(t.small)), HAlign::Left);
        if bar {
            let track =
                Rect::new(left.x, y + line_h(t.small) + t.mm(1.0), (left.w * 72 / 100).min(t.mm(44.0)), t.mm(0.7));
            cx.fill(track, if pressed { INK2 } else { FILL });
            let w = (i64::from(track.w) * b.totals.secs as i64 / self.most as i64) as i32;
            cx.fill(Rect { w: w.max(1), ..track }, if pressed { PAPER } else { INK_FILL });
        }
    }
}

/// Where the Book Stats sheet's parts go.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SheetLayout {
    sub: Rect,
    pub(super) kpis: Rect,
    dates: Rect,
    sittings: Option<Rect>,
    week_strip: Option<Rect>,
    label: Rect,
    pub(super) list: Rect,
    /// The note in place of the totals, without time recorded.
    note: Rect,
}

/// One book's totals and sessions.
pub(super) struct BookSheet {
    pub(super) id: String,
    pub(super) sheet: Sheet,
    pub(super) pager: Pager,
    pub(super) l: SheetLayout,
    /// Beside the sessions' label; None without time recorded.
    pub(super) reset: Option<Button>,
    per_page: usize,
    /// Indexes into the history's sessions, newest first.
    pub(super) sessions: Vec<usize>,
    /// Average and longest sitting seconds.
    pub(super) sittings: Option<(u64, u64)>,
    /// Mon–Sun reading seconds for the book's latest week.
    pub(super) week: Option<(Day, [u64; 7])>,
    /// Estimated remaining minutes `(mins, estimated)` for in-progress books.
    pub(super) remaining: Option<(u64, bool)>,
    removed: bool,
    compact: bool,
}

/// What a touch on the Book Stats sheet asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SheetEvent {
    Close,
    Reset,
}

impl BookSheet {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        t: &Theme,
        screen: Rect,
        book: &BookLine,
        sessions: Vec<usize>,
        history: &History,
        remaining: Option<(u64, bool)>,
        removed: bool,
        l10n: L10n,
    ) -> Self {
        let entries = history.sessions_at(&sessions);
        let sittings = sitting_summary(&entries);
        let week = weekday_totals(&entries);
        let compact = compact(t, screen);
        let landscape = screen.w > screen.h;
        let z = Sizes::new(t, compact);
        let timed = book.totals.secs > 0;
        let (header, pad) = (t.mm(13.0), t.mm(3.5));
        let sub_h = line_h(t.small) + t.mm(2.0);
        let note_h = 2 * t.mm(2.8) + 3 * t.body.line_height().round() as i32;
        let name = title(book, l10n);
        // In portrait the sessions' label shares its row with the Reset
        // button; a side sheet has it at its foot, beside the pager.
        let (reset_h, pager_h) = (t.mm(7.5), t.mm(7.5));
        let (gap_above, label_h, gap_below) = if landscape {
            (t.mm(2.0), line_h(t.section), t.mm(0.8))
        } else {
            (t.mm(1.0), line_h(t.section).max(reset_h), t.mm(0.3))
        };
        let dates_h = line_h(t.small);
        let sittings_gap = t.mm(0.5);
        let sittings_h = if sittings.is_some() { sittings_gap + line_h(t.caption) } else { 0 };
        let strip_gap = t.mm(1.2);
        let strip_h = t.mm(8.5);
        let base_above =
            header + sub_h + z.kpis_h(t) + t.mm(1.6) + dates_h + sittings_h + gap_above + label_h + gap_below;
        let row = session_h(t);
        let most = if landscape { screen.h } else { screen.h * if compact { 80 } else { 75 } / 100 };
        let show_strip = week.is_some() && most - (base_above + strip_gap + strip_h) - pad - pager_h >= 3 * row;
        let above = base_above + if show_strip { strip_gap + strip_h } else { 0 };
        let mut per_page = ((most - above - pad - pager_h) / row).max(1) as usize;
        let count = sessions.len();
        let height = match count {
            _ if !timed => header + sub_h + note_h + pad,
            n if n <= per_page => {
                per_page = n.max(1);
                above + per_page as i32 * row + pad
            }
            _ => above + per_page as i32 * row + pager_h + pad,
        };
        let sheet = if landscape {
            Sheet::side(name, screen.w * 62 / 100, true, screen, t)
        } else {
            Sheet::open(name, height, screen, t)
        };
        let c = sheet.content(t);
        let sub = Rect { h: line_h(t.small), ..c };
        let kpis = Rect { y: c.y + sub_h, h: z.kpis_h(t), ..c };
        let dates = Rect { y: kpis.bottom() + t.mm(1.6), h: dates_h, ..c };
        let mut cursor_y = dates.bottom();
        let sittings_rect = sittings.map(|_| {
            let r = Rect { y: cursor_y + sittings_gap, h: line_h(t.caption), ..c };
            cursor_y = r.bottom();
            r
        });
        let week_strip = show_strip.then(|| {
            let r = Rect { y: cursor_y + strip_gap, h: strip_h, ..c };
            cursor_y = r.bottom();
            r
        });
        let row_y = cursor_y + gap_above;
        let label = Rect { y: row_y + (label_h - line_h(t.section)) / 2, h: line_h(t.section), ..c };
        let list_y = row_y + label_h + gap_below;
        let list = Rect { y: list_y, h: per_page as i32 * row, ..c };
        // At the foot of a side sheet; under the sessions in a bottom one.
        let pager_y = if landscape { c.bottom() - pad - pager_h } else { list.bottom() };
        let reset_w = t.mm(22.0).min(c.w / 3);
        let reset = timed.then(|| {
            let mut button = Button::new(l10n.t("stats-reset-book"), ButtonKind::Secondary);
            let y = if landscape { pager_y } else { row_y + (label_h - reset_h) / 2 };
            button.place(Rect::new(c.right() - reset_w, y, reset_w, reset_h), t);
            button
        });
        let beside = |r: Rect| match &reset {
            Some(b) => Rect { w: b.rect().x - t.mm(2.0) - r.x, ..r },
            None => r,
        };
        let label = if landscape { label } else { beside(label) };
        let mut pager = Pager::new(count.div_ceil(per_page));
        pager.compact = true;
        let pager_rect = Rect { y: pager_y, h: pager_h, ..c };
        pager.place(if landscape { beside(pager_rect) } else { pager_rect }, t);
        let l = SheetLayout {
            sub,
            kpis,
            dates,
            sittings: sittings_rect,
            week_strip,
            label,
            list,
            note: Rect { y: c.y + sub_h, h: note_h, ..c },
        };
        Self {
            id: book.id.clone(),
            sheet,
            pager,
            l,
            reset,
            per_page,
            sessions,
            sittings,
            week,
            remaining,
            removed,
            compact,
        }
    }

    /// What shows pressed in the book sheet.
    fn visual_state(&self) -> (bool, (usize, usize, bool, bool, bool), bool) {
        (self.sheet.is_pressed(), self.pager.visual_state(), self.reset.as_ref().is_some_and(Button::is_pressed))
    }

    fn on_gesture(&mut self, g: &Gesture) -> Option<SheetEvent> {
        if let Gesture::Swipe { dir, from, .. } = *g
            && self.sheet.rect().contains(from)
        {
            self.pager.on_swipe(dir);
            return None;
        }
        if self.pager.on_gesture(g).is_some() {
            return None;
        }
        if self.reset.as_mut().is_some_and(|b| b.on_gesture(g)) {
            return Some(SheetEvent::Reset);
        }
        self.sheet.on_gesture(g).then_some(SheetEvent::Close)
    }

    fn draw(&mut self, cx: &mut DrawCx, history: &History) {
        let t = cx.theme;
        let l10n = cx.l10n;
        self.sheet.draw(cx);
        let Some(book) = history.book(&self.id) else { return };
        let mut sub: Vec<String> = Vec::new();
        if !book.authors.is_empty() {
            sub.push(verso_core::gfx::isolate_bidi(&book.authors).into_owned());
        }
        if self.removed {
            sub.push(l10n.t("stats-removed-from-library").into_owned());
        }
        sub.push(if book.finished { finished(book, l10n) } else { status(book, l10n).into_owned() });
        cx.line(&sub.join(" · "), t.small.gray(INK2), self.l.sub, HAlign::Left);
        if book.totals.secs == 0 {
            let note = match book.finished_dates.last() {
                Some(&day) => l10n.fmt("stats-untimed-finished-on", &[("date", long_date(day, l10n).into())]),
                None => l10n.t("stats-untimed-finished").into_owned(),
            };
            cx.canvas.stroke_rounded_rect(self.l.note, t.radius, t.hairline as f32, LINE);
            cx.paragraph(&note, t.body.gray(INK2), self.l.note.inset(t.mm(2.8)), HAlign::Left);
            return;
        }
        let z = Sizes::new(t, self.compact);
        let pace = book
            .totals
            .words_per_min()
            .map_or_else(|| "–".to_owned(), |w| l10n.fmt("stats-pace-wpm", &[("wpm", w.into())]));
        let cells = [
            (duration(book.totals.secs, l10n), l10n.t("stats-kpi-time-read")),
            (pace, l10n.t("stats-kpi-reading-pace")),
            (grouped(book.totals.pages, l10n), l10n.t("stats-kpi-pages-read")),
            (days(book.days_read, l10n), l10n.t("stats-kpi-days-read")),
        ];
        draw_kpis(cx, self.l.kpis, &cells, &z);

        let today = history.today();
        let avg_day = if book.days_read > 0 {
            Some(short_duration(book.totals.secs / u64::from(book.days_read), l10n))
        } else {
            None
        };
        let mut date_parts = Vec::new();
        match (book.first_read, book.finished_dates.last().copied(), avg_day) {
            (Some(first), Some(last), Some(avg)) => {
                let span = (last.0 - first.0).max(0) + 1;
                date_parts.push(l10n.fmt(
                    "stats-span-finished",
                    &[
                        ("first", short_date(first, today, l10n).into()),
                        ("last", short_date(last, today, l10n).into()),
                        ("days", span.into()),
                        ("avg", avg.into()),
                    ],
                ));
            }
            (Some(first), None, Some(avg)) => {
                date_parts.push(l10n.fmt(
                    "stats-span-reading",
                    &[("first", short_date(first, today, l10n).into()), ("avg", avg.into())],
                ));
            }
            (Some(first), last, _) => {
                date_parts.push(l10n.fmt("stats-first-read", &[("date", long_date(first, l10n).into())]));
                if let Some(last) = last {
                    date_parts.push(l10n.fmt("stats-finished-date", &[("date", long_date(last, l10n).into())]));
                }
            }
            (None, Some(last), _) => {
                date_parts.push(l10n.fmt("stats-finished-date", &[("date", long_date(last, l10n).into())]));
            }
            (None, None, _) => {}
        }
        if !book.finished
            && let Some((rem_mins, estimated)) = self.remaining
        {
            let total = short_duration(book.totals.secs + rem_mins * 60, l10n);
            let dur = if estimated { format!("~{total}") } else { total };
            date_parts.push(l10n.fmt("stats-est-total-inline", &[("duration", dur.into())]));
        }
        cx.line(&date_parts.join(" · "), t.small.gray(INK2), self.l.dates, HAlign::Left);

        if let (Some(rect), Some((avg, longest))) = (self.l.sittings, self.sittings) {
            let line = l10n.fmt(
                "stats-sittings-summary",
                &[("avg", short_duration(avg, l10n).into()), ("longest", short_duration(longest, l10n).into())],
            );
            cx.line(&line, t.caption.gray(INK2), rect, HAlign::Left);
        }

        if let (Some(strip), Some((_, totals))) = (self.l.week_strip, self.week) {
            draw_week_strip(cx, strip, totals);
        }

        let count = self.sessions.len();
        cx.section_label(&l10n.fmt("stats-reading-sessions", &[("count", count.into())]), self.l.label);
        self.pager.set(self.pager.page, count.div_ceil(self.per_page));
        let first = (self.pager.page * self.per_page).min(count);
        let shown = history.sessions_at(&self.sessions[first..(first + self.per_page).min(count)]);
        super::draw_sessions(cx, self.l.list, &shown, |e| short_date(e.day, today, l10n));
        self.pager.draw(cx);
        if let Some(reset) = &self.reset {
            reset.draw(cx);
        }
    }
}

/// Compact Mon–Sun bar strip showing reading time per weekday in a book's latest week.
fn draw_week_strip(cx: &mut DrawCx, rect: Rect, totals: [u64; 7]) {
    let t = cx.theme;
    let l10n = cx.l10n;
    let max_secs = totals.iter().copied().max().unwrap_or(0).max(1);
    let col_gap = t.mm(1.2);
    let col_w = ((rect.w - col_gap * 6) / 7).max(1);
    let label_h = line_h(t.caption);
    let bar_max_h = (rect.h - label_h - t.mm(1.0)).max(t.mm(1.6));
    let wide = col_w >= t.mm(14.0);
    for (i, &secs) in totals.iter().enumerate() {
        let x = rect.x + i as i32 * (col_w + col_gap);
        let track_h = t.mm(0.5).max(2);
        let base_y = rect.y + bar_max_h;
        cx.fill(Rect::new(x, base_y - track_h, col_w, track_h), FILL);
        if secs > 0 {
            let h =
                ((bar_max_h as u64 * secs + max_secs / 2) / max_secs).max(track_h as u64).min(bar_max_h as u64) as i32;
            cx.fill(Rect::new(x, base_y - h, col_w, h), INK);
        }
        let label = if wide && secs > 0 {
            format!("{} {}", l10n.t(WEEKDAY_SHORTS[i]), short_duration(secs, l10n))
        } else if wide {
            l10n.t(WEEKDAY_SHORTS[i]).into_owned()
        } else {
            l10n.t(WEEKDAY_INITIALS[i]).into_owned()
        };
        let style = if secs > 0 { t.caption.weight(Weight::SemiBold).gray(INK) } else { t.caption.gray(INK3) };
        cx.line(&label, style, Rect::new(x, base_y + t.mm(0.6), col_w, label_h), HAlign::Center);
    }
}

#[cfg(test)]
pub(super) fn fit_samples(t: &Theme, screen: Rect, l10n: L10n) -> Vec<crate::ui::fit::Parts> {
    use super::overview::kpi_cells;
    use crate::ui::fit::Parts;
    use verso_core::stats::Totals;
    let mut text = crate::gfx::TextRenderer::new();
    let s = super::tests::sample(t, screen, l10n);
    let b = &s.books;
    let panel = Rect::new(screen.x + t.margin, t.top_bar, screen.w - 2 * t.margin, screen.h - t.top_bar);
    let z = Sizes::new(t, compact(t, screen));
    let rows = (0..b.per_page()).map(|k| Rect { y: b.l.list.y + k as i32 * b.row_h, h: b.row_h, ..b.l.list });
    let mut parts = vec![
        Parts::new(
            "Reading stats books",
            panel,
            [s.tabs.rect(), b.filters.rect(), b.pager.rect()].into_iter().chain(rows),
        )
        .dense(z.seg_h)
        .title(b.l.count, text.width(&l10n.count("stats-books-finished-count", 999), t.small).ceil() as i32),
    ];
    // Also verify the 3-filter Weekly layout fits on every screen & locale.
    let mut wb = BooksTab::new(BookStateIds::default(), Some(HashSet::from(["a".into()])), HashMap::new(), l10n);
    wb.place(t, s.body, screen);
    wb.filter = BooksFilter::Weekly;
    let wrows = (0..wb.per_page()).map(|k| Rect {
        y: wb.l.list_weekly.y + k as i32 * wb.row_h,
        h: wb.row_h,
        ..wb.l.list_weekly
    });
    parts.push(
        Parts::new(
            "Reading stats books weekly",
            panel,
            [s.tabs.rect(), wb.filters.rect(), wb.pager.rect()].into_iter().chain(wrows),
        )
        .dense(z.seg_h)
        .title(wb.l.count, text.width(&l10n.count("stats-books-weekly-count", 99), t.small).ceil() as i32),
    );
    // A row keeps room for the title beside the widest right side.
    let bold = t.body.weight(Weight::SemiBold);
    let right = text
        .width(&l10n.t("stats-no-time-logged"), t.caption)
        .max(text.width(&short_duration(999 * 3600 + 59 * 60, l10n), bold))
        .ceil() as i32;
    let left = b.l.list.w - right - t.icon_small - t.mm(1.4) - t.mm(2.5);
    parts.push(Parts::new("Reading stats book row", panel, []).title(Rect { w: left, ..b.l.list }, t.mm(30.0)));
    let book = BookLine {
        id: "a".into(),
        title: "The Left Hand of Darkness".into(),
        authors: "Ursula K. Le Guin".into(),
        totals: Totals { secs: 3600, pages: 40, chars: 60_000, timed_secs: 3000, ..Default::default() },
        sessions: 40,
        days_read: 30,
        first_read: Day::parse("2026-11-01"),
        last_read: Day::parse("2026-11-30"),
        finished_dates: vec![],
        finished: false,
    };
    let sheet = BookSheet::new(t, screen, &book, (0..40).collect(), &s.history, Some((120, true)), true, l10n);
    let title = sheet.sheet.title_rect(t).unwrap();
    parts.push(
        Parts::new(
            "Reading stats book sheet",
            sheet.sheet.rect(),
            [sheet.pager.rect(), sheet.reset.as_ref().unwrap().rect()],
        )
        .dense(t.mm(7.5))
        .title(title, text.width("Speaker for the Dead", t.heading).ceil() as i32)
        .body(sheet.l.kpis, z.kpis_h(t))
        .body(sheet.l.list, session_h(t) * 3),
    );
    for (cell, label) in kpi_cells(sheet.l.kpis, &z).iter().zip([
        l10n.t("stats-kpi-time-read"),
        l10n.t("stats-kpi-reading-pace"),
        l10n.t("stats-kpi-pages-read"),
        l10n.t("stats-kpi-days-read"),
    ]) {
        let needed = text.width(&l10n.upper(&label), t.section).ceil() as i32;
        parts.push(Parts::new("Reading stats book sheet total label", panel, []).title(*cell, needed));
        let value = text.width(&duration(999 * 3600 + 59 * 60, l10n), z.kpi_value).ceil() as i32;
        parts.push(Parts::new("Reading stats book sheet total", panel, []).title(*cell, value));
    }
    let untimed = BookLine { totals: Totals::default(), finished: true, ..book };
    let sheet = BookSheet::new(t, screen, &untimed, Vec::new(), &s.history, None, false, l10n);
    let note =
        l10n.fmt("stats-untimed-finished-on", &[("date", long_date(Day::parse("2026-09-30").unwrap(), l10n).into())]);
    let needed = crate::ui::fit::text_h(&mut text, &note, t.body, sheet.l.note.w - 2 * t.mm(2.8)) + 2 * t.mm(2.8);
    parts.push(Parts::new("Reading stats untimed book sheet", sheet.sheet.rect(), []).body(sheet.l.note, needed));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use verso_core::stats::Totals;
    use verso_core::stats::store::ReadingSession;

    fn session(day: &str, secs: u64) -> ReadingSession {
        ReadingSession { book_id: "a".into(), date: day.into(), secs, end: secs, ..Default::default() }
    }

    fn entry<'a>(day: &str, session: &'a ReadingSession) -> Entry<'a> {
        Entry { day: Day::parse(day).unwrap(), session, title: "" }
    }

    #[test]
    fn weekly_summary_counts_on_time_sunday_and_streak() {
        let today = Day::parse("2026-12-29").unwrap(); // Tuesday
        let book = |dates: &[&str]| BookLine {
            id: "x".into(),
            title: String::new(),
            authors: String::new(),
            totals: Totals::default(),
            sessions: 0,
            days_read: 0,
            first_read: None,
            last_read: None,
            finished_dates: dates.iter().map(|d| Day::parse(d).unwrap()).collect(),
            finished: !dates.is_empty(),
        };
        let b1 = book(&["2026-12-26"]); // Sat (prev week)
        let b2 = book(&["2026-12-20"]); // Sun (2 weeks ago)
        let b3 = book(&["2026-12-12"]); // Sat (3 weeks ago)
        let b4 = book(&[]); // Reading
        let list = [&b1, &b2, &b3, &b4];
        let s = weekly_summary(&list, today);
        assert_eq!(s, WeeklySummary { finished: 3, on_time: 2, sunday: 1, streak_weeks: 3 });
    }

    #[test]
    fn sitting_summary_and_weekday_totals_aggregate_latest_week() {
        let s1 = session("2026-12-20", 1200); // Previous week Sunday
        let s2 = session("2026-12-28", 1800); // Mon (30m)
        let s3 = session("2026-12-28", 900); // Mon (15m -> 45m total)
        let s4 = session("2026-12-29", 3600); // Tue (60m)
        let entries =
            [entry("2026-12-20", &s1), entry("2026-12-28", &s2), entry("2026-12-28", &s3), entry("2026-12-29", &s4)];
        assert_eq!(sitting_summary(&entries), Some((1875, 3600)));
        assert_eq!(sitting_summary(&[]), None);
        let (monday, totals) = weekday_totals(&entries).unwrap();
        assert_eq!(monday, Day::parse("2026-12-28").unwrap());
        assert_eq!(totals, [2700, 3600, 0, 0, 0, 0, 0]);
    }
}
