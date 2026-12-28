//! Background worker for Morning Brief: loads cached index/articles, refreshes
//! from the LAN server (prefetching articles for offline reading), fetches
//! single articles on tap, and saves read state off the UI thread.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::cache;
use super::client::{self, BriefError};
use super::model::{BriefItem, CachedBrief, ReadState, validate_item_id};
use crate::platform::wifi::{Hold, Keeper};
use verso_core::device::Waker;
use verso_core::lock::MutexExt;
use verso_core::network::{CONNECT_WAIT, Link, Wait};

const WIFI_WAIT: Duration = CONNECT_WAIT;

/// Snapshot of local Morning Brief state returned to the UI.
#[derive(Clone, Debug)]
pub struct BriefSnapshot {
    pub cached: Option<CachedBrief>,
    pub read_state: ReadState,
    pub cached_articles: HashSet<String>,
}

/// Result delivered back to `BriefScreen`.
#[derive(Clone, Debug)]
pub enum BriefReply {
    Loaded(BriefSnapshot),
    Refreshed { snapshot: BriefSnapshot, prefetch_failed: usize },
    RefreshFailed(BriefError),
    ArticleReady { item: BriefItem, path: PathBuf },
    ArticleFailed(BriefError),
}

struct Mailbox {
    generation: u64,
    replies: Vec<(u64, BriefReply)>,
}

/// Thread-safe handle owned by `BriefScreen`.
pub struct BriefWorker {
    store_root: PathBuf,
    wifi: Arc<Keeper>,
    waker: Waker,
    mailbox: Arc<Mutex<Mailbox>>,
}

impl BriefWorker {
    pub fn new(store_root: PathBuf, wifi: Arc<Keeper>, waker: Waker) -> Self {
        Self { store_root, wifi, waker, mailbox: Arc::new(Mutex::new(Mailbox { generation: 0, replies: Vec::new() })) }
    }

    fn next_gen(&self) -> u64 {
        let mut m = self.mailbox.lock_unpoisoned();
        m.generation = m.generation.wrapping_add(1);
        m.generation
    }

    fn deliver(mailbox: &Arc<Mutex<Mailbox>>, waker: &Waker, generation: u64, reply: BriefReply) {
        {
            let mut m = mailbox.lock_unpoisoned();
            m.replies.push((generation, reply));
        }
        waker.wake();
    }

    /// Drains pending replies.
    pub fn take_replies(&self) -> Vec<BriefReply> {
        let mut m = self.mailbox.lock_unpoisoned();
        m.replies.drain(..).map(|(_, r)| r).collect()
    }

    /// Loads cached index, read state, and cached article IDs from disk (no network).
    pub fn load_cached(&self) {
        let generation = self.next_gen();
        let root = self.store_root.clone();
        let mailbox = self.mailbox.clone();
        let waker = self.waker.clone();
        let _ = std::thread::Builder::new().name("verso-brief".into()).spawn(move || {
            let snapshot = BriefSnapshot {
                cached: cache::load_index(&root),
                read_state: cache::load_read_state(&root),
                cached_articles: cache::cached_article_ids(&root),
            };
            Self::deliver(&mailbox, &waker, generation, BriefReply::Loaded(snapshot));
        });
    }

