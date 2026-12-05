//! Background worker threads for OPDS browsing and book downloads.
//!
//! Feed fetches and searches run on `verso-opds` (dropping obsolete replies by
//! request ID, like `online/worker.rs`). Book downloads stream one at a time
//! on `verso-opds-dl` so browsing stays responsive, updating live progress and
//! triggering a library rescan as soon as each file is atomically renamed.
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::OpdsError;
use super::client::{Timeouts, build_search_url, download_book, fetch_feed, fetch_opensearch_template};
use super::feed::{Feed, SearchLink};
use crate::library::worker::Worker as LibraryWorker;
use crate::platform::Waker;
use crate::platform::wifi::{self, Hold, Keeper, Link};
use crate::store::OpdsCatalog;

/// How often a Wi-Fi wait checks cancellation or newer feed requests.
const WIFI_POLL: Duration = Duration::from_millis(250);

type ReadLink = dyn Fn() -> anyhow::Result<Link> + Send + Sync;

/// Progress of the currently downloading book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadProgress {
    pub entry_id: String,
    pub title: String,
    pub filename: String,
    pub done: u64,
    pub total: Option<u64>,
}

/// A finished book download reported back to the UI for a toast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadNotice {
    pub title: String,
    pub filename: String,
    pub result: Result<PathBuf, OpdsError>,
}

/// Result of a feed or search fetch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedReply {
    pub id: u64,
    pub result: Result<Feed, OpdsError>,
}

/// Snapshot of the worker state read by the UI thread.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub revision: u64,
    pub downloading: Option<DownloadProgress>,
    pub queued: Vec<String>,
    pub downloaded_files: HashSet<String>,
}

enum FeedJob {
    Fetch { id: u64, catalog: OpdsCatalog, url: String },
    Search { id: u64, catalog: OpdsCatalog, search_link: Option<SearchLink>, query: String },
}

struct DownloadJob {
    catalog: OpdsCatalog,
    entry_id: String,
    title: String,
    url: String,
    dest_dir: PathBuf,
    filename: String,
}

struct State {
    revision: u64,
    stop: bool,
    latest_feed_id: u64,
    loading_feed: bool,
    pending_feed: Option<FeedJob>,
    feed_reply: Option<FeedReply>,
    /// Cached OpenSearch URL template per catalog root URL.
    search_templates: HashMap<String, String>,
    downloading: Option<DownloadProgress>,
    download_queue: VecDeque<DownloadJob>,
    downloaded_files: HashSet<String>,
    notices: VecDeque<DownloadNotice>,
}

struct Shared {
    state: Mutex<State>,
    feed_wake: Condvar,
    dl_wake: Condvar,
    waker: Waker,
    wifi: Option<Arc<Keeper>>,
    wifi_wait: Duration,
    link: Box<ReadLink>,
    timeouts: Timeouts,
    library: Option<LibraryWorker>,
    cancel_download: AtomicBool,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wake_ui(&self) {
        self.waker.wake();
    }

    fn auto_wifi(&self) -> Option<&Keeper> {
        self.wifi.as_deref().filter(|k| k.auto())
    }

    /// Acquires network connectivity, holding and waiting for Automatic Wi-Fi
    /// if enabled, or checking link state in manual mode.
    fn reach(&self, reason: &'static str, cancelled: &dyn Fn() -> bool) -> Result<Option<Hold>, OpdsError> {
        let Some(keeper) = self.auto_wifi() else {
            match (self.link)() {
                Ok(Link::Off) => return Err(OpdsError::WifiOff),
                Ok(Link::Connecting) => return Err(OpdsError::Connecting),
                Ok(Link::Connected) => {}
                Err(e) => log::warn!("opds: reading Wi-Fi state: {e:#}"),
            }
            return Ok(None);
        };
        let hold = keeper.hold(reason);
        let deadline = Instant::now() + self.wifi_wait;
        loop {
            if cancelled() {
                return Err(OpdsError::Cancelled);
            }
            let slice = deadline.saturating_duration_since(Instant::now()).min(WIFI_POLL);
            match hold.wait_connected(slice) {
                Ok(()) => return Ok(Some(hold)),
                Err(wifi::Wait::Failed) => return Err(OpdsError::NoConnection),
                Err(wifi::Wait::TimedOut) if Instant::now() >= deadline => return Err(OpdsError::NoConnection),
                Err(wifi::Wait::TimedOut) => {}
            }
        }
    }
}

