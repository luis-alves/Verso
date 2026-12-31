use super::*;
use serde_json::{Value, json};

fn sample_book(id: &str, document: Option<&str>) -> StatsBook {
    StatsBook {
        book_id: id.into(),
        document: document.map(str::to_owned),
        title: "Book Title".into(),
        authors: "Author Name".into(),
        filename: Some("book.epub".into()),
        language: Some("en".into()),
        finished: false,
        finished_dates: vec!["2026-11-23".into()],
    }
}

fn sample_session(id: u64, book_id: &str, document: Option<&str>, secs: u64, end: u64) -> StatsSession {
    StatsSession {
        id,
        book_id: book_id.into(),
        document: document.map(str::to_owned),
        date: "2026-12-30".into(),
        start: 1_735_580_000,
        end,
        tz_offset_mins: -300,
        secs,
        pages: 28,
        chars: 41_200,
        timed_secs: 1_540,
        listening_secs: 0,
    }
}

#[test]
fn wire_payload_matches_companion_contract() {
    let batch = StatsBatch {
        device: "Kindle Scribe".into(),
        device_id: "device-uuid".into(),
        books: vec![sample_book("b1", Some("deadbeef"))],
        sessions: vec![sample_session(42, "b1", Some("deadbeef"), 1_620, 1_735_581_800)],
    };
    let value: Value = serde_json::to_value(&batch).unwrap();
    assert_eq!(
        value,
        json!({
            "device": "Kindle Scribe",
            "device_id": "device-uuid",
            "books": [
                {
                    "book_id": "b1",
                    "document": "deadbeef",
                    "title": "Book Title",
                    "authors": "Author Name",
                    "filename": "book.epub",
                    "language": "en",
                    "finished": false,
                    "finished_dates": ["2026-11-23"]
                }
            ],
            "sessions": [
                {
                    "id": 42,
                    "book_id": "b1",
                    "document": "deadbeef",
                    "date": "2026-12-30",
                    "start": 1_735_580_000,
                    "end": 1_735_581_800,
                    "tz_offset_mins": -300,
                    "secs": 1_620,
                    "pages": 28,
                    "chars": 41_200,
                    "timed_secs": 1_540,
                    "listening_secs": 0
                }
            ]
        })
    );

    // Optional fields are omitted when None.
    let minimal_book = StatsBook {
        book_id: "old".into(),
        document: None,
        title: "Old Book".into(),
        authors: "Someone".into(),
        filename: None,
        language: None,
        finished: true,
        finished_dates: vec![],
    };
    let minimal_session = sample_session(1, "old", None, 60, 1_735_580_060);
    let minimal_value = serde_json::to_value(StatsBatch {
        device: "Verso".into(),
        device_id: "id".into(),
        books: vec![minimal_book],
        sessions: vec![minimal_session],
    })
    .unwrap();
    assert!(minimal_value["books"][0].get("document").is_none());
    assert!(minimal_value["books"][0].get("filename").is_none());
    assert!(minimal_value["books"][0].get("language").is_none());
    assert!(minimal_value["sessions"][0].get("document").is_none());
    assert_eq!(minimal_value["sessions"][0]["listening_secs"], 0);
}

