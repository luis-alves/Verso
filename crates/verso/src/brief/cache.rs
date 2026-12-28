//! Local offline cache for Morning Brief under `<data>/brief/`.
//!
//! Layout:
//! - `index.json`: last fetched `CachedBrief`
//! - `read-state.json`: locally read item IDs
//! - `articles/<id>.md`: cached Markdown articles
//!
//! Every durable write uses `verso_core::store::atomic_bytes`.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use super::model::{CachedBrief, ReadState, validate_item_id};
use verso_core::markdown;
use verso_core::store::atomic_bytes;

const BRIEF_DIR: &str = "brief";
const INDEX_FILE: &str = "index.json";
const READ_STATE_FILE: &str = "read-state.json";
const ARTICLES_DIR: &str = "articles";

pub fn dir(store_root: &Path) -> PathBuf {
    store_root.join(BRIEF_DIR)
}

pub fn articles_dir(store_root: &Path) -> PathBuf {
    dir(store_root).join(ARTICLES_DIR)
}

/// Returns the local cache path for an item's Markdown file, or `None` if `id`
/// is not a valid safe identifier.
pub fn article_path(store_root: &Path, id: &str) -> Option<PathBuf> {
    if !validate_item_id(id) {
        return None;
    }
    Some(articles_dir(store_root).join(format!("{id}.md")))
}

/// Whether a cached Markdown file exists on disk for `id`.
#[cfg(test)]
pub fn has_article(store_root: &Path, id: &str) -> bool {
    article_path(store_root, id).is_some_and(|p| p.is_file())
}

/// Returns the set of item IDs currently cached on disk in `articles/`.
pub fn cached_article_ids(store_root: &Path) -> HashSet<String> {
    let mut ids = HashSet::new();
    let Ok(entries) = fs::read_dir(articles_dir(store_root)) else {
        return ids;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("md")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && validate_item_id(stem)
        {
            ids.insert(stem.to_owned());
        }
    }
    ids
}

/// Loads the cached briefing index, if present and readable.
pub fn load_index(store_root: &Path) -> Option<CachedBrief> {
    let path = dir(store_root).join(INDEX_FILE);
    let bytes = fs::read(&path).ok()?;
    match serde_json::from_slice::<CachedBrief>(&bytes) {
        Ok(brief) => Some(brief),
        Err(e) => {
            log::warn!("brief: ignoring unreadable index cache: {e}");
            None
        }
    }
}

/// Atomically persists the cached briefing index.
pub fn save_index(store_root: &Path, brief: &CachedBrief) -> Result<()> {
    let path = dir(store_root).join(INDEX_FILE);
    let bytes = serde_json::to_vec_pretty(brief).context("serializing brief index")?;
    atomic_bytes(&path, &bytes).context("saving brief index")
}

/// Loads local read state, defaulting to empty if missing or corrupt.
pub fn load_read_state(store_root: &Path) -> ReadState {
    let path = dir(store_root).join(READ_STATE_FILE);
    let Ok(bytes) = fs::read(&path) else {
        return ReadState::default();
    };
    match serde_json::from_slice::<ReadState>(&bytes) {
        Ok(state) => state,
        Err(e) => {
            log::warn!("brief: ignoring unreadable read-state cache: {e}");
            ReadState::default()
        }
    }
}

/// Atomically persists local read state.
pub fn save_read_state(store_root: &Path, state: &ReadState) -> Result<()> {
    let path = dir(store_root).join(READ_STATE_FILE);
    let bytes = serde_json::to_vec(state).context("serializing brief read state")?;
    atomic_bytes(&path, &bytes).context("saving brief read state")
}

/// Demotes any `# ` ATX heading after the first one (outside fenced code
/// blocks) to `## ` so crengine's chapter page-break rule on `<h1>` doesn't
/// split a short article right after its header.
pub(crate) fn demote_body_h1(md: &str) -> String {
    let mut out = String::with_capacity(md.len() + 16);
    let mut seen_h1 = false;
    let mut fence: Option<char> = None;
    for chunk in md.split_inclusive('\n') {
        let trimmed = chunk.trim_start();
        if let Some(f) = fence {
            if trimmed.starts_with(f) && trimmed.chars().take_while(|&c| c == f).count() >= 3 {
                fence = None;
            }
            out.push_str(chunk);
            continue;
        }
        if trimmed.starts_with("```") {
            fence = Some('`');
            out.push_str(chunk);
            continue;
        }
        if trimmed.starts_with("~~~") {
            fence = Some('~');
            out.push_str(chunk);
            continue;
        }
        if let Some(rest) = chunk.strip_prefix("# ") {
            if seen_h1 {
                out.push_str("## ");
                out.push_str(rest);
                continue;
            }
            seen_h1 = true;
        }
        out.push_str(chunk);
    }
    out
}

/// Validates UTF-8 Markdown bytes and atomically saves them to
/// `<data>/brief/articles/<id>.md`.
pub fn save_article(store_root: &Path, id: &str, bytes: &[u8]) -> Result<PathBuf> {
    let path = article_path(store_root, id).context("invalid briefing item id")?;
    let normalized = markdown::normalize_bytes(bytes).context("validating briefing Markdown")?;
    ensure!(!normalized.trim().is_empty(), "empty briefing article");
    let cleaned = demote_body_h1(normalized);
    atomic_bytes(&path, cleaned.as_bytes()).context("saving briefing article")?;
    Ok(path)
}

/// Removes cached `.md` files in `articles/` whose IDs are not in `keep_ids`.
pub fn prune_articles(store_root: &Path, keep_ids: &HashSet<&str>) {
    let Ok(entries) = fs::read_dir(articles_dir(store_root)) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let keep = path.file_stem().and_then(|s| s.to_str()).is_some_and(|stem| keep_ids.contains(stem));
        if !keep {
            let _ = fs::remove_file(&path);
        }
    }
}

/// Clears all cached briefing data (index, read state, and cached articles).
pub fn clear_cache(store_root: &Path) -> Result<()> {
    let root = dir(store_root);
    if root.exists() {
        fs::remove_dir_all(&root).context("clearing brief cache")?;
    }
    Ok(())
}