/// Handle owned by `OpdsScreen` to fetch feeds, run searches, and stream book
/// downloads off the UI thread.
pub struct OpdsWorker {
    shared: Arc<Shared>,
    feed_thread: Option<JoinHandle<()>>,
    dl_thread: Option<JoinHandle<()>>,
}

impl OpdsWorker {
    pub fn new(wifi: Arc<Keeper>, library: LibraryWorker, waker: Waker) -> Self {
        Self::with(Some(wifi), wifi::CONNECT_WAIT, Box::new(wifi::link), Timeouts::default(), Some(library), waker)
    }

    #[cfg(test)]
    pub(crate) fn for_test(
        wifi: Option<Arc<Keeper>>,
        wifi_wait: Duration,
        link: Box<ReadLink>,
        timeouts: Timeouts,
        library: Option<LibraryWorker>,
        waker: Waker,
    ) -> Self {
        Self::with(wifi, wifi_wait, link, timeouts, library, waker)
    }

    fn with(
        wifi: Option<Arc<Keeper>>,
        wifi_wait: Duration,
        link: Box<ReadLink>,
        timeouts: Timeouts,
        library: Option<LibraryWorker>,
        waker: Waker,
    ) -> Self {
        let state = State {
            revision: 0,
            stop: false,
            latest_feed_id: 0,
            loading_feed: false,
            pending_feed: None,
            feed_reply: None,
            search_templates: HashMap::new(),
            downloading: None,
            download_queue: VecDeque::new(),
            downloaded_files: HashSet::new(),
            notices: VecDeque::new(),
        };
        let shared = Arc::new(Shared {
            state: Mutex::new(state),
            feed_wake: Condvar::new(),
            dl_wake: Condvar::new(),
            waker,
            wifi,
            wifi_wait,
            link,
            timeouts,
            library,
            cancel_download: AtomicBool::new(false),
        });
        Self { shared, feed_thread: None, dl_thread: None }
    }

    pub fn revision(&self) -> u64 {
        self.shared.lock().revision
    }

    pub fn snapshot(&self) -> Snapshot {
        let s = self.shared.lock();
        Snapshot {
            revision: s.revision,
            downloading: s.downloading.clone(),
            queued: s.download_queue.iter().map(|j| j.entry_id.clone()).collect(),
            downloaded_files: s.downloaded_files.clone(),
        }
    }

    /// Starts fetching `url`, cancelling any earlier pending feed request.
    pub fn fetch_feed(&mut self, catalog: OpdsCatalog, url: String) -> u64 {
        let id = {
            let mut s = self.shared.lock();
            s.latest_feed_id += 1;
            let id = s.latest_feed_id;
            s.loading_feed = true;
            s.feed_reply = None;
            s.pending_feed = Some(FeedJob::Fetch { id, catalog, url });
            s.revision += 1;
            id
        };
        self.ensure_feed_thread();
        self.shared.feed_wake.notify_one();
        id
    }

    /// Runs a catalog search for `query`, resolving OpenSearch descriptions
    /// once per catalog when needed.
    pub fn search(&mut self, catalog: OpdsCatalog, search_link: Option<SearchLink>, query: String) -> u64 {
        let id = {
            let mut s = self.shared.lock();
            s.latest_feed_id += 1;
            let id = s.latest_feed_id;
            s.loading_feed = true;
            s.feed_reply = None;
            s.pending_feed = Some(FeedJob::Search { id, catalog, search_link, query });
            s.revision += 1;
            id
        };
        self.ensure_feed_thread();
        self.shared.feed_wake.notify_one();
        id
    }

    /// Drops any in-flight feed request so its reply is ignored.
    pub fn cancel_feed(&mut self) {
        let mut s = self.shared.lock();
        s.latest_feed_id += 1;
        s.loading_feed = false;
        s.pending_feed = None;
        s.feed_reply = None;
        s.revision += 1;
    }

    /// Takes the latest completed feed/search reply, if ready.
    pub fn take_feed_reply(&self) -> Option<FeedReply> {
        self.shared.lock().feed_reply.take()
    }

