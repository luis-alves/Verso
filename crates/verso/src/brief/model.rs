//! Data model for the Morning Brief LAN API and local read state.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Deserializer, Serialize};

/// Maximum item ID length accepted for cache filenames and read-state keys.
const MAX_ID_LEN: usize = 128;

/// Maximum read item IDs retained locally.
const MAX_READ_IDS: usize = 500;

/// Highlight level for a briefing item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    High,
    Info,
}

impl Severity {
    pub fn is_alert(self) -> bool {
        matches!(self, Self::Critical | Self::High)
    }
}

/// Deserializes an optional severity string, treating unknown values as `None`
/// so future server additions never break older clients.
fn deserialize_severity<'de, D>(deserializer: D) -> Result<Option<Severity>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    Ok(raw.as_deref().and_then(|s| match s.trim().to_ascii_lowercase().as_str() {
        "critical" => Some(Severity::Critical),
        "high" => Some(Severity::High),
        "info" => Some(Severity::Info),
        _ => None,
    }))
}

/// Top-level `GET /brief.json` payload.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BriefIndex {
    #[serde(default)]
    pub generated_at: String,
    #[serde(default)]
    pub sections: Vec<BriefSection>,
}

impl BriefIndex {
    pub fn total_items(&self) -> usize {
        self.sections.iter().map(|s| s.items.len()).sum()
    }

    pub fn item_ids(&self) -> HashSet<&str> {
        self.sections.iter().flat_map(|s| s.items.iter().map(|i| i.id.as_str())).collect()
    }
}

/// One grouped section in `brief.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BriefSection {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub items: Vec<BriefItem>,
}

/// One article entry in a briefing section.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BriefItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default, deserialize_with = "deserialize_severity")]
    pub severity: Option<Severity>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub article_path: String,
}

/// Cached copy of `brief.json` with local fetch metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedBrief {
    pub fetched_at: u64,
    #[serde(default)]
    pub base_url: String,
    pub index: BriefIndex,
}

/// Locally tracked read item IDs, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadState {
    #[serde(default)]
    pub read_ids: Vec<String>,
}

impl ReadState {
    pub fn is_read(&self, id: &str) -> bool {
        self.read_ids.iter().any(|x| x == id)
    }

    /// Marks `id` as read. Returns `true` if the state changed.
    pub fn mark_read(&mut self, id: &str) -> bool {
        if self.is_read(id) {
            return false;
        }
        self.read_ids.push(id.to_owned());
        if self.read_ids.len() > MAX_READ_IDS {
            let drop_count = self.read_ids.len() - MAX_READ_IDS;
            self.read_ids.drain(..drop_count);
        }
        true
    }
}

/// `GET /status` response from the Morning Brief server.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct BriefStatus {
    #[serde(default)]
    pub generated_at: Option<String>,
    #[serde(default)]
    pub age_hours: Option<f64>,
    #[serde(default)]
    pub is_building: bool,
    #[serde(default)]
    pub section_counts: HashMap<String, usize>,
    #[serde(default)]
    pub feed_errors: Option<serde_json::Value>,
    #[serde(default)]
    pub last_error: Option<String>,
}

impl BriefStatus {
    pub fn total_items(&self) -> usize {
        self.section_counts.values().sum()
    }

    pub fn feed_error_count(&self) -> usize {
        match &self.feed_errors {
            Some(serde_json::Value::Array(arr)) => arr.len(),
            Some(serde_json::Value::Object(map)) => map.len(),
            Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0) as usize,
            _ => 0,
        }
    }
}

/// `POST /refresh` response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshReply {
    Started,
    AlreadyRunning,
}

/// Validates that an item ID is safe to use as a filename and read-state key:
/// `^[a-zA-Z0-9._-]+$`, non-empty, not `.` or `..`, and bounded in length.
pub fn validate_item_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_LEN
        && id != "."
        && id != ".."
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Resolves a relative `article_path` (e.g. `"/articles/secu-123.md"`) against
/// a normalized `base_url` (e.g. `"http://brief.local"`). Rejects absolute
/// URLs, parent traversal (`..`), backslashes, and control characters.
pub fn resolve_article_url(base_url: &str, article_path: &str) -> Option<String> {
    let base = super::normalize_base_url(base_url)?;
    let path = article_path.trim();
    if !path.starts_with('/') || path.starts_with("//") {
        return None;
    }
    if path.bytes().any(|b| b < 0x20 || b == 0x7f || b == b'\\') {
        return None;
    }
    if path.split('/').any(|seg| seg == "..") {
        return None;
    }
    Some(format!("{base}{path}"))
}

/// Formats an ISO-8601 UTC timestamp like `"2026-12-24T06:00:04Z"` into a
/// compact display string (`"24 Dec · 06:00"` or `"06:00"` if matching `today`).
pub fn format_iso_short(iso: &str) -> String {
    // Expected: YYYY-MM-DDTHH:MM...
    let bytes = iso.as_bytes();
    if bytes.len() < 16 || bytes[4] != b'-' || bytes[7] != b'-' || (bytes[10] != b'T' && bytes[10] != b' ') {
        return iso.trim().to_owned();
    }
    let month = match &iso[5..7] {
        "01" => "Jan",
        "02" => "Feb",
        "03" => "Mar",
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        "07" => "Jul",
        "08" => "Aug",
        "09" => "Sep",
        "10" => "Oct",
        "11" => "Nov",
        "12" => "Dec",
        _ => return iso.trim().to_owned(),
    };
    let day = iso[8..10].trim_start_matches('0');
    let day = if day.is_empty() { "0" } else { day };
    let hhmm = &iso[11..16];
    format!("{day} {month} · {hhmm}")
}
