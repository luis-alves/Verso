#![cfg_attr(not(test), allow(dead_code, unused_imports))]
//! Sending reading stats, against the fake server.
use super::super::stats::{Hooks as StatsHooks, LibraryBook};
use super::*;
use crate::stats::store::{self, BookRecord, Books, ReadingSession, Year};
use crate::sync::stats::{StatsBatch, StatsReply, StatsState};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct FakeStats {
    error: Mutex<Option<SyncError>>,
    /// When set, subtracts this many from `accepted_sessions`.
    short_sessions: Mutex<usize>,
    /// Optional callback run on each batch (for checking Wi-Fi holds, etc.).
    on_batch: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    library: Mutex<HashMap<String, LibraryBook>>,
    sent: Mutex<Vec<StatsBatch>>,
}

impl Fake {
    pub(super) fn take_stats(&self, batch: &StatsBatch) -> Result<StatsReply, SyncError> {
        lock(&self.requests).push(format!("STATS s={} b={}", batch.sessions.len(), batch.books.len()));
        lock(&self.stats.sent).push(batch.clone());
        let on_batch = lock(&self.stats.on_batch).clone();
        if let Some(on_batch) = on_batch {
            on_batch();
        }
        if let Some(error) = lock(&self.stats.error).clone() {
            return Err(error);
        }
        let short = *lock(&self.stats.short_sessions);
        Ok(StatsReply {
            accepted_sessions: batch.sessions.len().saturating_sub(short),
            accepted_books: batch.books.len(),
        })
    }
}

pub(super) fn hooks(fake: &Arc<Fake>, data_root: PathBuf) -> StatsHooks {
    let library = fake.clone();
    StatsHooks {
        data_root,
        library: Box::new(move || lock(&library.stats.library).clone()),
        device_name: "Kindle Scribe".into(),
    }
}

fn write_year(data: &Path, year: i32, sessions: Vec<ReadingSession>) {
    let dir = store::dir(data);
    std::fs::create_dir_all(&dir).unwrap();
    let file = Year { version: store::VERSION, sessions };
    crate::store::atomic(&dir.join(format!("{year}.json")), &file).unwrap();
}

fn write_books(data: &Path, books: std::collections::BTreeMap<String, BookRecord>) {
    let dir = store::dir(data);
    std::fs::create_dir_all(&dir).unwrap();
    let file = Books { version: store::VERSION, seeded: true, books };
    crate::store::atomic(&dir.join("books.json"), &file).unwrap();
}

fn session(id: u64, book_id: &str, date: &str, start: u64, secs: u64) -> ReadingSession {
    ReadingSession {
        id,
        book_id: book_id.into(),
        date: date.into(),
        start,
        end: start + secs,
        tz_offset_mins: 0,
        secs,
        pages: secs / 30,
        chars: secs * 20,
        timed_secs: secs,
        listening_secs: 0,
    }
}

fn stats_state(data: &Path) -> StatsState {
    StatsState::load(&StatsState::path(data)).unwrap()
}

fn setup_stats() -> Setup {
    let t = setup_with(Some(Direction::Automatic), Box::new(|_, _, _| Ok(None)));
    lock(&t.config).check = Direction::Manual;
    lock(&t.config).set_send_stats(true);
    let lib = LibraryBook {
        path: t.book.path.clone(),
        available: true,
        title: "Dune".into(),
        authors: "Frank Herbert".into(),
        language: "en".into(),
    };
    lock(&t.fake.stats.library).insert("a".into(), lib);
    t
}