    /// Enqueues a book download unless the same `entry_id` is already active or queued.
    /// Returns `true` when queued.
    pub fn download(
        &mut self,
        catalog: OpdsCatalog,
        entry_id: String,
        title: String,
        url: String,
        dest_dir: PathBuf,
        filename: String,
    ) -> bool {
        let queued = {
            let mut s = self.shared.lock();
            let active = s.downloading.as_ref().is_some_and(|d| d.entry_id == entry_id);
            let pending = s.download_queue.iter().any(|j| j.entry_id == entry_id);
            if active || pending {
                false
            } else {
                s.download_queue.push_back(DownloadJob { catalog, entry_id, title, url, dest_dir, filename });
                s.revision += 1;
                true
            }
        };
        if queued {
            self.ensure_dl_thread();
            self.shared.dl_wake.notify_one();
        }
        queued
    }

    /// Cancels the active book download and clears queued downloads.
    pub fn cancel_downloads(&mut self) {
        self.shared.cancel_download.store(true, Ordering::Relaxed);
        let mut s = self.shared.lock();
        s.download_queue.clear();
        s.revision += 1;
    }

    /// True while a book is downloading or waiting in the download queue.
    pub fn has_active_downloads(&self) -> bool {
        let s = self.shared.lock();
        s.downloading.is_some() || !s.download_queue.is_empty()
    }

    /// Takes finished download notices (for UI toasts).
    pub fn take_notices(&self) -> Vec<DownloadNotice> {
        self.shared.lock().notices.drain(..).collect()
    }

    fn ensure_feed_thread(&mut self) {
        if self.feed_thread.is_some() {
            return;
        }
        let shared = self.shared.clone();
        match std::thread::Builder::new().name("verso-opds".into()).spawn(move || run_feeds(&shared)) {
            Ok(join) => self.feed_thread = Some(join),
            Err(e) => {
                log::error!("starting verso-opds thread: {e}");
                let mut s = self.shared.lock();
                s.loading_feed = false;
                if let Some(job) = s.pending_feed.take() {
                    let id = match job {
                        FeedJob::Fetch { id, .. } | FeedJob::Search { id, .. } => id,
                    };
                    s.feed_reply = Some(FeedReply { id, result: Err(OpdsError::Io(e.to_string())) });
                }
                s.revision += 1;
                self.shared.wake_ui();
            }
        }
    }

    fn ensure_dl_thread(&mut self) {
        if self.dl_thread.is_some() {
            return;
        }
        let shared = self.shared.clone();
        match std::thread::Builder::new().name("verso-opds-dl".into()).spawn(move || run_downloads(&shared)) {
            Ok(join) => self.dl_thread = Some(join),
            Err(e) => {
                log::error!("starting verso-opds-dl thread: {e}");
                let mut s = self.shared.lock();
                while let Some(job) = s.download_queue.pop_front() {
                    s.notices.push_back(DownloadNotice {
                        title: job.title,
                        filename: job.filename,
                        result: Err(OpdsError::Io(e.to_string())),
                    });
                }
                s.revision += 1;
                self.shared.wake_ui();
            }
        }
    }
}

impl Drop for OpdsWorker {
    fn drop(&mut self) {
        self.shared.cancel_download.store(true, Ordering::Relaxed);
        {
            let mut s = self.shared.lock();
            s.stop = true;
            s.latest_feed_id += 1;
            s.pending_feed = None;
            s.download_queue.clear();
        }
        self.shared.feed_wake.notify_all();
        self.shared.dl_wake.notify_all();
        // Detach rather than blocking the UI thread on a slow socket timeout.
        let _ = self.feed_thread.take();
        let _ = self.dl_thread.take();
    }
}

fn run_feeds(shared: &Shared) {
    loop {
        let job = {
            let mut s = shared.lock();
            loop {
                if s.stop {
                    return;
                }
                if let Some(job) = s.pending_feed.take() {
                    break job;
                }
                s = shared.feed_wake.wait(s).unwrap_or_else(|e| e.into_inner());
            }
        };

        let id = match &job {
            FeedJob::Fetch { id, .. } | FeedJob::Search { id, .. } => *id,
        };
        let is_stale = || {
            let s = shared.lock();
            s.stop || s.latest_feed_id != id
        };
        if is_stale() {
            continue;
        }

        let started = Instant::now();
        let result = execute_feed_job(shared, &job, &is_stale);
        match &result {
            Ok(feed) => {
                log::info!("opds: loaded '{}' ({} entries) in {:?}", feed.title, feed.entries.len(), started.elapsed())
            }
            Err(OpdsError::Cancelled) => log::debug!("opds: feed request {id} superseded"),
            Err(e) => log::warn!("opds: feed request failed after {:?}: {e:?}", started.elapsed()),
        }

        {
            let mut s = shared.lock();
            if s.stop || s.latest_feed_id != id {
                continue;
            }
            s.loading_feed = false;
            s.feed_reply = Some(FeedReply { id, result });
            s.revision += 1;
        }
        shared.wake_ui();
    }
}