    /// Fetches `/brief.json`, saves it, prunes old articles, and prefetches any
    /// uncached articles so the entire briefing is ready offline.
    pub fn refresh(&self, base_url: String, wifi_auto: bool) {
        let generation = self.next_gen();
        let root = self.store_root.clone();
        let wifi = self.wifi.clone();
        let mailbox = self.mailbox.clone();
        let waker = self.waker.clone();
        let _ = std::thread::Builder::new().name("verso-brief".into()).spawn(move || {
            let _hold = match ensure_wifi(&wifi, wifi_auto) {
                Ok(hold) => hold,
                Err(e) => {
                    Self::deliver(&mailbox, &waker, generation, BriefReply::RefreshFailed(e));
                    return;
                }
            };
            let index = match client::fetch_index(&base_url) {
                Ok(idx) => idx,
                Err(e) => {
                    log::warn!("brief: index fetch failed ({})", e.kind());
                    Self::deliver(&mailbox, &waker, generation, BriefReply::RefreshFailed(e));
                    return;
                }
            };
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let cached = CachedBrief { fetched_at: now, base_url: base_url.clone(), index };
            if let Err(e) = cache::save_index(&root, &cached) {
                log::warn!("brief: failed saving index cache: {e:#}");
            }
            let keep = cached.index.item_ids();
            cache::prune_articles(&root, &keep);

            let mut cached_articles = cache::cached_article_ids(&root);
            let mut prefetch_failed = 0usize;
            for section in &cached.index.sections {
                for item in &section.items {
                    if !validate_item_id(&item.id) || cached_articles.contains(&item.id) {
                        continue;
                    }
                    match client::fetch_article(&base_url, &item.article_path) {
                        Ok(bytes) => {
                            if cache::save_article(&root, &item.id, &bytes).is_ok() {
                                cached_articles.insert(item.id.clone());
                            } else {
                                prefetch_failed += 1;
                            }
                        }
                        Err(e) => {
                            log::debug!("brief: prefetch failed for {}: {}", item.id, e.kind());
                            prefetch_failed += 1;
                        }
                    }
                }
            }
            let read_state = cache::load_read_state(&root);
            let snapshot = BriefSnapshot { cached: Some(cached), read_state, cached_articles };
            Self::deliver(&mailbox, &waker, generation, BriefReply::Refreshed { snapshot, prefetch_failed });
        });
    }

    /// Fetches a single uncached article on tap and saves it to the local cache.
    pub fn fetch_article(&self, base_url: String, item: BriefItem, wifi_auto: bool) {
        let generation = self.next_gen();
        let root = self.store_root.clone();
        let wifi = self.wifi.clone();
        let mailbox = self.mailbox.clone();
        let waker = self.waker.clone();
        let _ = std::thread::Builder::new().name("verso-brief".into()).spawn(move || {
            if let Some(path) = cache::article_path(&root, &item.id)
                && path.is_file()
            {
                Self::deliver(&mailbox, &waker, generation, BriefReply::ArticleReady { item, path });
                return;
            }
            let _hold = match ensure_wifi(&wifi, wifi_auto) {
                Ok(hold) => hold,
                Err(e) => {
                    Self::deliver(&mailbox, &waker, generation, BriefReply::ArticleFailed(e));
                    return;
                }
            };
            match client::fetch_article(&base_url, &item.article_path) {
                Ok(bytes) => match cache::save_article(&root, &item.id, &bytes) {
                    Ok(path) => Self::deliver(&mailbox, &waker, generation, BriefReply::ArticleReady { item, path }),
                    Err(e) => {
                        log::warn!("brief: save article failed: {e:#}");
                        Self::deliver(
                            &mailbox,
                            &waker,
                            generation,
                            BriefReply::ArticleFailed(BriefError::InvalidData(e.to_string())),
                        );
                    }
                },
                Err(e) => {
                    Self::deliver(&mailbox, &waker, generation, BriefReply::ArticleFailed(e));
                }
            }
        });
    }

    /// Saves updated read state off the UI thread.
    pub fn save_read_state(&self, state: ReadState) {
        let root = self.store_root.clone();
        let _ = std::thread::Builder::new().name("verso-brief-save".into()).spawn(move || {
            if let Err(e) = cache::save_read_state(&root, &state) {
                log::warn!("brief: failed saving read state: {e:#}");
            }
        });
    }
}

/// Ensures Wi-Fi is usable before a network request, holding it in Automatic
/// mode and waiting up to `WIFI_WAIT`.
pub(crate) fn ensure_wifi(wifi: &Arc<Keeper>, wifi_auto: bool) -> Result<Option<Hold>, BriefError> {
    if !wifi_auto || !wifi.auto() {
        return match crate::platform::wifi::link() {
            Ok(Link::Off) => Err(BriefError::WifiOff),
            Ok(Link::Connecting) => Err(BriefError::Connecting),
            Ok(Link::Connected) | Err(_) => Ok(None),
        };
    }
    let hold = wifi.hold("morning-brief");
    match hold.wait_connected(WIFI_WAIT) {
        Ok(()) => Ok(Some(hold)),
        Err(Wait::Failed | Wait::TimedOut) => Err(BriefError::NoConnection),
    }
}