#[test]
fn initial_backfill_chunks_sessions_and_links_known_books() {
    let t = setup_stats();
    let mut s2025 = Vec::new();
    for id in 1..=120u64 {
        s2025.push(session(id, "a", "2025-12-01", 1_733_000_000 + id * 100, 60));
    }
    let mut s2026 = Vec::new();
    for id in 1..=130u64 {
        let book = if id <= 100 { "a" } else { "old" };
        s2026.push(session(id, book, "2026-01-01", 1_735_690_000 + id * 100, 120));
    }
    write_year(&t.data, 2025, s2025);
    write_year(&t.data, 2026, s2026);
    write_books(
        &t.data,
        std::collections::BTreeMap::from([
            (
                "a".into(),
                BookRecord {
                    title: "Dune".into(),
                    authors: "Frank Herbert".into(),
                    finished: true,
                    finished_dates: vec!["2026-01-02".into()],
                },
            ),
            (
                "old".into(),
                BookRecord {
                    title: "Deleted Classic".into(),
                    authors: "Old Author".into(),
                    finished: false,
                    finished_dates: vec![],
                },
            ),
        ]),
    );

    assert_eq!(t.sync_now(), Ok(()));
    let sent = lock(&t.fake.stats.sent).clone();
    assert_eq!(sent.len(), 2, "250 sessions chunked into 200 + 50");
    assert_eq!(sent[0].device, "Kindle Scribe");
    assert_eq!(sent[0].device_id, "KINDLE");
    assert_eq!(sent[0].sessions.len(), 200);
    assert_eq!(sent[1].sessions.len(), 50);

    // Book `a` has its document key; deleted book `old` omits `document`.
    let all_books: Vec<_> = sent.iter().flat_map(|b| b.books.iter()).collect();
    let book_a = all_books.iter().find(|b| b.book_id == "a").unwrap();
    assert_eq!(book_a.document.as_deref(), Some("a.epub"));
    assert_eq!(book_a.filename.as_deref(), Some("a.epub"));
    assert_eq!(book_a.language.as_deref(), Some("en"));
    assert!(book_a.finished);
    assert_eq!(book_a.finished_dates, ["2026-01-02"]);
    let book_old = all_books.iter().find(|b| b.book_id == "old").unwrap();
    assert_eq!(book_old.document, None);
    assert_eq!(book_old.title, "Deleted Classic");

    let state = stats_state(&t.data);
    assert!(state.backfilled);
    assert_eq!(state.sessions.get(&2025).unwrap().len(), 120);
    assert_eq!(state.sessions.get(&2026).unwrap().len(), 130);

    // Second sync sends nothing.
    lock(&t.fake.stats.sent).clear();
    t.service.send(Job::Flush { trigger: Trigger::Close, battery: None });
    t.service.wait_idle();
    assert!(lock(&t.fake.stats.sent).is_empty());
}

#[test]
fn watermark_advances_only_when_accepted_sessions_matches() {
    let t = setup_stats();
    write_year(&t.data, 2026, vec![session(1, "a", "2026-02-01", 1_738_000_000, 60)]);
    *lock(&t.fake.stats.short_sessions) = 1;

    t.service.send(Job::Flush { trigger: Trigger::Close, battery: None });
    t.service.wait_idle();
    assert_eq!(lock(&t.fake.stats.sent).len(), 1);
    let state = stats_state(&t.data);
    assert!(state.sessions.is_empty(), "short accepted_sessions must not advance watermark");
    assert!(!state.backfilled);

    // Next sync retries the exact same session and advances once accepted.
    *lock(&t.fake.stats.short_sessions) = 0;
    t.service.send(Job::Flush { trigger: Trigger::Joined, battery: None });
    t.service.wait_idle();
    assert_eq!(lock(&t.fake.stats.sent).len(), 2);
    assert_eq!(lock(&t.fake.stats.sent)[1].sessions[0].id, 1);
    let state = stats_state(&t.data);
    assert!(state.backfilled);
    assert_eq!(state.sessions[&2026][&1].secs, 60);
}

#[test]
fn checkpoint_growth_repushes_existing_session() {
    let t = setup_stats();
    write_year(&t.data, 2026, vec![session(7, "a", "2026-02-01", 1_738_000_000, 120)]);
    t.service.send(Job::Flush { trigger: Trigger::Close, battery: None });
    t.service.wait_idle();
    assert_eq!(lock(&t.fake.stats.sent).len(), 1);
    assert_eq!(lock(&t.fake.stats.sent)[0].sessions[0].secs, 120);

    // Grow the same session's secs/end/pages/chars/timed_secs.
    write_year(&t.data, 2026, vec![session(7, "a", "2026-02-01", 1_738_000_000, 360)]);
    t.push("/body/p[2]");
    let sent = lock(&t.fake.stats.sent).clone();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].sessions.len(), 1);
    assert_eq!(sent[1].sessions[0].id, 7);
    assert_eq!(sent[1].sessions[0].secs, 360);
    assert_eq!(sent[1].sessions[0].end, 1_738_000_360);
    assert_eq!(stats_state(&t.data).sessions[&2026][&7].secs, 360);
}

#[test]
fn finished_book_update_pushes_without_new_sessions() {
    let t = setup_stats();
    write_year(&t.data, 2026, vec![session(1, "a", "2026-02-01", 1_738_000_000, 60)]);
    write_books(
        &t.data,
        std::collections::BTreeMap::from([(
            "a".into(),
            BookRecord {
                title: "Dune".into(),
                authors: "Frank Herbert".into(),
                finished: false,
                finished_dates: vec![],
            },
        )]),
    );
    t.service.send(Job::Flush { trigger: Trigger::Close, battery: None });
    t.service.wait_idle();
    assert_eq!(lock(&t.fake.stats.sent).len(), 1);

    write_books(
        &t.data,
        std::collections::BTreeMap::from([(
            "a".into(),
            BookRecord {
                title: "Dune".into(),
                authors: "Frank Herbert".into(),
                finished: true,
                finished_dates: vec!["2026-02-02".into()],
            },
        )]),
    );
    t.service.send(Job::Flush { trigger: Trigger::Joined, battery: None });
    t.service.wait_idle();
    let sent = lock(&t.fake.stats.sent).clone();
    assert_eq!(sent.len(), 2);
    assert!(sent[1].sessions.is_empty());
    assert_eq!(sent[1].books.len(), 1);
    assert!(sent[1].books[0].finished);
    assert_eq!(sent[1].books[0].finished_dates, ["2026-02-02"]);
}

