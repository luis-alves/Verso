//! Sending reading stats: the part of `verso-sync` that owns
//! `sync-stats.json` and uploads `stats/YYYY.json` sessions and
//! `stats/books.json` records to `PUT /api/v1/stats/sessions`
//! (`sync::stats` builds the wire payloads, diffs and batches). Upload only.
//!
//! - [`Job::StatsOn`](super::Job::StatsOn) clears `backfilled` and
//!   `unsupported` before the Off and login gates, with no network.
//! - Stats go last in a job, after positions, pulls and highlights. Outside
//!   *Sync now* a job sends at most [`BATCHES_PER_JOB`] batches. On
//!   `Trigger::Sleep`, an initial historical backfill (`!backfilled`) is
//!   skipped so sleep's short deadline isn't spent scanning old years.
//! - *Sync now* has no batch limit, yields when another job waits or a Readest
//!   sign-in poll is due, and leaves remaining batches in `Worker::stats_rest`
//!   while sharing `Worker::sync_now_hold`.
//! - A batch advances `sync-stats.json` only when the server returns HTTP 200
//!   with `accepted_sessions == batch.sessions.len()` (or for book-only
//!   batches, `accepted_sessions == 0 && accepted_books == batch.books.len()`).
//! - HTTP 404/405 marks `unsupported` silently without affecting progress or
//!   highlights sync. Network and 5xx errors leave unsynced items intact and
//!   never change `outcome()`, back-off, `Status::last` or the 401 stop.
use super::{Config, Details, SyncError, Worker, lock, loggable};
use crate::opds::feed::cap_bytes;
use crate::stats::store::{BookRecord, read_books_checked, read_year_checked, years_on_disk};
use crate::sync::stats::{
    PlannedBatch, StatsBook, StatsSession, StatsState, batch_accepted, build_batches, record_digest,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};

/// How many stats batches one automatic job sends outside *Sync now*.
pub(super) const BATCHES_PER_JOB: usize = 10;

/// Metadata from `library.json` for enriching `StatsBook` and resolving
/// `document` hashes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LibraryBook {
    pub path: PathBuf,
    pub available: bool,
    pub title: String,
    pub authors: String,
    pub language: String,
}

/// What sending stats asks of the rest of Verso; tests replace it.
pub(crate) struct Hooks {
    pub data_root: PathBuf,
    /// Library books by id (preferring the first available copy). Unlike
    /// highlights, this includes Storyteller books so reading stats stay whole.
    pub library: Box<dyn Fn() -> HashMap<String, LibraryBook> + Send>,
    pub device_name: String,
}

impl Hooks {
    pub fn new(store: &crate::store::Store, device_name: String) -> Self {
        let library = store.clone();
        Self { data_root: store.root(), library: Box::new(move || library_books(&library)), device_name }
    }
}

fn library_books(store: &crate::store::Store) -> HashMap<String, LibraryBook> {
    let mut books = HashMap::new();
    for book in store.library().books {
        if book.id.is_empty() || books.get(&book.id).is_some_and(|b: &LibraryBook| b.available || !book.available) {
            continue;
        }
        books.insert(
            book.id,
            LibraryBook {
                path: book.path,
                available: book.available,
                title: book.metadata.title,
                authors: book.metadata.authors,
                language: book.metadata.language,
            },
        );
    }
    books
}

/// `sync-stats.json` and transient state kept while Verso runs.
pub(super) struct Stats {
    path: PathBuf,
    state: StatsState,
    loaded: bool,
    dirty: bool,
    switched_on: bool,
    retry_pending: bool,
}

impl Stats {
    /// For the `sync-state.json` at `state`, beside it.
    pub fn new(state: &Path) -> Self {
        let mut this = Self {
            path: StatsState::path(state.parent().unwrap_or(Path::new(""))),
            state: StatsState::default(),
            loaded: false,
            dirty: false,
            switched_on: false,
            retry_pending: false,
        };
        this.load();
        this
    }

    fn load(&mut self) {
        if self.loaded {
            return;
        }
        match StatsState::load(&self.path) {
            Ok(saved) => {
                self.state = saved;
                self.loaded = true;
                if std::mem::take(&mut self.switched_on) {
                    self.switch_on();
                }
            }
            Err(e) => log::warn!("sync: stats: {e:#}; reading it again before the next job"),
        }
    }

    fn save(&mut self) -> bool {
        if !self.loaded {
            return false;
        }
        if self.dirty {
            match self.state.save(&self.path) {
                Ok(()) => self.dirty = false,
                Err(e) => log::warn!("sync: saving {}: {e:#}", crate::sync::stats::FILE),
            }
        }
        !self.dirty
    }

