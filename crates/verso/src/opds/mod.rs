//! OPDS 1.2 client: Atom feed parsing, Basic-auth HTTP fetching, OpenSearch
//! resolution, and streaming book downloads on background worker threads.
//!
//! All network calls go through [`crate::net::Client`] (`ureq` + `rustls` with
//! bundled `webpki-roots`). Feeds and OpenSearch descriptions are parsed with
//! `quick-xml`, and books stream into a hidden `.part` file before atomic
//! rename and a library rescan.
pub mod client;
pub mod feed;
pub mod worker;

use std::fmt;

use crate::i18n::L10n;
use crate::net::{FetchError, SaveError};

/// Why an OPDS feed fetch, search, or book download failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpdsError {
    WifiOff,
    Connecting,
    NoConnection,
    InvalidUrl(String),
    Fetch(FetchError),
    Parse(String),
    Io(String),
    Cancelled,
}

impl OpdsError {
    /// Short, user-facing description in `l10n` shown in the OPDS screen and toasts.
    pub fn localized(&self, l10n: L10n) -> String {
        match self {
            OpdsError::WifiOff => l10n.t("opds-err-wifi-off").into_owned(),
            OpdsError::Connecting => l10n.t("opds-err-connecting").into_owned(),
            OpdsError::NoConnection => l10n.t("opds-err-no-connection").into_owned(),
            OpdsError::InvalidUrl(msg) => l10n.fmt("opds-err-invalid-url", &[("detail", msg.as_str().into())]),
            OpdsError::Fetch(FetchError::Timeout) => l10n.t("opds-err-timeout").into_owned(),
            OpdsError::Fetch(FetchError::Unreachable(_)) => l10n.t("opds-err-unreachable").into_owned(),
            OpdsError::Fetch(FetchError::Tls(_)) => l10n.t("opds-err-tls").into_owned(),
            OpdsError::Fetch(FetchError::Status(401 | 403)) => l10n.t("opds-err-auth").into_owned(),
            OpdsError::Fetch(FetchError::Status(404)) => l10n.t("opds-err-not-found").into_owned(),
            OpdsError::Fetch(FetchError::Status(code)) => l10n.fmt("opds-err-http", &[("code", (*code as u64).into())]),
            OpdsError::Fetch(FetchError::TooLarge(_)) => l10n.t("opds-err-too-large").into_owned(),
            OpdsError::Fetch(FetchError::Insecure(_)) => l10n.t("opds-err-insecure").into_owned(),
            OpdsError::Fetch(FetchError::Other(msg)) => {
                l10n.fmt("opds-err-network", &[("detail", msg.as_str().into())])
            }
            OpdsError::Parse(msg) => l10n.fmt("opds-err-parse", &[("detail", msg.as_str().into())]),
            OpdsError::Io(msg) => l10n.fmt("opds-err-io", &[("detail", msg.as_str().into())]),
            OpdsError::Cancelled => l10n.t("opds-err-cancelled").into_owned(),
        }
    }

    /// Short English description (used by `Display` and tests).
    pub fn plain(&self) -> String {
        self.localized(L10n::english())
    }
}

impl fmt::Display for OpdsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.plain())
    }
}

impl std::error::Error for OpdsError {}

impl From<FetchError> for OpdsError {
    fn from(e: FetchError) -> Self {
        OpdsError::Fetch(e)
    }
}

impl From<SaveError> for OpdsError {
    fn from(e: SaveError) -> Self {
        match e {
            SaveError::Fetch(f) => OpdsError::Fetch(f),
            SaveError::Io(io) => OpdsError::Io(io.to_string()),
            SaveError::Cancelled => OpdsError::Cancelled,
        }
    }
}

#[cfg(test)]
mod tests;
