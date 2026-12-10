//! OPDS 1.2 (Atom) feed and OpenSearch description parser built on `quick-xml`.
//!
//! Handles namespace-prefixed tags (e.g. `atom:feed`, `dcterms:language`),
//! relative-to-absolute link resolution, acquisition format prioritization
//! (`epub` → `pdf` → `fb2` → `cbz` → `txt`), and FAT32-safe filename
//! sanitization.
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use super::OpdsError;
use super::client::resolve_url;

/// Acquisition `rel` prefix defined by OPDS 1.2.
const ACQUISITION_REL_PREFIX: &str = "http://opds-spec.org/acquisition";
/// Max XML elements parsed from one feed to bound CPU and memory.
const MAX_ELEMENTS: usize = 50_000;
/// Characters kept before the extension when sanitizing filenames for FAT32.
const MAX_STEM_CHARS: usize = 160;

/// How a catalog advertises search in its feed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchLink {
    /// An OpenSearch Description XML document (`type="application/opensearchdescription+xml"`).
    OpenSearchDescription(String),
    /// A URL template already containing `{searchTerms}`.
    Template(String),
    /// A direct Atom search endpoint (e.g. Calibre-Web's `/opds/search`).
    AtomUrl(String),
}

/// A parsed OPDS 1.2 Atom feed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feed {
    /// Absolute URL the feed was fetched from.
    pub url: String,
    pub title: String,
    pub next_url: Option<String>,
    pub prev_url: Option<String>,
    pub search_link: Option<SearchLink>,
    pub entries: Vec<Entry>,
}

/// One entry in an OPDS feed: either a navigation link (shelf, category, sort)
/// or an acquisition entry (a downloadable book).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub summary: Option<String>,
    pub navigation_url: Option<String>,
    pub acquisitions: Vec<AcquisitionLink>,
}

/// One downloadable representation of a book entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcquisitionLink {
    pub href: String,
    pub mime_type: String,
    pub rel: String,
    pub length: Option<u64>,
    pub title: Option<String>,
}

impl AcquisitionLink {
    /// Normalized MIME type (lowercase, without parameters like `;charset=utf-8`).
    pub fn media_type(&self) -> &str {
        self.mime_type.split(';').next().unwrap_or("").trim()
    }

    /// Priority among formats Verso can read (lower is preferred).
    pub fn priority(&self) -> Option<u8> {
        match self.media_type().to_ascii_lowercase().as_str() {
            "application/epub+zip" => Some(0),
            "application/pdf" => Some(1),
            "application/fb2+zip" | "application/x-fb2+zip" => Some(2),
            "application/x-fictionbook+xml" | "application/fb2+xml" | "text/fb2+xml" => Some(3),
            "application/vnd.comicbook+zip" | "application/x-cbz" => Some(4),
            "text/plain" => Some(5),
            _ => None,
        }
    }

    /// File extension for supported formats.
    pub fn extension(&self) -> Option<&'static str> {
        match self.media_type().to_ascii_lowercase().as_str() {
            "application/epub+zip" => Some("epub"),
            "application/pdf" => Some("pdf"),
            "application/fb2+zip" | "application/x-fb2+zip" => Some("fb2.zip"),
            "application/x-fictionbook+xml" | "application/fb2+xml" | "text/fb2+xml" => Some("fb2"),
            "application/vnd.comicbook+zip" | "application/x-cbz" => Some("cbz"),
            "text/plain" => Some("txt"),
            _ => None,
        }
    }

    /// Short uppercase badge shown in the UI.
    pub fn format_label(&self) -> Option<&'static str> {
        match self.media_type().to_ascii_lowercase().as_str() {
            "application/epub+zip" => Some("EPUB"),
            "application/pdf" => Some("PDF"),
            "application/fb2+zip"
            | "application/x-fb2+zip"
            | "application/x-fictionbook+xml"
            | "application/fb2+xml"
            | "text/fb2+xml" => Some("FB2"),
            "application/vnd.comicbook+zip" | "application/x-cbz" => Some("CBZ"),
            "text/plain" => Some("TXT"),
            _ => None,
        }
    }
}

impl Entry {
    /// Best downloadable format supported by Verso, preferring EPUB → PDF → FB2 → CBZ → TXT.
    pub fn best_acquisition(&self) -> Option<&AcquisitionLink> {
        self.acquisitions
            .iter()
            .filter_map(|link| link.priority().map(|prio| (prio, link)))
            .min_by_key(|(prio, _)| *prio)
            .map(|(_, link)| link)
    }

