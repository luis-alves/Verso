//! HTTP client helpers for OPDS 1.2: Basic Auth headers, relative URL
//! resolution, OpenSearch URL construction, feed fetching, and atomic book
//! downloads through [`crate::net::Client`].
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::OpdsError;
use super::feed::{Feed, SearchLink, parse_feed, parse_opensearch_template};
use crate::net::Client;
use crate::store::OpdsCatalog;

/// Maximum feed or OpenSearch XML size accepted in memory (4 MiB).
pub const MAX_FEED_BYTES: u64 = 4 * 1024 * 1024;
/// Maximum single book download size (512 MiB).
pub const MAX_BOOK_BYTES: u64 = 512 * 1024 * 1024;

/// Timeouts used by OPDS requests and streaming book downloads.
#[derive(Clone, Copy, Debug)]
pub struct Timeouts {
    pub connect: Duration,
    pub feed: Duration,
    pub download_idle: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self { connect: Duration::from_secs(10), feed: Duration::from_secs(30), download_idle: Duration::from_secs(30) }
    }
}

/// Builds the `Authorization: Basic …` header value when credentials are set.
pub fn basic_auth_header(catalog: &OpdsCatalog) -> Option<String> {
    let user = catalog.username.as_deref().unwrap_or("");
    let pass = catalog.password.as_deref().unwrap_or("");
    if user.is_empty() && pass.is_empty() {
        return None;
    }
    let encoded = STANDARD.encode(format!("{user}:{pass}"));
    Some(format!("Basic {encoded}"))
}

/// Resolves `href` against `base` according to RFC 3986.
pub fn resolve_url(base: &str, href: &str) -> Result<String, OpdsError> {
    let href = href.trim();
    if href.is_empty() {
        return Err(OpdsError::InvalidUrl("empty link".into()));
    }
    if href.starts_with("http://") || href.starts_with("https://") {
        return Ok(href.to_owned());
    }
    let (scheme, rest) =
        base.split_once("://").ok_or_else(|| OpdsError::InvalidUrl(format!("missing scheme in {base}")))?;
    let (authority, base_path_query) = match rest.find(['/', '?', '#']) {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if authority.is_empty() {
        return Err(OpdsError::InvalidUrl(format!("missing host in {base}")));
    }
    if let Some(without_scheme) = href.strip_prefix("//") {
        return Ok(format!("{scheme}://{without_scheme}"));
    }
    if href.starts_with('/') {
        return Ok(format!("{scheme}://{authority}{href}"));
    }
    let base_no_frag = base_path_query.split('#').next().unwrap_or("/");
    let base_path = base_no_frag.split('?').next().unwrap_or("/");
    if href.starts_with('?') {
        let path = if base_path.is_empty() { "/" } else { base_path };
        return Ok(format!("{scheme}://{authority}{path}{href}"));
    }
    if href.starts_with('#') {
        return Ok(format!("{scheme}://{authority}{base_no_frag}{href}"));
    }
    // Relative path: resolve against the directory of `base_path`.
    let dir = match base_path.rfind('/') {
        Some(idx) => &base_path[..=idx],
        None => "/",
    };
    let (rel_path, rel_suffix) = match href.find(['?', '#']) {
        Some(idx) => (&href[..idx], &href[idx..]),
        None => (href, ""),
    };
    let merged = normalize_dot_segments(&format!("{dir}{rel_path}"));
    Ok(format!("{scheme}://{authority}{merged}{rel_suffix}"))
}

fn normalize_dot_segments(path: &str) -> String {
    let trailing_slash = path.ends_with('/') || path.ends_with("/.") || path.ends_with("/..");
    let mut stack: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other),
        }
    }
    let mut out = String::from("/");
    out.push_str(&stack.join("/"));
    if trailing_slash && !out.ends_with('/') {
        out.push('/');
    }
    out
}

/// Percent-encodes `input` for a URL query parameter or path segment.
pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Builds a concrete search URL from a resolved template, a feed search link,
/// or a Calibre-Web `/opds/search/{query}` fallback.
pub fn build_search_url(
    template: Option<&str>,
    search_link: Option<&SearchLink>,
    catalog_url: &str,
    query: &str,
) -> Result<String, OpdsError> {
    let encoded = percent_encode(query.trim());
    if let Some(tmpl) = template {
        return Ok(apply_search_template(tmpl, &encoded));
    }
    match search_link {
        Some(SearchLink::Template(tmpl)) => Ok(apply_search_template(tmpl, &encoded)),
        Some(SearchLink::AtomUrl(url)) => {
            if url.contains("{searchTerms}") {
                Ok(apply_search_template(url, &encoded))
            } else if url.contains('?') {
                Ok(format!("{url}&query={encoded}"))
            } else {
                Ok(format!("{}?query={encoded}", url.trim_end_matches('/')))
            }
        }
        Some(SearchLink::OpenSearchDescription(_)) | None => {
            // Calibre-Web fallback: `<catalog_base>/search/{query}`.
            let base = catalog_url.split(['?', '#']).next().unwrap_or(catalog_url).trim_end_matches('/');
            Ok(format!("{base}/search/{encoded}"))
        }
    }
}

