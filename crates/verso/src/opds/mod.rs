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
    /// Short, user-facing description shown in the OPDS screen and toasts.
    pub fn plain(&self) -> String {
        match self {
            OpdsError::WifiOff => "Wi-Fi is off. Turn it on to browse OPDS.".into(),
            OpdsError::Connecting => "Wi-Fi is still connecting. Try again in a moment.".into(),
            OpdsError::NoConnection => "Couldn’t connect to Wi-Fi. Check that a saved network is in range.".into(),
            OpdsError::InvalidUrl(msg) => format!("Invalid catalog URL: {msg}"),
            OpdsError::Fetch(FetchError::Timeout) => "The server took too long to answer.".into(),
            OpdsError::Fetch(FetchError::Unreachable(_)) => "Couldn’t reach the OPDS server.".into(),
            OpdsError::Fetch(FetchError::Tls(_)) => {
                "Couldn’t connect securely. Check the device’s date and time.".into()
            }
            OpdsError::Fetch(FetchError::Status(401 | 403)) => {
                "Authentication failed. Check username and password in settings.json.".into()
            }
            OpdsError::Fetch(FetchError::Status(404)) => "Not found on the OPDS server (HTTP 404).".into(),
            OpdsError::Fetch(FetchError::Status(code)) => format!("The OPDS server returned an error (HTTP {code})."),
            OpdsError::Fetch(FetchError::TooLarge(_)) => "The server’s response was too large.".into(),
            OpdsError::Fetch(FetchError::Insecure(_)) => "The OPDS URL is not HTTPS.".into(),
            OpdsError::Fetch(FetchError::Other(msg)) => format!("Network error: {msg}"),
            OpdsError::Parse(msg) => format!("Couldn’t read the OPDS feed: {msg}"),
            OpdsError::Io(msg) => format!("Couldn’t save the book: {msg}"),
            OpdsError::Cancelled => "Download cancelled.".into(),
        }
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
