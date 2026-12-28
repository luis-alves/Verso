//! Plain-HTTP LAN client for the Morning Brief backend.

use std::time::Duration;

use super::model::{BriefIndex, BriefStatus, RefreshReply, resolve_article_url};
use super::normalize_base_url;
use crate::i18n::L10n;
use verso_core::markdown;
use verso_core::net::{Client, FetchError};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const INDEX_LIMIT: u64 = 2 * 1024 * 1024;
const ARTICLE_LIMIT: u64 = 2 * 1024 * 1024;
const STATUS_LIMIT: u64 = 256 * 1024;

/// Why a Morning Brief request failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BriefError {
    WifiOff,
    Connecting,
    NoConnection,
    InvalidUrl,
    /// HTTP 503: server has not finished its initial build yet.
    Building,
    /// HTTP 404 on an article (expired past retention).
    Expired,
    Timeout,
    Unreachable,
    TooLarge,
    Status(u16),
    InvalidData(String),
}

impl BriefError {
    pub fn message(&self, l10n: L10n) -> String {
        let dev = crate::platform::device_name();
        match self {
            Self::WifiOff => l10n.fmt("online-err-wifi-off", &[("device", dev.into())]),
            Self::Connecting => l10n.t("online-err-connecting").into_owned(),
            Self::NoConnection => l10n.t("online-err-no-connection").into_owned(),
            Self::InvalidUrl => l10n.t("brief-err-invalid-url").into_owned(),
            Self::Building => l10n.t("brief-err-building").into_owned(),
            Self::Expired => l10n.t("brief-err-expired").into_owned(),
            Self::Timeout => l10n.t("online-err-timeout").into_owned(),
            Self::Unreachable => l10n.t("brief-err-unreachable").into_owned(),
            Self::TooLarge => l10n.t("online-err-too-large").into_owned(),
            Self::Status(code) => l10n.fmt("online-err-status", &[("code", (*code).into())]),
            Self::InvalidData(_) => l10n.t("brief-err-invalid-data").into_owned(),
        }
    }

    pub fn kind(&self) -> String {
        match self {
            Self::WifiOff => "wifi off".into(),
            Self::Connecting => "connecting".into(),
            Self::NoConnection => "no connection".into(),
            Self::InvalidUrl => "invalid url".into(),
            Self::Building => "503 building".into(),
            Self::Expired => "404 expired".into(),
            Self::Timeout => "timeout".into(),
            Self::Unreachable => "unreachable".into(),
            Self::TooLarge => "too large".into(),
            Self::Status(c) => format!("HTTP {c}"),
            Self::InvalidData(e) => format!("invalid data: {e}"),
        }
    }
}

fn map_fetch_err(err: FetchError, article: bool) -> BriefError {
    match err {
        FetchError::Timeout => BriefError::Timeout,
        FetchError::Unreachable(_) | FetchError::Tls(_) => BriefError::Unreachable,
        FetchError::TooLarge(_) => BriefError::TooLarge,
        FetchError::Status(503) => BriefError::Building,
        FetchError::Status(404) if article => BriefError::Expired,
        FetchError::Status(code) => BriefError::Status(code),
        FetchError::Insecure(_) | FetchError::Other(_) => BriefError::InvalidData(err.reason()),
    }
}

fn client() -> Client {
    // LAN server uses plain HTTP (no TLS, no auth).
    Client::new(CONNECT_TIMEOUT, REQUEST_TIMEOUT, false)
}

/// Fetches `GET <base_url>/brief.json`.
pub fn fetch_index(base_url: &str) -> Result<BriefIndex, BriefError> {
    let base = normalize_base_url(base_url).ok_or(BriefError::InvalidUrl)?;
    let url = format!("{base}/brief.json");
    let bytes = client().get(&url, INDEX_LIMIT).map_err(|e| map_fetch_err(e, false))?;
    serde_json::from_slice::<BriefIndex>(&bytes).map_err(|e| BriefError::InvalidData(e.to_string()))
}

/// Fetches `GET <base_url><article_path>` and validates UTF-8 Markdown.
pub fn fetch_article(base_url: &str, article_path: &str) -> Result<Vec<u8>, BriefError> {
    let url = resolve_article_url(base_url, article_path).ok_or(BriefError::InvalidUrl)?;
    let bytes = client().get(&url, ARTICLE_LIMIT).map_err(|e| map_fetch_err(e, true))?;
    let text = markdown::normalize_bytes(&bytes).map_err(|e| BriefError::InvalidData(e.to_string()))?;
    if text.trim().is_empty() {
        return Err(BriefError::InvalidData("empty markdown".into()));
    }
    Ok(text.as_bytes().to_vec())
}

/// Fetches `GET <base_url>/status`.
pub fn fetch_status(base_url: &str) -> Result<BriefStatus, BriefError> {
    let base = normalize_base_url(base_url).ok_or(BriefError::InvalidUrl)?;
    let url = format!("{base}/status");
    let bytes = client().get(&url, STATUS_LIMIT).map_err(|e| map_fetch_err(e, false))?;
    serde_json::from_slice::<BriefStatus>(&bytes).map_err(|e| BriefError::InvalidData(e.to_string()))
}

/// Triggers an async rebuild via `POST <base_url>/refresh`.
pub fn trigger_refresh(base_url: &str) -> Result<RefreshReply, BriefError> {
    let base = normalize_base_url(base_url).ok_or(BriefError::InvalidUrl)?;
    let url = format!("{base}/refresh");
    let answer = client().post_json(&url, &[], b"{}", STATUS_LIMIT).map_err(|e| map_fetch_err(e, false))?;
    if answer.status == 200 || answer.status == 202 {
        #[derive(serde::Deserialize)]
        struct Body {
            #[serde(default)]
            status: String,
        }
        let body = serde_json::from_slice::<Body>(&answer.body).ok();
        return match body.as_ref().map(|b| b.status.as_str()) {
            Some("already_running") => Ok(RefreshReply::AlreadyRunning),
            _ => Ok(RefreshReply::Started),
        };
    }
    if answer.status == 503 {
        return Err(BriefError::Building);
    }
    Err(BriefError::Status(answer.status))
}