    fn switch_on(&mut self) {
        if !self.loaded {
            self.switched_on = true;
            return;
        }
        let changed = self.state.backfilled || self.state.unsupported;
        self.state.backfilled = false;
        self.state.unsupported = false;
        self.retry_pending = false;
        if changed {
            self.dirty = true;
        }
    }
}

/// Whether to go on with the next stats batch.
enum Next {
    Continue,
    Stop,
    Yield,
}

/// How far a stats upload runs.
enum Limit {
    Job { batches: usize },
    SyncNow { sleeps: u64 },
}

/// What is left of a *Sync now*'s stats upload while other jobs run.
pub(super) struct Rest {
    config: Config,
    /// `None` while waiting for the position round / highlights to finish.
    batches: Option<VecDeque<PlannedBatch>>,
    all_read: bool,
    sleeps: u64,
}

impl Rest {
    pub fn allowed(&self, now: &Config) -> bool {
        still_allowed(&self.config, now)
    }
}

fn still_allowed(config: &Config, now: &Config) -> bool {
    now.on && now.send_stats() && now.login() == config.login()
}

fn cap_field(text: &str) -> String {
    cap_bytes(text.trim(), Details::FIELD_BYTES).to_owned()
}

fn opt_field(text: &str) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| cap_bytes(trimmed, Details::FIELD_BYTES).to_owned())
}

fn filename_of(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_string_lossy();
    (!name.is_empty()).then(|| name.into_owned())
}

impl Worker {
    pub(super) fn load_stats(&mut self) {
        if !self.stats.loaded {
            self.stats.load();
            self.stats.save();
            self.publish_stats();
        }
    }

    pub(super) fn stats_on(&mut self) {
        self.stats.switch_on();
        self.stats.save();
        self.publish_stats();
    }

    pub(super) fn stats_login(&mut self, account: &str) {
        if self.stats.loaded {
            let cleared = self.stats.state.for_login(account);
            if cleared {
                self.stats.retry_pending = false;
                self.stats.dirty = true;
            }
            self.stats.save();
            self.publish_stats();
        }
    }

    pub(super) fn recheck_stats(&mut self) {
        if self.stats.state.unsupported {
            self.stats.state.unsupported = false;
            self.stats.dirty = true;
        }
    }

    pub(super) fn stats_rechecked(&mut self) {
        self.stats.save();
        self.publish_stats();
    }

    /// True when stats sync is enabled and has unsynced sessions, changed book
    /// records, an unfinished backfill, or a retry pending.
    pub(super) fn stats_due(&self, config: &Config) -> bool {
        if !config.send_stats() || !self.stats.loaded || self.stats.state.unsupported {
            return false;
        }
        if !self.stats.state.backfilled || self.stats.retry_pending {
            return true;
        }
        let root = &self.hooks.stats.data_root;
        let years = match years_on_disk(root) {
            Ok(years) => years,
            Err(_) => return true,
        };
        for year in years {
            let file = match read_year_checked(root, year) {
                Ok(Some(file)) => file,
                Ok(None) => continue,
                Err(_) => return true,
            };
            let synced_year = self.stats.state.sessions.get(&year);
            for session in &file.sessions {
                let known_doc = self.state.known_key(&session.book_id, config.matching).map(|k| k.0);
                let up_to_date = synced_year
                    .and_then(|by_id| by_id.get(&session.id))
                    .is_some_and(|synced| synced.matches_local(session, known_doc.as_deref()));
                if !up_to_date {
                    return true;
                }
            }
        }
        match read_books_checked(root) {
            Ok(Some(books)) => {
                for (id, record) in &books.books {
                    let Some(synced) = self.stats.state.books.get(id) else {
                        return true;
                    };
                    if synced.record != record_digest(record) {
                        return true;
                    }
                    let known_doc = self.state.known_key(id, config.matching).map(|k| k.0);
                    if known_doc.is_some() && synced.document != known_doc {
                        return true;
                    }
                }
            }
            Ok(None) => {}
            Err(_) => return true,
        }
        false
    }

    fn resolve_stats_document(
        &mut self,
        config: &Config,
        id: &str,
        library: &HashMap<String, LibraryBook>,
    ) -> (Option<String>, bool) {
        if let Some(key) = self.state.known_key(id, config.matching) {
            return (Some(key.0), false);
        }
        if let Some(book) = library.get(id).filter(|b| b.available)
            && self.in_time().is_ok()
            && crate::library::source::stamp(&book.path).is_ok()
            && let Some((key, changed)) = self.ensure_key(config, id, &book.path)
        {
            return (Some(key.0), changed);
        }
        (self.state.last_key(id, config.matching).map(|k| k.0), false)
    }