#[test]
fn network_and_server_errors_preserve_retry_without_breaking_progress() {
    let t = setup_stats();
    write_year(&t.data, 2026, vec![session(1, "a", "2026-02-01", 1_738_000_000, 60)]);

    for err in [SyncError::Network("timeout".into()), SyncError::Status(500)] {
        *lock(&t.fake.stats.error) = Some(err);
        t.push("/body/p[2]");
        assert_eq!(t.service.status().last.unwrap().1, Ok(()), "progress sync still succeeds");
        assert!(stats_state(&t.data).sessions.is_empty(), "watermark stays unset");
        assert!(!t.service.status().stats_unsupported_for(&lock(&t.config)));
    }

    *lock(&t.fake.stats.error) = None;
    t.service.send(Job::Flush { trigger: Trigger::Joined, battery: None });
    t.service.wait_idle();
    assert_eq!(stats_state(&t.data).sessions[&2026][&1].secs, 60);
}

#[test]
fn status_404_and_405_mark_unsupported_silently_until_rechecked() {
    for code in [404, 405] {
        let t = setup_stats();
        write_year(&t.data, 2026, vec![session(1, "a", "2026-02-01", 1_738_000_000, 60)]);
        *lock(&t.fake.stats.error) = Some(SyncError::Status(code));
        t.push("/body/p[2]");
        assert_eq!(t.service.status().last.unwrap().1, Ok(()), "progress sync succeeds on {code}");
        assert!(stats_state(&t.data).unsupported, "{code} marks unsupported");
        assert!(t.service.status().stats_unsupported_for(&lock(&t.config)));

        // Subsequent automatic sync skips stats silently.
        lock(&t.fake.stats.sent).clear();
        t.service.send(Job::Flush { trigger: Trigger::Close, battery: None });
        t.service.wait_idle();
        assert!(lock(&t.fake.stats.sent).is_empty(), "skips after {code}");

        // SyncNow re-checks and succeeds once server supports stats.
        *lock(&t.fake.stats.error) = None;
        assert_eq!(t.sync_now(), Ok(()));
        assert!(!stats_state(&t.data).unsupported);
        assert!(!t.service.status().stats_unsupported_for(&lock(&t.config)));
        assert_eq!(stats_state(&t.data).sessions[&2026][&1].secs, 60);
    }
}

#[test]
fn wake_reading_and_sync_now_hold_trigger_stats_sync() {
    let wifi = FakeNetwork::auto();
    let held_during = Arc::new(Mutex::new(Vec::new()));
    let wifi_reach = wifi.clone();
    let reach: Box<Reach> = Box::new(move |trigger, battery, rule| {
        super::reach(&*wifi_reach, Duration::from_millis(20), trigger, battery, rule)
    });
    let t = setup_with(Some(Direction::Automatic), reach);
    lock(&t.config).check = Direction::Manual;
    lock(&t.config).set_send_stats(true);
    write_year(&t.data, 2026, vec![session(1, "a", "2026-02-01", 1_738_000_000, 60)]);
    let during = held_during.clone();
    let wifi_cb = wifi.clone();
    *lock(&t.fake.stats.on_batch) = Some(Arc::new(move || lock(&during).push(wifi_cb.held())));

    assert_eq!(t.sync_now(), Ok(()));
    assert_eq!((&lock(&held_during)[..], wifi.held()), (&[true][..], false), "Wi-Fi held across stats, then released");

    // Wake pull triggers stats sync when a new session exists.
    write_year(
        &t.data,
        2026,
        vec![session(1, "a", "2026-02-01", 1_738_000_000, 60), session(2, "a", "2026-02-02", 1_738_086_400, 90)],
    );
    t.pull(Trigger::Wake);
    assert_eq!(stats_state(&t.data).sessions[&2026][&2].secs, 90);

    // Reading push triggers stats sync too.
    write_year(
        &t.data,
        2026,
        vec![
            session(1, "a", "2026-02-01", 1_738_000_000, 60),
            session(2, "a", "2026-02-02", 1_738_086_400, 90),
            session(3, "a", "2026-02-03", 1_738_172_800, 120),
        ],
    );
    t.push_for("/body/p[3]", Trigger::Reading);
    assert_eq!(stats_state(&t.data).sessions[&2026][&3].secs, 120);
}
