//! Weekly Mon–Sat (+ Sunday catch-up / head-start) reading pace for a book
//! in a configured folder, shown on Home's Continue reading card.
//!
//! Mon–Sat divide the book into six equal 1/6 milestones. When another book in
//! the configured folder was already finished earlier this week (`Mon..=today`),
//! any other unfinished book in that folder enters head-start mode toward
//! Monday's 1/6 target for the rest of the week (through Sunday). Otherwise,
//! on Sunday, a book started before Sunday — or already at or past 50%
//! (cross-Kindle sync safeguard when the local `first_read_day` is missing or
//! today) — stays in catch-up mode with a 100% target; else it shows a head
//! start toward Monday's 1/6 target.
use std::path::Path;

use crate::i18n::L10n;
use crate::screens::format;
use verso_core::reader::reading_info::ReadingInfo;
use verso_core::stats::Day;

/// 1/6 of a book in basis points (rounded), matching Monday's target.
const ONE_SIXTH_BPS: u32 = 1_667;
/// Sunday fallback threshold for catch-up mode when `first_read_day` isn't
/// before today (e.g. synced from another device).
const SUNDAY_CATCHUP_BPS: u32 = 5_000;

/// What kind of day today is for the weekly reading pace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaceMode {
    /// Monday (`1`) through Saturday (`6`).
    ReadingDay(u8),
    /// Sunday catch-up: book started before Sunday (or already >= 50%).
    CatchUp,
    /// Head start toward Monday's 1/6 target (Sunday, or earlier in the week
    /// after finishing another book in the folder).
    HeadStart,
}

/// Page counts derived from `ReadingInfo` when numeric page labels exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PagePace {
    pub current: u32,
    pub total: u32,
    pub target: u32,
    pub mon_target: u32,
    /// `effective_current - target`: negative when behind, positive when ahead.
    pub delta: i32,
}

/// Computed weekly reading pace for the Continue reading card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeeklyPace {
    /// `1` (Mon) through `7` (Sun).
    pub weekday: u8,
    pub mode: PaceMode,
    /// Today's target in basis points (`0..=10_000`).
    pub target_bps: u32,
    /// Where the vertical tick is drawn on the progress bar (`0..=10_000`).
    pub tick_bps: u32,
    /// Draw the tick in lighter gray (Monday preview during Sunday head-start).
    pub tick_subtle: bool,
    /// Book progress clamped to `0..=10_000`.
    pub progress_bps: u32,
    pub pages: Option<PagePace>,
    /// Estimated reading minutes remaining to hit today's target when behind.
    pub target_remaining_mins: Option<u64>,
}

/// Whether `book_path` sits inside `folder` (component-safe prefix check).
pub fn book_in_folder(book_path: &Path, folder: &Path) -> bool {
    book_path.starts_with(folder)
}

/// Whether another book in `folder` (`book.id != current_book_id`) is
/// currently marked finished with a finish date in `today.monday()..=today`.
pub fn finished_another_book_this_week(
    store_root: &Path,
    books: &[verso_core::library::Book],
    folder: &Path,
    current_book_id: &str,
    today: Day,
) -> bool {
    let stats_books = verso_core::stats::store::read_books(store_root);
    if stats_books.books.is_empty() {
        return false;
    }
    let week_start = today.monday();
    books.iter().any(|book| {
        book.id != current_book_id
            && book_in_folder(&book.path, folder)
            && stats_books.books.get(&book.id).is_some_and(|rec| {
                rec.finished
                    && rec.finished_dates.iter().filter_map(|s| Day::parse(s)).any(|d| d >= week_start && d <= today)
            })
    })
}

/// Parses `(current, total)` from `info.book_page`, falling back to
/// `info.page_total`. Rejects hidden-section brackets like `"[2 / 3]"` and
/// non-numeric labels (e.g. roman numerals). For page spreads like
/// `"12–13 / 340"`, takes the right-most page number (`13`).
pub fn parse_page_progress(info: &ReadingInfo) -> Option<(u32, u32)> {
    parse_label(info.book_page.as_deref()).or_else(|| parse_label(Some(info.page_total.as_str())))
}