fn execute_feed_job(shared: &Shared, job: &FeedJob, is_stale: &dyn Fn() -> bool) -> Result<Feed, OpdsError> {
    let _hold = shared.reach("OPDS feed", is_stale)?;
    if is_stale() {
        return Err(OpdsError::Cancelled);
    }
    match job {
        FeedJob::Fetch { catalog, url, .. } => fetch_feed(url, catalog, shared.timeouts),
        FeedJob::Search { catalog, search_link, query, .. } => {
            let cached_template = shared.lock().search_templates.get(&catalog.url).cloned();
            let template = match (cached_template, search_link) {
                (Some(tmpl), _) => Some(tmpl),
                (None, Some(SearchLink::OpenSearchDescription(osd_url))) => {
                    match fetch_opensearch_template(osd_url, catalog, shared.timeouts) {
                        Ok(Some(tmpl)) => {
                            shared.lock().search_templates.insert(catalog.url.clone(), tmpl.clone());
                            Some(tmpl)
                        }
                        Ok(None) => None,
                        Err(e) => {
                            log::warn!("opds: OpenSearch description failed, falling back: {e:?}");
                            None
                        }
                    }
                }
                _ => None,
            };
            if is_stale() {
                return Err(OpdsError::Cancelled);
            }
            let search_url = build_search_url(template.as_deref(), search_link.as_ref(), &catalog.url, query)?;
            fetch_feed(&search_url, catalog, shared.timeouts)
        }
    }
}

fn run_downloads(shared: &Shared) {
    loop {
        let job = {
            let mut s = shared.lock();
            loop {
                if s.stop {
                    return;
                }
                if let Some(job) = s.download_queue.pop_front() {
                    shared.cancel_download.store(false, Ordering::Relaxed);
                    s.downloading = Some(DownloadProgress {
                        entry_id: job.entry_id.clone(),
                        title: job.title.clone(),
                        filename: job.filename.clone(),
                        done: 0,
                        total: None,
                    });
                    s.revision += 1;
                    break job;
                }
                s = shared.dl_wake.wait(s).unwrap_or_else(|e| e.into_inner());
            }
        };
        shared.wake_ui();

        let started = Instant::now();
        let is_cancelled = || shared.cancel_download.load(Ordering::Relaxed) || shared.lock().stop;
        let result = shared.reach("OPDS download", &is_cancelled).and_then(|_hold| {
            let mut last_percent = 0u64;
            let mut last_wake = Instant::now();
            let mut on_progress = |done: u64, total: Option<u64>| {
                let pct = total.map_or(0, |t| done.saturating_mul(100) / t.max(1));
                let should_wake = pct >= last_percent + 5 || last_wake.elapsed() >= Duration::from_millis(500);
                if should_wake {
                    last_percent = pct;
                    last_wake = Instant::now();
                    let mut s = shared.lock();
                    if let Some(active) = &mut s.downloading {
                        active.done = done;
                        active.total = total;
                    }
                    s.revision += 1;
                    drop(s);
                    shared.wake_ui();
                }
            };
            download_book(
                &job.url,
                &job.catalog,
                &job.dest_dir,
                &job.filename,
                shared.timeouts,
                &shared.cancel_download,
                &mut on_progress,
            )
        });

        match &result {
            Ok(path) => {
                log::info!("opds: downloaded '{}' to {} in {:?}", job.title, path.display(), started.elapsed());
                if let Some(library) = &shared.library {
                    library.rescan();
                }
            }
            Err(OpdsError::Cancelled) => log::info!("opds: download of '{}' cancelled", job.title),
            Err(e) => log::warn!("opds: download of '{}' failed after {:?}: {e:?}", job.title, started.elapsed()),
        }

        {
            let mut s = shared.lock();
            s.downloading = None;
            if result.is_ok() {
                s.downloaded_files.insert(job.filename.clone());
            }
            if !s.stop {
                s.notices.push_back(DownloadNotice { title: job.title, filename: job.filename, result });
                s.revision += 1;
            }
        }
        shared.wake_ui();
    }
}