fn apply_search_template(template: &str, encoded_query: &str) -> String {
    let replaced = template.replace("{searchTerms}", encoded_query).replace("{searchTerms?}", encoded_query);
    // Drop any remaining optional OpenSearch placeholders like `{startPage?}`.
    let mut out = String::with_capacity(replaced.len());
    let mut chars = replaced.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' {
            let mut inner = String::new();
            let mut closed = false;
            for c in chars.by_ref() {
                if c == '}' {
                    closed = true;
                    break;
                }
                inner.push(c);
            }
            if closed && inner.ends_with('?') {
                continue;
            }
            out.push('{');
            out.push_str(&inner);
            if closed {
                out.push('}');
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Plain HTTP only when the catalog itself is explicitly `http://` (local LAN / test servers).
fn https_only(url: &str) -> bool {
    !url.starts_with("http://")
}

/// Fetches and parses an OPDS 1.2 feed from `url`.
pub fn fetch_feed(url: &str, catalog: &OpdsCatalog, timeouts: Timeouts) -> Result<Feed, OpdsError> {
    let client = Client::new(timeouts.connect, timeouts.feed, https_only(url));
    let auth = basic_auth_header(catalog);
    let mut headers: Vec<(&str, &str)> = vec![("Accept", "application/atom+xml, application/xml, text/xml")];
    if let Some(auth) = &auth {
        headers.push(("Authorization", auth.as_str()));
    }
    let bytes = client.get_headers(url, &headers, MAX_FEED_BYTES)?;
    parse_feed(&bytes, url)
}

/// Fetches an OpenSearch Description XML document and extracts its search URL template.
pub fn fetch_opensearch_template(
    url: &str,
    catalog: &OpdsCatalog,
    timeouts: Timeouts,
) -> Result<Option<String>, OpdsError> {
    let client = Client::new(timeouts.connect, timeouts.feed, https_only(url));
    let auth = basic_auth_header(catalog);
    let mut headers: Vec<(&str, &str)> =
        vec![("Accept", "application/opensearchdescription+xml, application/xml, text/xml")];
    if let Some(auth) = &auth {
        headers.push(("Authorization", auth.as_str()));
    }
    let bytes = client.get_headers(url, &headers, MAX_FEED_BYTES)?;
    parse_opensearch_template(&bytes, url)
}

/// Streams a book to `<dest_dir>/.<filename>.part` and atomically renames it
/// to `<dest_dir>/<filename>` on completion. Cleans up the `.part` file on
/// error or cancellation.
#[allow(clippy::too_many_arguments)]
pub fn download_book(
    url: &str,
    catalog: &OpdsCatalog,
    dest_dir: &Path,
    filename: &str,
    timeouts: Timeouts,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, OpdsError> {
    std::fs::create_dir_all(dest_dir).map_err(|e| OpdsError::Io(e.to_string()))?;
    let final_path = dest_dir.join(filename);
    let part_path = dest_dir.join(format!(".{filename}.part"));
    let client = Client::for_downloads(timeouts.connect, timeouts.download_idle, https_only(url));
    let auth = basic_auth_header(catalog);
    let mut headers: Vec<(&str, &str)> = Vec::new();
    if let Some(auth) = &auth {
        headers.push(("Authorization", auth.as_str()));
    }
    let mut cb = |done: u64, total: Option<u64>| {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        progress(done, total);
        true
    };
    let result = client.download_to_file(url, &headers, &part_path, MAX_BOOK_BYTES, &mut cb);
    match result {
        Ok(_) => {
            if cancel.load(Ordering::Relaxed) {
                let _ = std::fs::remove_file(&part_path);
                return Err(OpdsError::Cancelled);
            }
            std::fs::rename(&part_path, &final_path).map_err(|e| {
                let _ = std::fs::remove_file(&part_path);
                OpdsError::Io(e.to_string())
            })?;
            Ok(final_path)
        }
        Err(err) => {
            let _ = std::fs::remove_file(&part_path);
            Err(err.into())
        }
    }
}