fn parse_label(label: Option<&str>) -> Option<(u32, u32)> {
    let label = label?.trim();
    if label.is_empty() || label.starts_with('[') || label.ends_with(']') {
        return None;
    }
    let (left, right) = label.split_once('/')?;
    if right.contains('/') {
        return None;
    }
    let current_part = left.trim().rsplit(['–', '-']).next()?.trim();
    let current = current_part.parse::<u32>().ok()?;
    let total = right.trim().parse::<u32>().ok()?;
    if total == 0 {
        return None;
    }
    Some((current.min(total), total))
}

/// Short weekday names matching `Day`'s Monday-first (`1..=7`) numbering.
const WEEKDAYS: [&str; 7] = [
    "weekday-short-1",
    "weekday-short-2",
    "weekday-short-3",
    "weekday-short-4",
    "weekday-short-5",
    "weekday-short-6",
    "weekday-short-7",
];

impl WeeklyPace {
    pub fn compute(
        progress_bps: u32,
        info: Option<&ReadingInfo>,
        first_read_day: Option<Day>,
        week_already_finished: bool,
        today: Day,
    ) -> Self {
        let progress_bps = progress_bps.min(10_000);
        let weekday = (today.0 - today.monday().0) as u8 + 1;
        let (mode, target_bps, tick_bps, tick_subtle) = if week_already_finished {
            (PaceMode::HeadStart, 0, ONE_SIXTH_BPS, true)
        } else if weekday <= 6 {
            let target = ((u32::from(weekday)) * 10_000 + 3) / 6;
            (PaceMode::ReadingDay(weekday), target, target, false)
        } else if first_read_day.is_some_and(|d| d < today) || progress_bps >= SUNDAY_CATCHUP_BPS {
            (PaceMode::CatchUp, 10_000, 10_000, false)
        } else {
            (PaceMode::HeadStart, 0, ONE_SIXTH_BPS, true)
        };

        let pages = info.and_then(parse_page_progress).map(|(current, total)| {
            let effective_current = if mode == PaceMode::HeadStart && progress_bps == 0 { 0 } else { current };
            let target = ((u64::from(total) * u64::from(target_bps) + 5_000) / 10_000) as u32;
            let mon_target = ((u64::from(total) + 3) / 6).max(1) as u32;
            let delta = effective_current as i32 - target as i32;
            PagePace { current: effective_current, total, target, mon_target, delta }
        });

        let behind = pages.as_ref().map_or(progress_bps < target_bps, |p| p.delta < 0);
        let target_remaining_mins = if behind && progress_bps < target_bps && progress_bps < 10_000 {
            info.and_then(|i| i.book_minutes).filter(|&m| m > 0).map(|book_mins| {
                let rem_bps = u64::from(10_000 - progress_bps);
                let need_bps = u64::from(target_bps - progress_bps);
                ((book_mins * need_bps + rem_bps / 2) / rem_bps).max(1)
            })
        } else {
            None
        };

        Self { weekday, mode, target_bps, tick_bps, tick_subtle, progress_bps, pages, target_remaining_mins }
    }

