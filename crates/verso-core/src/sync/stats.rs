//! Reading stats sync: wire records for `PUT /api/v1/stats/sessions`,
//! chunking into batches, and `sync-stats.json` ([`StatsState`]), the
//! watermark file beside `sync-state.json` that `verso-sync` alone owns.
//!
//! Sessions are deduplicated on the server by
//! `(user_id, device_id, year, session_id)`, and cumulative checkpoints grow
//! in place (`secs`, `pages`, `chars`, `timed_secs`, `listening_secs`, `end`),
//! so re-sending an updated session or book record is safe and idempotent.
//! A batch advances the local watermark only when the server returns HTTP 200
//! with `accepted_sessions == batch.sessions.len()` (or, for a book-only batch,
//! `accepted_sessions == 0 && accepted_books == batch.books.len()`).
use crate::annotations::digest as sha256_hex;
use crate::stats::store::{BookRecord, ReadingSession};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// `sync-stats.json`.
pub const FILE: &str = "sync-stats.json";
/// Maximum sessions sent in a single `PUT /api/v1/stats/sessions` batch.
pub const MAX_BATCH_SESSIONS: usize = 200;
/// Maximum books sent in a single `PUT /api/v1/stats/sessions` batch.
pub const MAX_BATCH_BOOKS: usize = 200;

/// One book entry on the wire for `PUT /api/v1/stats/sessions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsBook {
    pub book_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    pub title: String,
    pub authors: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    pub finished: bool,
    pub finished_dates: Vec<String>,
}

/// One reading or listening session on the wire for `PUT /api/v1/stats/sessions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsSession {
    pub id: u64,
    pub book_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    pub date: String,
    pub start: u64,
    pub end: u64,
    pub tz_offset_mins: i16,
    pub secs: u64,
    pub pages: u64,
    pub chars: u64,
    pub timed_secs: u64,
    pub listening_secs: u64,
}

impl StatsSession {
    /// Builds a wire session from a local `stats/YYYY.json` record and its
    /// resolved KOReader `partial_md5` (or filename MD5), if known.
    pub fn of(session: &ReadingSession, document: Option<String>) -> Self {
        Self {
            id: session.id,
            book_id: session.book_id.clone(),
            document,
            date: session.date.clone(),
            start: session.start,
            end: session.end,
            tz_offset_mins: session.tz_offset_mins,
            secs: session.secs,
            pages: session.pages,
            chars: session.chars,
            timed_secs: session.timed_secs,
            listening_secs: session.listening_secs,
        }
    }
}

/// Request body for `PUT /api/v1/stats/sessions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsBatch {
    pub device: String,
    pub device_id: String,
    pub books: Vec<StatsBook>,
    pub sessions: Vec<StatsSession>,
}

/// Response body (`200 OK`) for `PUT /api/v1/stats/sessions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsReply {
    pub accepted_sessions: usize,
    pub accepted_books: usize,
}

/// Whether `reply` confirms every item in `batch` was accepted.
pub fn batch_accepted(batch: &StatsBatch, reply: StatsReply) -> bool {
    if !batch.sessions.is_empty() {
        reply.accepted_sessions == batch.sessions.len()
    } else {
        reply.accepted_sessions == 0 && reply.accepted_books == batch.books.len()
    }
}

/// A batch paired with the local metadata needed to advance `StatsState` once
/// the server confirms acceptance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedBatch {
    pub batch: StatsBatch,
    /// Parallel to `batch.sessions`: the calendar year (`stats/YYYY.json`).
    pub session_years: Vec<i32>,
    /// Parallel to `batch.books`: digest of the corresponding `stats/books.json` record.
    pub book_record_digests: Vec<String>,
}

/// Splits unsynced sessions and books into bounded `PUT /api/v1/stats/sessions`
/// batches of at most [`MAX_BATCH_SESSIONS`] sessions and [`MAX_BATCH_BOOKS`]
/// books each. Referenced unsynced books travel with their sessions; any
/// remaining standalone books (e.g. finished books with no unsynced sessions)
/// are appended to the last batch if room remains, else emitted in book-only
/// batches.
pub fn build_batches(
    device: &str,
    device_id: &str,
    mut unsynced_sessions: Vec<(i32, StatsSession)>,
    mut unsynced_books: BTreeMap<String, (StatsBook, String)>,
) -> Vec<PlannedBatch> {
    unsynced_sessions.sort_by_key(|(year, s)| (*year, s.id));
    let mut planned = Vec::new();
    let mut remaining = unsynced_sessions.into_iter().peekable();
    while remaining.peek().is_some() {
        let mut sessions = Vec::with_capacity(MAX_BATCH_SESSIONS);
        let mut session_years = Vec::with_capacity(MAX_BATCH_SESSIONS);
        let mut referenced = BTreeSet::new();
        while sessions.len() < MAX_BATCH_SESSIONS
            && let Some((year, session)) = remaining.next()
        {
            referenced.insert(session.book_id.clone());
            session_years.push(year);
            sessions.push(session);
        }
        let mut books = Vec::new();
        let mut book_record_digests = Vec::new();
        for id in referenced {
            if books.len() >= MAX_BATCH_BOOKS {
                break;
            }
            if let Some((book, record_digest)) = unsynced_books.remove(&id) {
                books.push(book);
                book_record_digests.push(record_digest);
            }
        }
        planned.push(PlannedBatch {
            batch: StatsBatch { device: device.to_owned(), device_id: device_id.to_owned(), books, sessions },
            session_years,
            book_record_digests,
        });
    }

    let mut standalone: Vec<(StatsBook, String)> = unsynced_books.into_values().collect();
    if let Some(last) = planned.last_mut() {
        let room = MAX_BATCH_BOOKS.saturating_sub(last.batch.books.len());
        let take = room.min(standalone.len());
        for (book, record_digest) in standalone.drain(..take) {
            last.batch.books.push(book);
            last.book_record_digests.push(record_digest);
        }
    }
    let mut iter = standalone.into_iter().peekable();
    while iter.peek().is_some() {
        let mut books = Vec::with_capacity(MAX_BATCH_BOOKS);
        let mut book_record_digests = Vec::with_capacity(MAX_BATCH_BOOKS);
        while books.len() < MAX_BATCH_BOOKS
            && let Some((book, record_digest)) = iter.next()
        {
            books.push(book);
            book_record_digests.push(record_digest);
        }
        planned.push(PlannedBatch {
            batch: StatsBatch {
                device: device.to_owned(),
                device_id: device_id.to_owned(),
                books,
                sessions: Vec::new(),
            },
            session_years: Vec::new(),
            book_record_digests,
        });
    }

    planned
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn short_hash(bytes: &[u8]) -> String {
    sha256_hex(bytes).chars().take(16).collect()
}

/// Digest of a book's wire JSON payload.
pub fn wire_digest(book: &StatsBook) -> String {
    short_hash(&serde_json::to_vec(book).unwrap_or_default())
}

/// Digest of a book's local `stats/books.json` record.
pub fn record_digest(record: &BookRecord) -> String {
    short_hash(&serde_json::to_vec(record).unwrap_or_default())
}

/// Local watermark snapshot for one synced session.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncedSession {
    pub start: u64,
    pub end: u64,
    pub secs: u64,
    pub pages: u64,
    pub chars: u64,
    pub timed_secs: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub listening_secs: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
}