#[test]
fn state_persists_scopes_by_login_and_detects_checkpoint_growth() {
    let dir = tempfile::tempdir().unwrap();
    let path = StatsState::path(dir.path());
    let mut state = StatsState::load(&path).unwrap();
    assert!(!state.for_login("acct-a"));

    let book = sample_book("b1", Some("hash1"));
    let session = sample_session(10, "b1", Some("hash1"), 600, 1_735_580_600);
    assert!(state.session_needs_sync(2026, &session));
    assert!(state.book_needs_sync(&book));

    let planned = build_batches(
        "Kindle Scribe",
        "dev",
        vec![(2026, session.clone())],
        BTreeMap::from([("b1".into(), (book.clone(), "rec1".into()))]),
    );
    assert_eq!(planned.len(), 1);
    state.record_accepted(&planned[0]);
    state.backfilled = true;
    state.save(&path).unwrap();

    let loaded = StatsState::load(&path).unwrap();
    assert_eq!(loaded, state);
    assert!(!loaded.session_needs_sync(2026, &session));
    assert!(!loaded.book_needs_sync(&book));

    // Cumulative checkpoint growth triggers re-sync.
    let grown = sample_session(10, "b1", Some("hash1"), 900, 1_735_580_900);
    assert!(loaded.session_needs_sync(2026, &grown));

    // Newly discovered document hash triggers re-sync for an unlinked session.
    let mut unlinked = state.clone();
    unlinked.sessions.get_mut(&2026).unwrap().get_mut(&10).unwrap().document = None;
    assert!(unlinked.session_needs_sync(2026, &session));

    // Switching accounts clears synced snapshots and flags.
    assert!(unlinked.for_login("acct-b"));
    assert!(unlinked.sessions.is_empty());
    assert!(unlinked.books.is_empty());
    assert!(!unlinked.backfilled);
    assert!(!unlinked.unsupported);
}

#[test]
fn build_batches_chunks_sessions_and_attaches_books() {
    let mut sessions = Vec::new();
    for id in 1..=250u64 {
        let year = if id <= 100 { 2025 } else { 2026 };
        let book_id = if id <= 120 { "b1" } else { "b2" };
        sessions.push((year, sample_session(id, book_id, None, 60, 1_735_580_060)));
    }
    let books = BTreeMap::from([
        ("b1".into(), (sample_book("b1", None), "r1".into())),
        ("b2".into(), (sample_book("b2", None), "r2".into())),
        ("b3".into(), (sample_book("b3", None), "r3".into())),
    ]);
    let batches = build_batches("Kindle Scribe", "dev", sessions, books);
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[0].batch.sessions.len(), 200);
    assert_eq!(batches[0].batch.books.len(), 2);
    assert_eq!(batches[1].batch.sessions.len(), 50);
    // Standalone book b3 is appended into the last batch since it has room.
    assert_eq!(batches[1].batch.books.len(), 1);
    assert_eq!(batches[1].batch.books[0].book_id, "b3");

    // More than MAX_BATCH_BOOKS standalone books spill into book-only batches.
    let mut many_books = BTreeMap::new();
    for i in 0..(MAX_BATCH_BOOKS + 5) {
        let id = format!("book-{i:03}");
        many_books.insert(id.clone(), (sample_book(&id, None), "r".into()));
    }
    let book_batches = build_batches("Kindle Scribe", "dev", Vec::new(), many_books);
    assert_eq!(book_batches.len(), 2);
    assert_eq!(book_batches[0].batch.sessions.len(), 0);
    assert_eq!(book_batches[0].batch.books.len(), MAX_BATCH_BOOKS);
    assert_eq!(book_batches[1].batch.sessions.len(), 0);
    assert_eq!(book_batches[1].batch.books.len(), 5);
}

#[test]
fn batch_accepted_requires_exact_counts() {
    let with_sessions = StatsBatch {
        device: "Verso".into(),
        device_id: "d".into(),
        books: vec![sample_book("b1", None)],
        sessions: vec![sample_session(1, "b1", None, 60, 100), sample_session(2, "b1", None, 60, 200)],
    };
    assert!(batch_accepted(&with_sessions, StatsReply { accepted_sessions: 2, accepted_books: 1 }));
    assert!(batch_accepted(&with_sessions, StatsReply { accepted_sessions: 2, accepted_books: 0 }));
    assert!(!batch_accepted(&with_sessions, StatsReply { accepted_sessions: 1, accepted_books: 1 }));

    let book_only = StatsBatch {
        device: "Verso".into(),
        device_id: "d".into(),
        books: vec![sample_book("b1", None)],
        sessions: vec![],
    };
    assert!(batch_accepted(&book_only, StatsReply { accepted_sessions: 0, accepted_books: 1 }));
    assert!(!batch_accepted(&book_only, StatsReply { accepted_sessions: 0, accepted_books: 0 }));
    assert!(!batch_accepted(&book_only, StatsReply { accepted_sessions: 1, accepted_books: 1 }));
}