    /// Formats the `(left, right)` strings for the weekly pace row on Home.
    pub fn format_row(&self, l10n: L10n, estimated: bool) -> (String, String) {
        let day = l10n.t(WEEKDAYS[(self.weekday.clamp(1, 7) - 1) as usize]);
        let target_pct = (self.target_bps + 50) / 100;
        let cur_pct = (self.progress_bps + 50) / 100;
        let time_str = self.target_remaining_mins.map(|mins| {
            let dur = format::duration(mins as f32 * 60.0, l10n);
            if estimated && mins > 0 { format!("~{dur}") } else { dur }
        });

        match self.mode {
            PaceMode::ReadingDay(_) => {
                let behind = self.pages.as_ref().map_or(self.progress_bps < self.target_bps, |p| p.delta < 0);
                let met = self.pages.as_ref().map_or(self.progress_bps == self.target_bps, |p| p.delta == 0);
                if behind {
                    let left = match self.pages {
                        Some(p) => l10n.fmt(
                            "pace-target-pages",
                            &[("day", day.into()), ("percent", target_pct.into()), ("page", p.target.into())],
                        ),
                        None => l10n.fmt("pace-target", &[("day", day.into()), ("percent", target_pct.into())]),
                    };
                    let right = match (self.pages, time_str) {
                        (Some(p), Some(time)) => l10n.fmt(
                            "pace-left-pages-time",
                            &[("count", ((-p.delta) as u32).into()), ("time", time.into())],
                        ),
                        (Some(p), None) => l10n.count("pace-left-pages", (-p.delta) as usize),
                        (None, Some(time)) => {
                            let pct = target_pct.saturating_sub(cur_pct);
                            l10n.fmt("pace-left-pct-time", &[("percent", pct.into()), ("time", time.into())])
                        }
                        (None, None) => {
                            let pct = target_pct.saturating_sub(cur_pct);
                            l10n.fmt("pace-left-pct", &[("percent", pct.into())])
                        }
                    };
                    (left, right)
                } else if met {
                    let left = l10n.fmt("pace-met", &[("day", day.into())]);
                    let right = match self.pages {
                        Some(p) => l10n.fmt("pace-met-page", &[("page", p.current.into())]),
                        None => l10n.t("pace-met-short").into_owned(),
                    };
                    (left, right)
                } else {
                    let left = l10n.fmt("pace-ahead-label", &[("day", day.into())]);
                    let pct = cur_pct.saturating_sub(target_pct);
                    let right = match self.pages {
                        Some(p) => {
                            l10n.fmt("pace-ahead-pages", &[("pages", p.delta.max(0).into()), ("percent", pct.into())])
                        }
                        None => l10n.fmt("pace-ahead-pct", &[("percent", pct.into())]),
                    };
                    (left, right)
                }
            }
            PaceMode::CatchUp => {
                let behind = self.pages.as_ref().map_or(self.progress_bps < 10_000, |p| p.delta < 0);
                if behind && self.progress_bps < 10_000 {
                    let left = l10n.fmt("pace-catchup", &[("day", day.into())]);
                    let right = match (self.pages, time_str) {
                        (Some(p), Some(time)) => l10n.fmt(
                            "pace-left-pages-time",
                            &[("count", ((-p.delta) as u32).into()), ("time", time.into())],
                        ),
                        (Some(p), None) => l10n.count("pace-left-pages", (-p.delta) as usize),
                        (None, Some(time)) => {
                            let pct = 100u32.saturating_sub(cur_pct);
                            l10n.fmt("pace-left-pct-time", &[("percent", pct.into()), ("time", time.into())])
                        }
                        (None, None) => {
                            let pct = 100u32.saturating_sub(cur_pct);
                            l10n.fmt("pace-left-pct", &[("percent", pct.into())])
                        }
                    };
                    (left, right)
                } else {
                    let left = l10n.fmt("pace-finished", &[("day", day.into())]);
                    (left, "100%".to_owned())
                }
            }
            PaceMode::HeadStart => {
                let left = l10n.fmt("pace-headstart", &[("day", day.into())]);
                let right = match self.pages {
                    Some(p) if p.current > 0 => {
                        l10n.fmt("pace-ahead-pages", &[("pages", p.current.into()), ("percent", cur_pct.into())])
                    }
                    Some(p) => l10n.fmt("pace-headstart-zero-pages", &[("page", p.mon_target.into())]),
                    None if self.progress_bps > 0 => l10n.fmt("pace-ahead-pct", &[("percent", cur_pct.into())]),
                    None => l10n.t("pace-headstart-zero").into_owned(),
                };
                (left, right)
            }
        }
    }
    /// Formats a compact one-slot label for the reader's header or footer bar.
    pub fn format_compact(&self, l10n: L10n, estimated: bool) -> String {
        let day = l10n.t(WEEKDAYS[(self.weekday.clamp(1, 7) - 1) as usize]);
        let target_pct = (self.target_bps + 50) / 100;
        let cur_pct = (self.progress_bps + 50) / 100;
        let time_str = self.target_remaining_mins.map(|mins| {
            let dur = crate::screens::stats::short_duration(mins * 60, l10n);
            if estimated && mins > 0 { format!("~{dur}") } else { dur }
        });
        let format_behind = || match (self.pages, time_str.clone()) {
            (Some(p), Some(time)) => l10n.fmt(
                "pace-bar-left-pages-time",
                &[("day", day.as_ref().into()), ("count", ((-p.delta) as u32).into()), ("time", time.into())],
            ),
            (Some(p), None) => {
                l10n.fmt("pace-bar-left-pages", &[("day", day.as_ref().into()), ("count", ((-p.delta) as u32).into())])
            }
            (None, Some(time)) => {
                let pct = target_pct.saturating_sub(cur_pct);
                l10n.fmt(
                    "pace-bar-left-pct-time",
                    &[("day", day.as_ref().into()), ("percent", pct.into()), ("time", time.into())],
                )
            }
            (None, None) => {
                let pct = target_pct.saturating_sub(cur_pct);
                l10n.fmt("pace-bar-left-pct", &[("day", day.as_ref().into()), ("percent", pct.into())])
            }
        };
        match self.mode {
            PaceMode::ReadingDay(_) => {
                let behind = self.pages.as_ref().map_or(self.progress_bps < self.target_bps, |p| p.delta < 0);
                let met = self.pages.as_ref().map_or(self.progress_bps == self.target_bps, |p| p.delta == 0);
                if behind {
                    format_behind()
                } else if met {
                    l10n.fmt("pace-bar-met", &[("day", day.as_ref().into())])
                } else {
                    match self.pages {
                        Some(p) => l10n.fmt(
                            "pace-bar-ahead-pages",
                            &[("day", day.as_ref().into()), ("pages", p.delta.max(0).into())],
                        ),
                        None => {
                            let pct = cur_pct.saturating_sub(target_pct);
                            l10n.fmt("pace-bar-ahead-pct", &[("day", day.as_ref().into()), ("percent", pct.into())])
                        }
                    }
                }
            }
            PaceMode::CatchUp => {
                let behind = self.pages.as_ref().map_or(self.progress_bps < 10_000, |p| p.delta < 0);
                if behind && self.progress_bps < 10_000 {
                    format_behind()
                } else {
                    l10n.fmt("pace-bar-done", &[("day", day.as_ref().into())])
                }
            }
            PaceMode::HeadStart => match self.pages {
                Some(p) if p.current > 0 => {
                    l10n.fmt("pace-bar-ahead-pages", &[("day", day.as_ref().into()), ("pages", p.current.into())])
                }
                Some(_) => l10n.fmt("pace-bar-zero-pages", &[("day", day.as_ref().into())]),
                None if self.progress_bps > 0 => {
                    l10n.fmt("pace-bar-ahead-pct", &[("day", day.as_ref().into()), ("percent", cur_pct.into())])
                }
                None => l10n.fmt("pace-bar-zero-pct", &[("day", day.as_ref().into())]),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(book_page: Option<&str>, page_total: &str, book_minutes: Option<u64>) -> ReadingInfo {
        ReadingInfo {
            book_page: book_page.map(str::to_owned),
            page_total: page_total.to_owned(),
            book_minutes,
            ..ReadingInfo::default()
        }
    }

    fn day(s: &str) -> Day {
        Day::parse(s).unwrap()
    }

    #[test]
    fn mon_to_sat_milestones_match_sixths() {
        // 2026-12-28 is a Monday.
        let expected = [
            ("2026-12-28", 1, 1_667),
            ("2026-12-29", 2, 3_333),
            ("2026-12-30", 3, 5_000),
            ("2026-12-31", 4, 6_667),
            ("2027-01-01", 5, 8_333),
            ("2027-01-02", 6, 10_000),
        ];
        for (date, weekday, target_bps) in expected {
            let p = WeeklyPace::compute(0, None, None, false, day(date));
            assert_eq!(p.weekday, weekday, "{date}");
            assert_eq!(p.mode, PaceMode::ReadingDay(weekday), "{date}");
            assert_eq!(p.target_bps, target_bps, "{date}");
            assert_eq!(p.tick_bps, target_bps, "{date}");
            assert!(!p.tick_subtle, "{date}");
        }
    }

    #[test]
    fn reading_day_behind_met_and_ahead() {
        let tue = day("2026-12-29");
        let wed = day("2026-12-30");

        // Behind on Tuesday: 21% (p. 74 / 350) vs 33% (p. 117), 379 min left in book.
        let behind = WeeklyPace::compute(2_100, Some(&info(None, "74 / 350", Some(379))), None, false, tue);
        assert_eq!(behind.pages, Some(PagePace { current: 74, total: 350, target: 117, mon_target: 58, delta: -43 }));
        // 379 * (3333 - 2100) / (10000 - 2100) = 379 * 1233 / 7900 = 59.15 -> 59.
        assert_eq!(behind.target_remaining_mins, Some(59));

        // Exactly met on Wednesday: 50% (p. 175 / 350).
        let met = WeeklyPace::compute(5_000, Some(&info(None, "175 / 350", Some(240))), None, false, wed);
        assert_eq!(met.pages.unwrap().delta, 0);
        assert_eq!(met.target_remaining_mins, None);

        // Ahead on Wednesday: 58% (p. 203 / 350) vs 50% (p. 175).
        let ahead = WeeklyPace::compute(5_800, Some(&info(None, "203 / 350", Some(200))), None, false, wed);
        assert_eq!(ahead.pages.unwrap().delta, 28);
        assert_eq!(ahead.target_remaining_mins, None);
    }

    #[test]
    fn sunday_catchup_and_headstart_rules() {
        let sun = day("2027-01-03");
        let sat = day("2027-01-02");

        // Started before Sunday: catch-up even at low progress.
        let prior = WeeklyPace::compute(2_000, Some(&info(None, "70 / 350", Some(384))), Some(sat), false, sun);
        assert_eq!(prior.mode, PaceMode::CatchUp);
        assert_eq!((prior.target_bps, prior.tick_bps, prior.tick_subtle), (10_000, 10_000, false));
        assert_eq!(prior.target_remaining_mins, Some(384));

        // Cross-Kindle safeguard: no local prior day (or today), progress >= 50% -> catch-up.
        let synced_none = WeeklyPace::compute(8_600, Some(&info(None, "301 / 350", Some(67))), None, false, sun);
        assert_eq!(synced_none.mode, PaceMode::CatchUp);
        assert_eq!(synced_none.pages.unwrap().delta, -49);
        assert_eq!(synced_none.target_remaining_mins, Some(67));

        let synced_today = WeeklyPace::compute(5_000, None, Some(sun), false, sun);
        assert_eq!(synced_today.mode, PaceMode::CatchUp);

        // Started on Sunday (or unset) with < 50% -> head start.
        let fresh = WeeklyPace::compute(0, Some(&info(None, "1 / 350", Some(480))), Some(sun), false, sun);
        assert_eq!(fresh.mode, PaceMode::HeadStart);
        assert_eq!((fresh.target_bps, fresh.tick_bps, fresh.tick_subtle), (0, ONE_SIXTH_BPS, true));
        assert_eq!(fresh.pages.unwrap().current, 0);
        assert_eq!(fresh.pages.unwrap().mon_target, 58);
        assert_eq!(fresh.target_remaining_mins, None);

        let started = WeeklyPace::compute(900, Some(&info(None, "32 / 350", Some(437))), Some(sun), false, sun);
        assert_eq!(started.mode, PaceMode::HeadStart);
        assert_eq!(started.pages.unwrap().current, 32);
        assert_eq!(started.target_remaining_mins, None);
    }

    #[test]
    fn early_finish_puts_next_book_in_headstart_until_monday() {
        let l10n = L10n::default();
        let fri = day("2027-01-01");
        let sat = day("2027-01-02");
        let sun = day("2027-01-03");
        let mon = day("2027-01-04");

        // Friday, Saturday, and Sunday stay in HeadStart even past 50% / started earlier.
        for (today, progress_bps, first_day) in [(fri, 900, None), (sat, 2_500, Some(fri)), (sun, 6_000, Some(fri))] {
            let p = WeeklyPace::compute(progress_bps, Some(&info(None, "32 / 350", Some(400))), first_day, true, today);
            assert_eq!(p.mode, PaceMode::HeadStart, "{today}");
            assert_eq!((p.target_bps, p.tick_bps, p.tick_subtle), (0, ONE_SIXTH_BPS, true), "{today}");
            assert_eq!(p.target_remaining_mins, None, "{today}");
        }

        let fri_pace = WeeklyPace::compute(900, Some(&info(None, "32 / 350", None)), None, true, fri);
        assert_eq!(fri_pace.format_compact(l10n, false), "Fri: +32 p.");
        assert_eq!(fri_pace.format_row(l10n, false).0, "Fri · Head start");

        // On Monday the new week begins normally.
        let mon_pace = WeeklyPace::compute(900, Some(&info(None, "32 / 350", None)), Some(fri), false, mon);
        assert_eq!(mon_pace.mode, PaceMode::ReadingDay(1));
        assert_eq!(
            (mon_pace.target_bps, mon_pace.tick_bps, mon_pace.tick_subtle),
            (ONE_SIXTH_BPS, ONE_SIXTH_BPS, false)
        );
    }

    #[test]
    fn finished_another_book_this_week_filters_by_folder_id_and_week() {
        use verso_core::library::{Book, Cover, Metadata, Stamp};
        use verso_core::stats::store::{Finish, record_finished};

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let folder = Path::new("/books/Pulitzer");
        let make_book = |id: &str, path: &str| Book {
            path: path.into(),
            id: id.into(),
            annotation_id: String::new(),
            legacy_id: String::new(),
            fingerprint: String::new(),
            fingerprint_attempted: false,
            stamp: Stamp { size: 0, modified_secs: 0, modified_nanos: 0 },
            metadata: Metadata::default(),
            error: None,
            cover: Cover::default(),
            cover_seed: None,
            available: true,
            metadata_pending: false,
            drm_protected: false,
            audio: None,
            storyteller: None,
        };
        let books = vec![
            make_book("this_week", "/books/Pulitzer/a.epub"),
            make_book("next_book", "/books/Pulitzer/b.epub"),
            make_book("unmarked", "/books/Pulitzer/c.epub"),
            make_book("last_week", "/books/Pulitzer/d.epub"),
            make_book("other_folder", "/books/Other/e.epub"),
        ];
        record_finished(
            root,
            &[
                (Finish { id: "this_week".into(), finished: true, day: Some(day("2027-01-01")), undone: false }, None),
                (Finish { id: "unmarked".into(), finished: false, day: Some(day("2027-01-01")), undone: false }, None),
                (Finish { id: "last_week".into(), finished: true, day: Some(day("2026-12-27")), undone: false }, None),
                (
                    Finish { id: "other_folder".into(), finished: true, day: Some(day("2027-01-01")), undone: false },
                    None,
                ),
            ],
        )
        .unwrap();

        // Another finished book in the same folder this week triggers HeadStart Fri–Sun.
        assert!(finished_another_book_this_week(root, &books, folder, "next_book", day("2027-01-01")));
        assert!(finished_another_book_this_week(root, &books, folder, "next_book", day("2027-01-02")));
        assert!(finished_another_book_this_week(root, &books, folder, "next_book", day("2027-01-03")));
        // Monday starts a new week.
        assert!(!finished_another_book_this_week(root, &books, folder, "next_book", day("2027-01-04")));
        // The finished book itself does not self-trigger.
        assert!(!finished_another_book_this_week(root, &books, folder, "this_week", day("2027-01-01")));
        // A different folder with no finish this week does not trigger.
        assert!(!finished_another_book_this_week(
            root,
            &books,
            Path::new("/books/Empty"),
            "next_book",
            day("2027-01-01")
        ));
        // Only the last_week / unmarked books in a separate folder do not trigger.
        let non_matching = vec![books[1].clone(), books[2].clone(), books[3].clone(), books[4].clone()];
        assert!(!finished_another_book_this_week(root, &non_matching, folder, "next_book", day("2027-01-01")));
    }

    #[test]
    fn parses_page_labels_and_falls_back_cleanly() {
        assert_eq!(parse_page_progress(&info(Some("74 / 350"), "80 / 400", None)), Some((74, 350)));
        assert_eq!(parse_page_progress(&info(Some("12–13 / 340"), "15 / 350", None)), Some((13, 340)));
        assert_eq!(parse_page_progress(&info(Some("12-13 / 340"), "15 / 350", None)), Some((13, 340)));
        assert_eq!(parse_page_progress(&info(Some("[2 / 3]"), "74 / 350", None)), Some((74, 350)));
        assert_eq!(parse_page_progress(&info(Some("iv"), "10 / 200", None)), Some((10, 200)));
        assert_eq!(parse_page_progress(&info(Some("iv"), "[2 / 3]", None)), None);
        assert_eq!(parse_page_progress(&info(Some("400 / 350"), "", None)), Some((350, 350)));
        assert_eq!(parse_page_progress(&info(None, "5 / 0", None)), None);
    }

    #[test]
    fn folder_matching_is_component_safe() {
        let folder = Path::new("/mnt/us/books/Pulitzer");
        assert!(book_in_folder(Path::new("/mnt/us/books/Pulitzer/book.epub"), folder));
        assert!(book_in_folder(Path::new("/mnt/us/books/Pulitzer/2024/book.epub"), folder));
        assert!(!book_in_folder(Path::new("/mnt/us/books/Pulitzer2/book.epub"), folder));
        assert!(!book_in_folder(Path::new("/mnt/us/books/other.epub"), folder));
    }

    #[test]
    fn compact_bar_formats_all_modes() {
        let l10n = L10n::default();
        let tue = day("2026-12-29");
        let sun = day("2027-01-03");
        let behind = WeeklyPace::compute(2_100, Some(&info(None, "74 / 350", Some(379))), None, false, tue);
        assert_eq!(behind.format_compact(l10n, true), "Tue: −43 p. (~59 min)");
        let behind_pct = WeeklyPace::compute(2_100, None, None, false, tue);
        assert_eq!(behind_pct.format_compact(l10n, false), "Tue: −12%");
        let met = WeeklyPace::compute(3_333, Some(&info(None, "117 / 350", Some(240))), None, false, tue);
        assert_eq!(met.format_compact(l10n, false), "Tue: on pace");
        let ahead =
            WeeklyPace::compute(5_800, Some(&info(None, "203 / 350", Some(200))), None, false, day("2026-12-30"));
        assert_eq!(ahead.format_compact(l10n, false), "Wed: +28 p.");
        let catchup = WeeklyPace::compute(8_600, Some(&info(None, "301 / 350", Some(67))), None, false, sun);
        assert_eq!(catchup.format_compact(l10n, false), "Sun: −49 p. (1h 7m)");
        let headstart = WeeklyPace::compute(900, Some(&info(None, "32 / 350", None)), Some(sun), false, sun);
        assert_eq!(headstart.format_compact(l10n, false), "Sun: +32 p.");
        let fresh = WeeklyPace::compute(0, Some(&info(None, "1 / 350", None)), Some(sun), false, sun);
        assert_eq!(fresh.format_compact(l10n, false), "Sun: 0 p.");
    }
}