    fn plan_stats_batches(&mut self, config: &Config) -> Option<(VecDeque<PlannedBatch>, bool)> {
        let root = self.hooks.stats.data_root.clone();
        let library = (self.hooks.stats.library)();
        let mut all_read = true;
        let books_map: BTreeMap<String, BookRecord> = match read_books_checked(&root) {
            Ok(Some(books)) => books.books,
            Ok(None) => BTreeMap::new(),
            Err(e) => {
                log::warn!("sync: stats: reading books.json: {e:#}");
                all_read = false;
                BTreeMap::new()
            }
        };
        let mut years_data = Vec::new();
        match years_on_disk(&root) {
            Ok(years) => {
                for year in years {
                    match read_year_checked(&root, year) {
                        Ok(Some(file)) => years_data.push((year, file.sessions)),
                        Ok(None) => {}
                        Err(e) => {
                            log::warn!("sync: stats: reading {year}.json: {e:#}");
                            all_read = false;
                        }
                    }
                }
            }
            Err(e) => {
                log::warn!("sync: stats: listing stats dir: {e:#}");
                all_read = false;
            }
        }

        let mut book_ids: BTreeSet<String> = books_map.keys().cloned().collect();
        for (_, sessions) in &years_data {
            for session in sessions {
                book_ids.insert(session.book_id.clone());
            }
        }

        let mut documents: HashMap<String, Option<String>> = HashMap::new();
        let mut state_changed = false;
        for id in &book_ids {
            let (doc, changed) = self.resolve_stats_document(config, id, &library);
            state_changed |= changed;
            documents.insert(id.clone(), doc);
        }
        if state_changed {
            self.save();
        }

        let mut unsynced_books = BTreeMap::new();
        let mut refreshed_records = false;
        for id in &book_ids {
            let record = books_map.get(id);
            let lib = library.get(id);
            let doc = documents.get(id).and_then(Clone::clone);
            let raw_title = record
                .filter(|r| !r.title.trim().is_empty())
                .map(|r| r.title.as_str())
                .or_else(|| lib.map(|l| l.title.as_str()))
                .unwrap_or("");
            let raw_authors = record
                .filter(|r| !r.authors.trim().is_empty())
                .map(|r| r.authors.as_str())
                .or_else(|| lib.map(|l| l.authors.as_str()))
                .unwrap_or("");
            let filename =
                lib.and_then(|l| filename_of(&l.path)).or_else(|| self.state.cached_path(id).and_then(filename_of));
            let language = lib.and_then(|l| opt_field(&l.language));
            let wire_book = StatsBook {
                book_id: id.clone(),
                document: doc.clone(),
                title: cap_field(raw_title),
                authors: cap_field(raw_authors),
                filename,
                language,
                finished: record.is_some_and(|r| r.finished),
                finished_dates: record.map(|r| r.finished_dates.clone()).unwrap_or_default(),
            };
            let rec_digest = record.map(record_digest).unwrap_or_default();
            if self.stats.state.book_needs_sync(&wire_book) {
                unsynced_books.insert(id.clone(), (wire_book, rec_digest));
            } else if let Some(synced) = self.stats.state.books.get_mut(id)
                && (synced.record != rec_digest || (doc.is_some() && synced.document != doc))
            {
                // `books.json` changed without changing the wire payload (e.g.
                // the same title/authors that `library.json` already supplied):
                // refresh the local record digest so `stats_due()` clears.
                synced.record = rec_digest;
                if doc.is_some() {
                    synced.document = doc;
                }
                refreshed_records = true;
            }
        }
        if refreshed_records {
            self.stats.dirty = true;
            self.stats.save();
        }

        let mut unsynced_sessions = Vec::new();
        for (year, sessions) in years_data {
            for session in sessions {
                let doc = documents.get(&session.book_id).and_then(Clone::clone);
                let wire_session = StatsSession::of(&session, doc);
                if self.stats.state.session_needs_sync(year, &wire_session) {
                    unsynced_sessions.push((year, wire_session));
                }
            }
        }

        let batches =
            build_batches(&self.hooks.stats.device_name, &self.state.device_id, unsynced_sessions, unsynced_books);
        Some((batches.into(), all_read))
    }

    pub(super) fn send_stats(&mut self, config: &Config) {
        if !config.send_stats() || !self.stats.loaded || self.stats.state.unsupported {
            return;
        }
        if self.deadline.is_some() && !self.stats.state.backfilled {
            return;
        }
        if self.in_time().is_err() || self.quitting() {
            return;
        }
        let Some((mut batches, all_read)) = self.plan_stats_batches(config) else { return };
        let mut limit = Limit::Job { batches: BATCHES_PER_JOB };
        if self.send_stats_batches(config, &mut batches, &mut limit, all_read) {
            self.stats.save();
        }
        self.stats_rechecked();
    }