    /// True when this entry offers at least one downloadable book format Verso supports.
    pub fn is_book(&self) -> bool {
        self.best_acquisition().is_some()
    }

    /// Authors joined with `, `.
    pub fn author_line(&self) -> String {
        self.authors.join(", ")
    }

    /// Sanitized filename: `<Title> - <Author>.<ext>` (or `<Title>.<ext>` without an author).
    pub fn filename(&self, acq: &AcquisitionLink) -> String {
        let ext = acq.extension().unwrap_or("epub");
        let title = sanitize_component(&self.title);
        let author = sanitize_component(&self.author_line());
        let stem = match (title.is_empty(), author.is_empty()) {
            (false, false) => format!("{title} - {author}"),
            (false, true) => title,
            (true, false) => author,
            (true, true) => "Untitled".to_owned(),
        };
        let stem = truncate_chars(&stem, MAX_STEM_CHARS);
        format!("{stem}.{ext}")
    }
}

/// Parses an OPDS 1.2 Atom feed XML document, resolving relative links against `base_url`.
pub fn parse_feed(xml: &[u8], base_url: &str) -> Result<Feed, OpdsError> {
    let mut reader = Reader::from_reader(xml);
    let mut feed = Feed { url: base_url.to_owned(), ..Feed::default() };
    let mut seen_feed = false;
    let mut path: Vec<String> = Vec::new();
    let mut current_entry: Option<Entry> = None;
    let mut current_nav_priority: u8 = u8::MAX;
    let mut text_buf = String::new();
    let mut text_is_html = false;
    let mut count = 0usize;

    loop {
        let event = reader.read_event().map_err(|e| OpdsError::Parse(e.to_string()))?;
        let empty = matches!(&event, Event::Empty(_));
        match event {
            Event::Start(e) | Event::Empty(e) => {
                count += 1;
                if count > MAX_ELEMENTS {
                    return Err(OpdsError::Parse("feed is too large".into()));
                }
                let tag = local_name(e.name().as_ref());
                if path.is_empty() && tag == "feed" {
                    seen_feed = true;
                }
                let attrs = read_attrs(&e, &reader)?;

                match tag.as_str() {
                    "entry" if depth_is(&path, &["feed"]) => {
                        current_entry = Some(Entry::default());
                        current_nav_priority = u8::MAX;
                    }
                    "link" if depth_is(&path, &["feed"]) => {
                        handle_feed_link(&mut feed, &attrs, base_url);
                    }
                    "link" if depth_is(&path, &["feed", "entry"]) => {
                        if let Some(entry) = &mut current_entry {
                            handle_entry_link(entry, &mut current_nav_priority, &attrs, base_url);
                        }
                    }
                    "title" | "id" | "summary" | "content" | "name" => {
                        text_buf.clear();
                        let typ = attr(&attrs, "type").to_ascii_lowercase();
                        text_is_html = typ.contains("html");
                    }
                    _ => {}
                }

                if empty && tag == "entry" && depth_is(&path, &["feed"]) {
                    if let Some(entry) = current_entry.take() {
                        feed.entries.push(entry);
                    }
                } else if !empty {
                    path.push(tag);
                }
            }
            Event::End(e) => {
                let tag = local_name(e.name().as_ref());
                match tag.as_str() {
                    "title" if depth_is(&path, &["feed", "title"]) => {
                        let t = clean_text(&text_buf, text_is_html);
                        if !t.is_empty() {
                            feed.title = t;
                        }
                    }
                    "title" if depth_is(&path, &["feed", "entry", "title"]) => {
                        if let Some(entry) = &mut current_entry {
                            entry.title = clean_text(&text_buf, text_is_html);
                        }
                    }
                    "id" if depth_is(&path, &["feed", "entry", "id"]) => {
                        if let Some(entry) = &mut current_entry {
                            entry.id = text_buf.trim().to_owned();
                        }
                    }
                    "name" if depth_is(&path, &["feed", "entry", "author", "name"]) => {
                        if let Some(entry) = &mut current_entry {
                            let name = clean_text(&text_buf, false);
                            if !name.is_empty() && !entry.authors.contains(&name) {
                                entry.authors.push(name);
                            }
                        }
                    }
                    "summary" if depth_is(&path, &["feed", "entry", "summary"]) => {
                        if let Some(entry) = &mut current_entry {
                            let s = clean_text(&text_buf, text_is_html);
                            if !s.is_empty() {
                                entry.summary = Some(s);
                            }
                        }
                    }
                    "content" if depth_is(&path, &["feed", "entry", "content"]) => {
                        if let Some(entry) = &mut current_entry
                            && entry.summary.is_none()
                        {
                            let s = clean_text(&text_buf, text_is_html);
                            if !s.is_empty() {
                                entry.summary = Some(s);
                            }
                        }
                    }
                    "entry" if depth_is(&path, &["feed", "entry"]) => {
                        if let Some(mut entry) = current_entry.take() {
                            if entry.id.is_empty() {
                                entry.id = entry
                                    .navigation_url
                                    .clone()
                                    .or_else(|| entry.acquisitions.first().map(|a| a.href.clone()))
                                    .unwrap_or_else(|| entry.title.clone());
                            }
                            if !entry.title.is_empty()
                                || entry.navigation_url.is_some()
                                || !entry.acquisitions.is_empty()
                            {
                                feed.entries.push(entry);
                            }
                        }
                    }
                    _ => {}
                }
                path.pop();
            }
            Event::Text(e) => {
                if wants_text(&path) {
                    let s = e.xml_content(XmlVersion::Implicit1_0).map_err(|err| OpdsError::Parse(err.to_string()))?;
                    text_buf.push_str(&s);
                }
            }
            Event::CData(e) => {
                if wants_text(&path) {
                    let s = e.xml_content(XmlVersion::Implicit1_0).map_err(|err| OpdsError::Parse(err.to_string()))?;
                    text_buf.push_str(&s);
                }
            }
            Event::GeneralRef(e) => {
                if wants_text(&path) {
                    let name = e.decode().map_err(|err| OpdsError::Parse(err.to_string()))?;
                    let entity = format!("&{name};");
                    match quick_xml::escape::unescape(&entity) {
                        Ok(decoded) => text_buf.push_str(&decoded),
                        Err(_) => text_buf.push_str(&entity),
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if !seen_feed {
        return Err(OpdsError::Parse("not an Atom/OPDS feed".into()));
    }
    Ok(feed)
}

/// Parses an OpenSearch Description XML document and returns the Atom search
/// URL template (resolved against `base_url`).
pub fn parse_opensearch_template(xml: &[u8], base_url: &str) -> Result<Option<String>, OpdsError> {
    let mut reader = Reader::from_reader(xml);
    let mut fallback: Option<String> = None;
    let mut count = 0usize;
    loop {
        let event = reader.read_event().map_err(|e| OpdsError::Parse(e.to_string()))?;
        match event {
            Event::Start(e) | Event::Empty(e) => {
                count += 1;
                if count > MAX_ELEMENTS {
                    return Err(OpdsError::Parse("OpenSearch description is too large".into()));
                }
                if local_name(e.name().as_ref()).eq_ignore_ascii_case("url") {
                    let attrs = read_attrs(&e, &reader)?;
                    let template = attr(&attrs, "template");
                    if template.is_empty() {
                        continue;
                    }
                    let Ok(resolved) = resolve_url(base_url, template) else {
                        continue;
                    };
                    let typ = attr(&attrs, "type").to_ascii_lowercase();
                    if typ.contains("application/atom+xml") {
                        return Ok(Some(resolved));
                    }
                    if fallback.is_none() {
                        fallback = Some(resolved);
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(fallback)
}

fn handle_feed_link(feed: &mut Feed, attrs: &[(String, String)], base_url: &str) {
    let href = attr(attrs, "href");
    if href.is_empty() {
        return;
    }
    let Ok(resolved) = resolve_url(base_url, href) else {
        return;
    };
    let rel = attr(attrs, "rel").to_ascii_lowercase();
    let typ = attr(attrs, "type").to_ascii_lowercase();

    match rel.as_str() {
        "next" if feed.next_url.is_none() => feed.next_url = Some(resolved),
        "previous" | "prev" if feed.prev_url.is_none() => feed.prev_url = Some(resolved),
        "search" => {
            let link = if typ.contains("opensearchdescription+xml") {
                SearchLink::OpenSearchDescription(resolved)
            } else if resolved.contains("{searchTerms}") {
                SearchLink::Template(resolved)
            } else {
                SearchLink::AtomUrl(resolved)
            };
            // Prefer an explicit Template or OpenSearchDescription over a plain AtomUrl.
            let replace = matches!(
                (&feed.search_link, &link),
                (None, _)
                    | (Some(SearchLink::AtomUrl(_)), SearchLink::Template(_) | SearchLink::OpenSearchDescription(_))
                    | (Some(SearchLink::OpenSearchDescription(_)), SearchLink::Template(_))
            );
            if replace {
                feed.search_link = Some(link);
            }
        }
        _ => {}
    }
}

fn handle_entry_link(entry: &mut Entry, nav_priority: &mut u8, attrs: &[(String, String)], base_url: &str) {
    let href = attr(attrs, "href");
    if href.is_empty() {
        return;
    }
    let Ok(resolved) = resolve_url(base_url, href) else {
        return;
    };
    let rel = attr(attrs, "rel");
    let rel_lower = rel.to_ascii_lowercase();
    let typ = attr(attrs, "type");
    let typ_lower = typ.to_ascii_lowercase();

    if rel_lower.starts_with(ACQUISITION_REL_PREFIX) {
        let length = attr(attrs, "length").parse::<u64>().ok();
        let title = attr(attrs, "title");
        entry.acquisitions.push(AcquisitionLink {
            href: resolved,
            mime_type: typ.to_owned(),
            rel: rel.to_owned(),
            length,
            title: (!title.is_empty()).then(|| title.to_owned()),
        });
        return;
    }

    if typ_lower.contains("application/atom+xml")
        && !rel_lower.starts_with("http://opds-spec.org/image")
        && !matches!(rel_lower.as_str(), "self" | "up" | "start" | "search")
    {
        let priority = match rel_lower.as_str() {
            "subsection" | "" => 0,
            r if r.starts_with("http://opds-spec.org/sort/") || r.starts_with("http://opds-spec.org/featured") => 1,
            "alternate" => 2,
            _ => 3,
        };
        if priority < *nav_priority {
            *nav_priority = priority;
            entry.navigation_url = Some(resolved);
        }
    }
}

fn wants_text(path: &[String]) -> bool {
    depth_is(path, &["feed", "title"])
        || depth_is(path, &["feed", "entry", "title"])
        || depth_is(path, &["feed", "entry", "id"])
        || depth_is(path, &["feed", "entry", "summary"])
        || depth_is(path, &["feed", "entry", "content"])
        || depth_is(path, &["feed", "entry", "author", "name"])
}

fn depth_is(path: &[String], expected: &[&str]) -> bool {
    path.len() == expected.len() && path.iter().zip(expected).all(|(a, b)| a == b)
}

fn local_name(raw: &[u8]) -> String {
    let local = raw.rsplit(|&b| b == b':').next().unwrap_or(raw);
    String::from_utf8_lossy(local).into_owned()
}

fn read_attrs(e: &BytesStart<'_>, reader: &Reader<&[u8]>) -> Result<Vec<(String, String)>, OpdsError> {
    let mut out = Vec::new();
    for attr in e.attributes() {
        let attr = attr.map_err(|err| OpdsError::Parse(err.to_string()))?;
        let key = local_name(attr.key.as_ref());
        let val = attr
            .decoded_and_normalized_value(XmlVersion::Implicit1_0, reader.decoder())
            .map_err(|err| OpdsError::Parse(err.to_string()))?
            .into_owned();
        out.push((key, val));
    }
    Ok(out)
}

fn attr<'a>(attrs: &'a [(String, String)], key: &str) -> &'a str {
    attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or("")
}

fn clean_text(raw: &str, html: bool) -> String {
    let plain = if html || (raw.contains('<') && raw.contains('>')) { strip_html(raw) } else { raw.to_owned() };
    let unescaped = match quick_xml::escape::unescape(&plain) {
        Ok(decoded) => decoded.into_owned(),
        Err(_) => plain,
    };
    collapse_whitespace(&unescaped)
}

/// Strips HTML tags from summaries/descriptions while preserving word breaks.
fn strip_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn collapse_whitespace(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = true;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Removes filesystem-unsafe characters (FAT32 + POSIX) and collapses whitespace.
pub fn sanitize_component(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            cleaned.push(' ');
        } else {
            cleaned.push(ch);
        }
    }
    collapse_whitespace(&cleaned).trim_matches('.').trim().to_owned()
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let trimmed: String = s.chars().take(max_chars).collect();
    trimmed.trim().trim_end_matches('.').to_owned()
}
