//! Morning Brief: calm, glanceable daily briefing fetched on demand from a LAN
//! server and cached locally for offline reading.
//!
//! `model` defines the JSON contract and local read-state types, `cache`
//! handles atomic persistence under `<data>/brief/`, `client` speaks plain HTTP
//! over `verso_core::net::Client`, and `worker` runs disk and network work off the
//! UI thread with Wi-Fi holding and generation-based reply dropping.

pub mod cache;
pub mod client;
pub mod model;
#[cfg(test)]
mod tests;
pub mod worker;

use std::path::PathBuf;

use verso_core::library::{Book, Cover, Metadata, Stamp};

/// Example placeholder shown in the Settings URL input field.
pub const PLACEHOLDER_URL: &str = "http://brief.local";

/// Persisted Morning Brief settings (`Settings::brief`).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    /// Base URL of the Morning Brief LAN server (e.g. `http://brief.local`).
    pub url: String,
}

impl Config {
    /// Normalized base URL, or `None` if blank/invalid.
    pub fn normalized_url(&self) -> Option<String> {
        normalize_base_url(&self.url)
    }
}

/// Prefix for Morning Brief article book IDs. Library IDs are hex hashes and
/// the user guide is `"user-guide"`, so this cannot clash.
pub const ARTICLE_ID_PREFIX: &str = "brief:";

/// Whether `id` belongs to a Morning Brief article (kept out of Home, Library,
/// Reading Stats, sleep cover, and `books/<id>.json`).
pub fn is_article_id(id: &str) -> bool {
    id.starts_with(ARTICLE_ID_PREFIX)
}

/// Book ID for a briefing item id.
pub fn article_book_id(item_id: &str) -> String {
    format!("{ARTICLE_ID_PREFIX}{item_id}")
}

/// Normalizes a user-supplied Morning Brief base URL: trims whitespace, strips
/// a trailing `/brief.json` if pasted, and drops trailing slashes. Returns
/// `None` if empty or missing an `http://` / `https://` scheme.
pub fn normalize_base_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return None;
    }
    let without_slash = trimmed.trim_end_matches('/');
    let without_index = without_slash.strip_suffix("/brief.json").unwrap_or(without_slash);
    let normalized = without_index.trim_end_matches('/');
    let scheme_len = if normalized.starts_with("https://") { 8 } else { 7 };
    if normalized.len() <= scheme_len {
        return None;
    }
    Some(normalized.to_owned())
}

/// Constructs an ephemeral `Book` for opening a cached Morning Brief Markdown
/// article in Verso's native Markdown `Reader`.
pub fn book_for_article(item: &model::BriefItem, path: PathBuf) -> Book {
    let id = article_book_id(&item.id);
    Book {
        path,
        id: id.clone(),
        annotation_id: id.clone(),
        legacy_id: id,
        fingerprint: String::new(),
        fingerprint_attempted: false,
        stamp: Stamp::default(),
        metadata: Metadata {
            title: item.title.clone(),
            authors: item.source.clone(),
            language: "en".into(),
            ..Default::default()
        },
        error: None,
        cover: Cover::Pending,
        cover_seed: None,
        available: true,
        metadata_pending: false,
        drm_protected: false,
        audio: None,
        storyteller: None,
    }
}