impl SyncedSession {
    pub fn of(session: &StatsSession) -> Self {
        Self {
            start: session.start,
            end: session.end,
            secs: session.secs,
            pages: session.pages,
            chars: session.chars,
            timed_secs: session.timed_secs,
            listening_secs: session.listening_secs,
            document: session.document.clone(),
        }
    }

    /// True when the local session matches what was last accepted by the server.
    /// If `known_doc` is `Some`, a newly discovered document hash triggers a
    /// re-sync so the server can link the session.
    pub fn matches_local(&self, local: &ReadingSession, known_doc: Option<&str>) -> bool {
        self.start == local.start
            && self.end == local.end
            && self.secs == local.secs
            && self.pages == local.pages
            && self.chars == local.chars
            && self.timed_secs == local.timed_secs
            && self.listening_secs == local.listening_secs
            && (known_doc.is_none() || self.document.as_deref() == known_doc)
    }

    fn matches_wire(&self, session: &StatsSession) -> bool {
        self.start == session.start
            && self.end == session.end
            && self.secs == session.secs
            && self.pages == session.pages
            && self.chars == session.chars
            && self.timed_secs == session.timed_secs
            && self.listening_secs == session.listening_secs
            && (session.document.is_none() || self.document == session.document)
    }
}

/// Local watermark snapshot for one synced book record.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncedBook {
    pub wire: String,
    pub record: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
}

/// `<data>/sync-stats.json`, owned by `verso-sync` alone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatsState {
    /// `Login::account()` that this state belongs to.
    pub login: String,
    /// Accepted sessions by local calendar year and session id.
    pub sessions: BTreeMap<i32, BTreeMap<u64, SyncedSession>>,
    /// Accepted book records by Verso book id.
    pub books: BTreeMap<String, SyncedBook>,
    /// The server returned 404/405 for `/api/v1/stats/sessions`.
    pub unsupported: bool,
    /// The one-time historical backfill over `stats/YYYY.json` and
    /// `stats/books.json` completed for this login.
    pub backfilled: bool,
}

impl StatsState {
    pub fn path(data: &Path) -> PathBuf {
        data.join(FILE)
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        Ok(crate::store::read_to_edit(path)?.unwrap_or_default())
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        crate::store::atomic(path, self)
    }

    /// Scopes the watermark state to `account` (`Login::account()`), clearing
    /// synced snapshots and flags when switching accounts. Returns `true` when
    /// any scoped data was cleared.
    pub fn for_login(&mut self, account: &str) -> bool {
        if self.login == account {
            return false;
        }
        self.login = account.to_owned();
        let cleared = !self.sessions.is_empty() || !self.books.is_empty() || self.unsupported || self.backfilled;
        self.sessions.clear();
        self.books.clear();
        self.unsupported = false;
        self.backfilled = false;
        cleared
    }

    pub fn session_needs_sync(&self, year: i32, session: &StatsSession) -> bool {
        self.sessions
            .get(&year)
            .and_then(|by_id| by_id.get(&session.id))
            .is_none_or(|synced| !synced.matches_wire(session))
    }

    pub fn book_needs_sync(&self, book: &StatsBook) -> bool {
        let digest = wire_digest(book);
        self.books.get(&book.book_id).is_none_or(|synced| synced.wire != digest)
    }

    /// Advances the local watermark for every session and book in an accepted
    /// batch.
    pub fn record_accepted(&mut self, planned: &PlannedBatch) {
        for (year, session) in planned.session_years.iter().zip(&planned.batch.sessions) {
            self.sessions.entry(*year).or_default().insert(session.id, SyncedSession::of(session));
        }
        for (record_digest, book) in planned.book_record_digests.iter().zip(&planned.batch.books) {
            self.books.insert(
                book.book_id.clone(),
                SyncedBook { wire: wire_digest(book), record: record_digest.clone(), document: book.document.clone() },
            );
        }
    }
}

#[cfg(test)]
mod tests;