    pub(super) fn sync_now_stats(&mut self, config: &Config, sleeps: u64) {
        if !config.send_stats() || !self.stats.loaded {
            return;
        }
        let waiting = self.round.is_some() || self.rest.is_some();
        self.stats_rest = Some(Rest { config: config.clone(), batches: None, all_read: true, sleeps });
        if !waiting {
            self.resume_stats();
        }
    }

    pub(super) fn resume_stats(&mut self) {
        let Some(mut rest) = self.stats_rest.take() else { return };
        let mut limit = Limit::SyncNow { sleeps: rest.sleeps };
        if matches!(self.stats_halted(&rest.config, &limit), Some(Next::Stop)) {
            return;
        }
        if !rest.config.send_stats() || !self.stats.loaded {
            return;
        }
        let (mut batches, all_read) = match rest.batches {
            Some(batches) => (batches, rest.all_read),
            None => {
                self.recheck_stats();
                let Some(planned) = self.plan_stats_batches(&rest.config) else { return };
                planned
            }
        };
        if !self.stats.state.unsupported {
            let next = self.run_stats_batches(&rest.config, &mut batches, &mut limit, all_read);
            if matches!(next, Next::Yield) {
                rest.batches = Some(batches);
                rest.all_read = all_read;
                self.stats_rest = Some(rest);
            }
        }
        self.stats_rechecked();
    }

    fn stats_halted(&mut self, config: &Config, limit: &Limit) -> Option<Next> {
        if self.quitting() {
            return Some(Next::Stop);
        }
        match *limit {
            Limit::Job { batches } => (batches == 0).then_some(Next::Stop),
            Limit::SyncNow { sleeps } => {
                if lock(&self.shared).sleeps != sleeps || !still_allowed(config, &(self.hooks.config)()) {
                    return Some(Next::Stop);
                }
                self.job_waiting().then_some(Next::Yield)
            }
        }
    }

    fn send_stats_batches(
        &mut self,
        config: &Config,
        batches: &mut VecDeque<PlannedBatch>,
        limit: &mut Limit,
        all_read: bool,
    ) -> bool {
        let _ = self.run_stats_batches(config, batches, limit, all_read);
        self.stats.dirty
    }

    fn run_stats_batches(
        &mut self,
        config: &Config,
        batches: &mut VecDeque<PlannedBatch>,
        limit: &mut Limit,
        all_read: bool,
    ) -> Next {
        let mut sent_sessions = 0usize;
        let mut sent_books = 0usize;
        while let Some(planned) = batches.front() {
            if self.in_time().is_err() {
                log::info!("sync: stats: out of time before sleep");
                return Next::Stop;
            }
            if let Some(next) = self.stats_halted(config, limit) {
                return next;
            }
            if let Limit::Job { batches: left } = limit {
                *left -= 1;
            }
            let result = self.in_time().and_then(|()| self.server(config).send_stats(&planned.batch));
            match result {
                Ok(reply) if batch_accepted(&planned.batch, reply.clone()) => {
                    sent_sessions += planned.batch.sessions.len();
                    sent_books += planned.batch.books.len();
                    self.stats.state.record_accepted(planned);
                    self.stats.dirty = true;
                    self.stats.save();
                    batches.pop_front();
                }
                Ok(reply) => {
                    log::warn!(
                        "sync: stats: server accepted {} of {} sessions ({} of {} books); keeping batch",
                        reply.accepted_sessions,
                        planned.batch.sessions.len(),
                        reply.accepted_books,
                        planned.batch.books.len()
                    );
                    self.stats.retry_pending = true;
                    return Next::Stop;
                }
                Err(SyncError::Status(404 | 405)) => {
                    log::info!("sync: stats: the server doesn't take reading stats");
                    self.stats.state.unsupported = true;
                    self.stats.retry_pending = false;
                    self.stats.dirty = true;
                    self.stats.save();
                    self.publish_stats();
                    return Next::Stop;
                }
                Err(e) => {
                    log::info!("sync: stats: {}", loggable(&e));
                    self.stats.retry_pending = true;
                    return Next::Stop;
                }
            }
        }
        if all_read {
            if !self.stats.state.backfilled {
                self.stats.state.backfilled = true;
                self.stats.dirty = true;
            }
            self.stats.retry_pending = false;
            self.stats.save();
        } else {
            self.stats.retry_pending = true;
        }
        if sent_sessions > 0 || sent_books > 0 {
            log::info!("sync: stats: sent {sent_sessions} sessions, {sent_books} books");
        }
        Next::Continue
    }

    pub(super) fn publish_stats(&self) {
        let state = &self.stats.state;
        let unsupported = state.unsupported.then(|| state.login.clone());
        let waker = {
            let mut shared = lock(&self.shared);
            if shared.status.stats_unsupported == unsupported {
                return;
            }
            shared.status.stats_unsupported = unsupported;
            shared.waker.clone()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}
