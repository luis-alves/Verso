//! Bounded, in-memory EPUB package inspection. Never invokes crengine or extracts files.
//!
//! A book's length (`Metadata::length`, for progress bars that follow it) is
//! counted here too, by streaming every HTML spine item through
//! `TextCounter`: text characters, because file sizes mostly measure images,
//! fonts and markup, and page counts need the book opened. It is most of a
//! metadata read's time, on the library worker only.
//!
//! DRM detection is here too: `META-INF/encryption.xml` when it names an
//! algorithm, and the opening bytes of every non-empty HTML spine item
//! (Kobo's DRM scrambles entries while leaving the OPF readable).
#[cfg(feature = "audio")]
use super::{Book, format::BookFormat};
use super::{Metadata, source, squash};
use anyhow::{Context, Result, ensure};
use quick_xml::{Reader, events::Event};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufReader, Read, Seek};
use std::path::Path;
use zip::ZipArchive;

pub mod offsets;

pub const XML_LIMIT: u64 = 2 * 1024 * 1024;
/// The most elements one package or cover XML may have.
const XML_NODES: usize = 20_000;
pub const IMAGE_LIMIT: u64 = 12 * 1024 * 1024;
/// The most cover pages parsed for the image they show; real books have one.
const COVER_PAGES: usize = 4;
/// The read buffer under [`open`]'s archive.
const BUFFER: usize = 64 * 1024;

pub fn entry<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str, limit: u64) -> Result<Vec<u8>> {
    let file = zip.by_name(name).with_context(|| format!("missing EPUB entry {name}"))?;
    ensure!(file.size() <= limit, "EPUB entry exceeds {limit} bytes");
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "EPUB entry exceeds {limit} bytes");
    Ok(bytes)
}

#[derive(Default, Debug)]
pub(super) struct Node {
    pub(super) name: String,
    attrs: BTreeMap<String, String>,
    text: String,
    children: Vec<Node>,
}
impl Node {
    pub(super) fn attr(&self, name: &str) -> &str {
        self.attrs.get(name).map(String::as_str).unwrap_or_default()
    }
    pub(super) fn find(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|n| n.name == name)
    }
    pub(super) fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> {
        self.children.iter().filter(move |n| n.name == name)
    }
    /// A manifest's items by id (the first of a repeated id), so a spine of
    /// thousands of items isn't matched against it item by item.
    pub(super) fn items_by_id(&self) -> std::collections::HashMap<&str, &Node> {
        let mut items = std::collections::HashMap::new();
        for item in self.all("item") {
            items.entry(item.attr("id")).or_insert(item);
        }
        items
    }
}
fn local(name: &[u8]) -> String {
    String::from_utf8_lossy(name.rsplit(|&b| b == b':').next().unwrap_or_default()).into_owned()
}
fn xml(bytes: &[u8]) -> Result<Node> {
    let mut reader = Reader::from_reader(bytes);
    let mut stack = vec![Node::default()];
    let mut count = 0;
    loop {
        let event = reader.read_event()?;
        let empty = matches!(&event, Event::Empty(_));
        match event {
            Event::Start(e) | Event::Empty(e) => {
                count += 1;
                ensure!(count <= XML_NODES && stack.len() <= 64, "EPUB XML is too complex");
                let mut node = Node { name: local(e.name().as_ref()), ..Node::default() };
                for attr in e.attributes() {
                    let attr = attr?;
                    node.attrs.insert(
                        local(attr.key.as_ref()),
                        attr.decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0, reader.decoder())?
                            .into_owned(),
                    );
                }
                if empty {
                    if node.name == "br" && stack[1..].iter().any(|n| n.name == "description") {
                        stack.last_mut().unwrap().text.push('\n');
                    }
                    stack.last_mut().unwrap().children.push(node);
                } else {
                    stack.push(node);
                }
            }
            Event::End(_) => {
                ensure!(stack.len() > 1, "unexpected XML end");
                let mut node = stack.pop().unwrap();
                // Text fields keep the text of elements inside them; a
                // description written as XHTML keeps its paragraph breaks.
                // Moved, not copied: deep nesting would otherwise hold the
                // same text once per ancestor.
                if stack[1..].iter().any(|n| {
                    matches!(
                        n.name.as_str(),
                        "title" | "creator" | "language" | "identifier" | "publisher" | "date" | "contributor"
                    )
                }) {
                    stack.last_mut().unwrap().text.push_str(&std::mem::take(&mut node.text));
                } else if stack[1..].iter().any(|n| n.name == "description") {
                    let parent = stack.last_mut().unwrap();
                    parent.text.push_str(&std::mem::take(&mut node.text));
                    match node.name.as_str() {
                        "p" | "div" | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" => {
                            parent.text.push_str("\n\n")
                        }
                        "br" => parent.text.push('\n'),
                        _ => {}
                    }
                }
                stack.last_mut().unwrap().children.push(node);
            }
            Event::Text(e) => {
                stack.last_mut().unwrap().text.push_str(&e.xml_content(quick_xml::XmlVersion::Implicit1_0)?)
            }
            Event::CData(e) => {
                stack.last_mut().unwrap().text.push_str(&e.xml_content(quick_xml::XmlVersion::Implicit1_0)?)
            }
            Event::GeneralRef(e) => {
                let value = e.decode()?;
                let replacement = quick_xml::escape::unescape(&format!("&{value};"))?.into_owned();
                stack.last_mut().unwrap().text.push_str(&replacement);
            }
            Event::DocType(e) => ensure!(!e.contains(&b'['), "EPUB XML entity declarations are unsupported"),
            Event::Eof => break,
            _ => {}
        }
    }
    ensure!(stack.len() == 1 && stack[0].children.len() == 1, "incomplete EPUB XML");
    Ok(stack.pop().unwrap().children.remove(0))
}

/// Resolve an archive-local URI, including percent-encoded UTF-8 and dot segments.
pub fn resolve(base: &str, reference: &str) -> Result<String> {
    let reference = reference.split(['#', '?']).next().unwrap_or_default();
    ensure!(!reference.contains(':'), "external cover resource");
    // Some packagers write archive paths from the root ("/OEBPS/content.opf").
    let (base, reference) = reference.strip_prefix('/').map_or((base, reference), |rooted| ("", rooted));
    let mut decoded = Vec::new();
    let mut chars = reference.as_bytes().iter().copied();
    while let Some(b) = chars.next() {
        if b == b'%' {
            let a = chars.next().context("invalid URI escape")?;
            let b = chars.next().context("invalid URI escape")?;
            decoded.push(
                (a as char).to_digit(16).context("invalid URI escape")? as u8 * 16
                    + (b as char).to_digit(16).context("invalid URI escape")? as u8,
            );
        } else {
            decoded.push(b);
        }
    }
    let decoded = String::from_utf8(decoded)?;
    ensure!(!decoded.contains([':', '\\', '\0']) && !decoded.starts_with('/'), "invalid archive path");
    let mut parts: Vec<_> = base.rsplit_once('/').map_or(Vec::new(), |(p, _)| p.split('/').collect());
    for part in decoded.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                ensure!(parts.pop().is_some(), "archive path escapes root");
            }
            _ => parts.push(part),
        }
    }
    ensure!(!parts.is_empty(), "empty archive path");
    Ok(parts.join("/"))
}

fn text(node: Option<&Node>) -> String {
    node.map(|n| squash(&n.text)).unwrap_or_default()
}
/// Collapses runs of whitespace into single spaces and trims the ends.
fn cover_page<R: Read + Seek>(zip: &mut ZipArchive<R>, path: &str) -> Option<String> {
    let page = xml(&entry(zip, path, XML_LIMIT).ok()?).ok()?;
    fn image(node: &Node) -> Option<&str> {
        match node.name.as_str() {
            "img" => Some(node.attr("src")),
            "image" => Some(node.attr("href")),
            _ => node.children.iter().find_map(image),
        }
    }
    resolve(path, image(&page)?).ok()
}

/// Encryption algorithms that only obfuscate embedded fonts, which crengine
/// reads; any other algorithm in `META-INF/encryption.xml` is DRM.
const FONT_OBFUSCATION: [&str; 2] = ["http://www.idpf.org/2008/embedding", "http://ns.adobe.com/pdf/enc#RC"];

/// The error of a DRM-protected EPUB.
#[derive(Debug)]
pub struct DrmProtected;

impl std::fmt::Display for DrmProtected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(DRM_MESSAGE)
    }
}

impl std::error::Error for DrmProtected {}

pub const DRM_MESSAGE: &str = "This book is DRM-protected, so Verso can't open it. Verso opens DRM-free books only.";

/// The opening bytes of each spine item inspected for Kobo's DRM, which
/// scrambles entries while leaving the OPF readable.
const DRM_SAMPLE: usize = 512;

/// The spine items [`refuse_drm`] samples when a book is opened.
const REFUSE_ITEMS: usize = 8;

/// Whether the book's content is DRM-encrypted: an `EncryptionMethod` in
/// `META-INF/encryption.xml` other than font obfuscation. Streams the file,
/// so a book with thousands of encrypted entries isn't "too complex".
fn encrypted<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Result<bool> {
    const NAME: &str = "META-INF/encryption.xml";
    if zip.index_for_name(NAME).is_none() {
        return Ok(false);
    }
    let bytes = entry(zip, NAME, XML_LIMIT)?;
    let mut reader = Reader::from_reader(bytes.as_slice());
    loop {
        match reader.read_event()? {
            Event::Start(e) | Event::Empty(e) if local(e.name().as_ref()) == "EncryptionMethod" => {
                let algorithm = e
                    .attributes()
                    .flatten()
                    .find(|a| local(a.key.as_ref()) == "Algorithm")
                    .map(|a| String::from_utf8_lossy(&a.value).trim().to_owned())
                    .unwrap_or_default();
                if !FONT_OBFUSCATION.contains(&algorithm.as_str()) {
                    return Ok(true);
                }
            }
            Event::Eof => return Ok(false),
            _ => {}
        }
    }
}

/// Refuses a DRM-protected EPUB with [`DRM_MESSAGE`], before crengine shows
/// its encrypted text as garbage: `META-INF/encryption.xml`, or Kobo's DRM,
/// whose scrambled entries don't start with readable markup
/// ([`spine_encrypted`]). A file this can't read is left for the engine to
/// judge.
pub fn refuse_drm(path: &Path) -> Result<()> {
    let drm = open(path)
        .and_then(|mut zip| {
            if encrypted(&mut zip)? {
                return Ok(true);
            }
            let (package_path, package) = package(&mut zip)?;
            Ok(spine_encrypted(&mut zip, &package_path, &package))
        })
        .unwrap_or(false);
    ensure!(!drm, DrmProtected);
    Ok(())
}

/// Opens an EPUB archive, refusing ones with an unreasonable number of entries.
/// Buffered: the central directory is many tiny reads, each a syscall (and a
/// FUSE round trip on the Kindle) unbuffered. A seek drops the buffer, so
/// each entry read refills it.
pub(super) fn open(path: &Path) -> Result<ZipArchive<BufReader<source::Reader>>> {
    open_reader(source::open(path)?)
}

pub(crate) fn open_reader<R: Read + Seek>(reader: R) -> Result<ZipArchive<BufReader<R>>> {
    let zip = ZipArchive::new(BufReader::with_capacity(BUFFER, reader))?;
    ensure!(zip.len() <= 50_000, "too many EPUB entries");
    Ok(zip)
}

/// The package document (OPF): its path in the archive and its parsed XML.
pub(super) fn package<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Result<(String, Node)> {
    let container = xml(&entry(zip, "META-INF/container.xml", XML_LIMIT)?)?;
    let rootfiles = container.find("rootfiles").context("EPUB has no rootfiles")?;
    let rootfile = rootfiles
        .all("rootfile")
        .find(|n| n.attr("media-type") == "application/oebps-package+xml")
        .or_else(|| rootfiles.find("rootfile"))
        .context("EPUB has no package")?;
    let package_path = resolve("", rootfile.attr("full-path"))?;
    let package = xml(&entry(zip, &package_path, XML_LIMIT)?)?;
    Ok((package_path, package))
}

/// The order crengine assigns fragment numbers, including non-linear items
/// and skipping unresolved references. An overlay may span several items.
#[cfg(feature = "audio")]
pub(crate) fn overlay_spine<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Result<(HashMap<String, usize>, Vec<String>)> {
    let (base, package) = package(zip)?;
    let mut items = package.find("manifest").context("missing manifest")?.items_by_id();
    // crengine only adds manifest entries with both fields to its id table.
    items.retain(|id, item| !id.is_empty() && !item.attr("href").is_empty());
    let spine = package.find("spine").context("missing spine")?;
    let mut chapters = HashMap::new();
    let mut overlays = Vec::new();
    let mut seen = HashSet::new();
    for (index, item) in spine.all("itemref").filter_map(|r| items.get(r.attr("idref"))).enumerate() {
        let path = resolve(&base, item.attr("href"))?;
        chapters.entry(path).or_insert(index);
        let id = item.attr("media-overlay").trim();
        if !id.is_empty() {
            let path = resolve(&base, items.get(id).context("missing media overlay")?.attr("href"))?;
            if seen.insert(path.clone()) {
                overlays.push(path);
            }
        }
    }
    Ok((chapters, overlays))
}

/// Spine item archive paths in crengine fragment order (0, 1, 2, …), matching
/// [`overlay_spine`]'s numbering.
#[cfg(feature = "audio")]
pub fn spine_hrefs<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Result<Vec<String>> {
    let (base, package) = package(zip)?;
    let mut items = package.find("manifest").context("missing manifest")?.items_by_id();
    items.retain(|id, item| !id.is_empty() && !item.attr("href").is_empty());
    let spine = package.find("spine").context("missing spine")?;
    let mut hrefs = Vec::new();
    for item in spine.all("itemref").filter_map(|r| items.get(r.attr("idref"))) {
        hrefs.push(resolve(&base, item.attr("href"))?);
    }
    Ok(hrefs)
}

/// Opens the EPUB at `path` and returns its spine item archive paths in
/// crengine fragment order.
#[cfg(feature = "audio")]
pub fn spine_hrefs_at(path: &Path) -> Result<Vec<String>> {
    let mut zip = open_reader(source::open(path)?)?;
    spine_hrefs(&mut zip)
}

/// Reads package metadata from an EPUB archive without filling an empty title
/// from the filename. Callers reading a temporary `.part` file fill the title
/// from the final filename after renaming.
pub fn read_metadata(path: &Path) -> Result<Metadata> {
    read_metadata_from_reader(source::open(path)?)
}

/// Reads package metadata from an already-opened seekable EPUB reader.
pub fn read_metadata_from_reader<R: Read + Seek>(reader: R) -> Result<Metadata> {
    let mut zip = open_reader(reader)?;
    let (package_path, package) = package(&mut zip)?;
    let mut result = Metadata { synopsis: Some(false), version: Metadata::VERSION, ..Metadata::default() };
    let mut cover_id = "";
    if let Some(meta) = package.find("metadata") {
        let identifier = package.attr("unique-identifier");
        if !identifier.is_empty() {
            result.identifier = text(meta.all("identifier").find(|n| n.attr("id") == identifier));
        }
        result.title = text(meta.find("title"));
        result.title_sort = title_sort(meta);
        result.authors =
            meta.all("creator").map(|n| text(Some(n))).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        result.language = text(meta.find("language"));
        result.synopsis = Some(meta.all("description").any(|n| has_text(&n.text)));
        (result.series, result.series_index) = series(meta);
        result.author_sort = author_sort(meta);
        result.creators = creators(meta);
        for subject in meta.all("subject") {
            super::push_subject(&mut result.subjects, &subject.text);
        }
        cover_id = meta.all("meta").find(|n| n.attr("name") == "cover").map_or("", |n| n.attr("content"));
    }
    let mut candidates = Vec::new();
    if let Some(manifest) = package.find("manifest") {
        for item in manifest.all("item").filter(|n| n.attr("properties").split_whitespace().any(|s| s == "cover-image"))
        {
            candidates.push((item.attr("href"), false));
        }
        if !cover_id.is_empty()
            && let Some(item) = manifest.all("item").find(|n| n.attr("id") == cover_id)
        {
            candidates.push((item.attr("href"), !item.attr("media-type").starts_with("image/")));
        }
    }
    if let Some(guide) = package.find("guide") {
        for item in guide.all("reference").filter(|n| n.attr("type").split_whitespace().any(|s| s == "cover")) {
            candidates.push((item.attr("href"), true));
        }
    }
    // Kobo's DRM scrambles entries while leaving the OPF readable, and
    // `META-INF/encryption.xml` doesn't reliably name it. Both checks run
    // before the cover and length work, which an encrypted book would waste.
    // A storage error fails the read: opening relies on the answer kept here.
    let mut drm_protected = match encrypted(&mut zip) {
        Err(e) if failed_read(&e) => return Err(e),
        found => found.unwrap_or(false),
    };
    if !drm_protected {
        let (mut tried, mut pages) = (HashSet::new(), 0);
        for (href, page) in candidates {
            let Ok(mut cover) = resolve(&package_path, href) else { continue };
            if !tried.insert(cover.clone()) {
                continue;
            }
            if page {
                // Some EPUB 2 guides link directly to the image.
                let is_image = cover.rsplit('.').next().is_some_and(|ext| {
                    ["jpg", "jpeg", "png", "webp", "gif", "svg"].iter().any(|x| ext.eq_ignore_ascii_case(x))
                });
                if !is_image {
                    if pages == COVER_PAGES {
                        break;
                    }
                    pages += 1;
                    let Some(image) = cover_page(&mut zip, &cover) else { continue };
                    cover = image;
                }
            }
            if zip.by_name(&cover).is_ok() {
                result.cover = Some(cover);
                break;
            }
        }
        let (length, spine_drm) = spine_length(&mut zip, &package_path, &package, LENGTH_LIMIT);
        result.length = length;
        drm_protected = spine_drm;
    }
    result.drm_protected = drm_protected;
    // The rest of the book is read: only the overlays are looked for again.
    #[cfg(feature = "audio")]
    if let Err(e) = readaloud(&mut zip, &package, &mut result) {
        log::warn!("looking for a readaloud: {e:#}");
    }
    if let Some(spine) = package.find("spine") {
        let dir = spine.attr("page-progression-direction").trim();
        result.page_progression = if dir.eq_ignore_ascii_case("rtl") {
            Some(super::PageProgression::Rtl)
        } else if dir.eq_ignore_ascii_case("ltr") {
            Some(super::PageProgression::Ltr)
        } else {
            None
        };
    }
    Ok(result)
}

/// Bumped when [`readaloud`] learns something: the library looks again at EPUBs
/// an older one saw.
#[cfg(feature = "audio")]
pub const READALOUD_VERSION: u32 = 2;

/// Records the package's Media Overlays: whether any manifest item has one,
/// whether such a book's cover (`result.cover`) is near square, and the
/// narration time from the book's `media:duration`, or else the sum of the
/// ones that refine single overlays. A cover that couldn't be read is an
/// error, and leaves `result.audio_version` behind, so the book is looked at
/// again; a damaged one just isn't square.
#[cfg(feature = "audio")]
fn readaloud<R: Read + Seek>(zip: &mut ZipArchive<R>, package: &Node, result: &mut Metadata) -> Result<()> {
    result.has_readaloud = package
        .find("manifest")
        .is_some_and(|m| m.all("item").any(|item| !item.attr("media-overlay").trim().is_empty()));
    let durations = |refined: bool| {
        package
            .find("metadata")
            .into_iter()
            .flat_map(|m| m.all("meta"))
            .filter(move |n| {
                n.attr("property").trim() == "media:duration" && n.attr("refines").trim().is_empty() != refined
            })
            .filter_map(|n| clock_ms(&n.text))
    };
    let total = durations(false).next().or_else(|| durations(true).try_fold(0u64, u64::checked_add));
    result.audio_duration_secs =
        total.and_then(|ms| u32::try_from(ms.checked_add(500)? / 1000).ok()).filter(|&secs| secs > 0);
    result.square_cover = false;
    if result.has_readaloud
        && let Some(name) = result.cover.as_deref()
    {
        match entry(zip, name, IMAGE_LIMIT) {
            Ok(bytes) => result.square_cover = super::covers::square_art(name, &bytes),
            Err(e) if failed_read(&e) => return Err(e),
            Err(e) => log::warn!("readaloud cover not read: {e:#}"),
        }
    }
    result.audio_version = READALOUD_VERSION;
    Ok(())
}

/// Whether the storage failed, rather than the archive: damage shows as
/// these kinds, or as no I/O error at all.
fn failed_read(error: &anyhow::Error) -> bool {
    use std::io::ErrorKind::{InvalidData, InvalidInput, UnexpectedEof};
    error
        .chain()
        .filter_map(|e| e.downcast_ref::<std::io::Error>())
        .any(|e| !matches!(e.kind(), InvalidData | InvalidInput | UnexpectedEof))
}

/// Whether `book` is an EPUB read before overlays were looked for.
#[cfg(feature = "audio")]
pub fn readaloud_outdated(book: &Book) -> bool {
    book.available
        && !book.metadata_pending
        && !book.drm_protected
        && book.error.is_none()
        && book.metadata.audio_version < READALOUD_VERSION
        && book.format() == Some(BookFormat::Epub)
}

/// [`readaloud`] alone, for a book whose other metadata is already read: the
/// package, and a readaloud's cover picture, are all it reads. Gives
/// `metadata` with what was found. A failed read is an error, to be tried
/// again; a broken package has no overlays.
#[cfg(feature = "audio")]
pub fn look_for_readaloud<R: Read + Seek>(reader: R, metadata: &Metadata) -> Result<Metadata> {
    let mut result = metadata.clone();
    let read = open_reader(reader).and_then(|mut zip| {
        let (_, package) = package(&mut zip)?;
        readaloud(&mut zip, &package, &mut result)
    });
    if let Err(e) = read {
        if e.chain().any(|e| e.is::<std::io::Error>()) {
            return Err(e);
        }
        result.audio_version = READALOUD_VERSION;
    }
    Ok(result)
}

/// A SMIL clock value in milliseconds: `h:mm:ss.f`, `mm:ss.f`, or a count
/// with `h`, `min`, `s` (the default) or `ms`. None when it isn't one, or is
/// too large to count.
#[cfg(feature = "audio")]
pub fn clock_ms(value: &str) -> Option<u64> {
    /// `number` of units of `scale` milliseconds each.
    fn scaled(number: &str, scale: u64) -> Option<u64> {
        let (whole_part, fraction) = number.split_once('.').map_or((number, None), |(w, f)| (w, Some(f)));
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(whole_part) || fraction.is_some_and(|f| !digits(f)) {
            return None;
        }
        // Finer than a millionth of a unit changes no millisecond.
        let fraction = fraction.map_or("", |f| &f[..f.len().min(6)]);
        let parts = fraction.parse::<u64>().unwrap_or(0) * scale / 10u64.pow(fraction.len() as u32);
        whole_part.parse::<u64>().ok()?.checked_mul(scale)?.checked_add(parts)
    }
    let value = value.trim();
    let mut fields = value.rsplit(':');
    let last = fields.next()?;
    let Some(minutes) = fields.next() else {
        for (unit, scale) in [("ms", 1), ("min", 60_000), ("h", 3_600_000), ("s", 1000), ("", 1000)] {
            if let Some(number) = last.strip_suffix(unit) {
                return scaled(number.trim_end(), scale);
            }
        }
        return None;
    };
    let hours = fields.next();
    if fields.next().is_some() || last.split('.').next()?.len() != 2 || minutes.contains('.') {
        return None;
    }
    let seconds = scaled(last, 1000).filter(|&ms| ms < 60_000)?;
    let minutes = scaled(minutes, 60_000).filter(|&ms| ms < 3_600_000)?;
    let hours = match hours {
        Some(h) if !h.contains('.') => scaled(h, 3_600_000)?,
        Some(_) => return None,
        None => 0,
    };
    hours.checked_add(minutes + seconds)
}

/// Decompressed spine bytes read when counting a book's length.
pub const LENGTH_LIMIT: u64 = 64 * 1024 * 1024;

/// Fills `sample` with up to its length of the opening bytes of `file` and
/// returns how many were read, or None when the entry is empty or the read
/// fails (counted like an unreadable item). The caller keeps reading from
/// where this stopped.
fn read_sample(file: &mut impl Read, sample: &mut [u8]) -> Option<usize> {
    let mut filled = 0;
    while filled < sample.len() {
        match file.read(&mut sample[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(_) => return None,
        }
    }
    (filled > 0).then_some(filled)
}

/// Whether `bytes` are the start of readable text: UTF-16 with a BOM that
/// decodes, or else 8-bit text (UTF-8, or the Latin-1 and other legacy
/// encodings old EPUBs still use) without the control characters XML
/// forbids. Ciphertext (Kobo's DRM) is random bytes, so a sample of it all
/// but always holds one: 29 of the 256 byte values are such controls.
/// Decoding the 8-bit sample as UTF-8 instead would refuse Latin-1 books,
/// which crengine reads.
fn looks_like_xhtml(bytes: &[u8]) -> bool {
    let control = |c: u32| c < 0x20 && !matches!(c, 0x09 | 0x0A | 0x0C | 0x0D);
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16_text(rest, true).is_some_and(|t| !t.chars().any(|c| control(c as u32))),
        [0xFE, 0xFF, rest @ ..] => utf16_text(rest, false).is_some_and(|t| !t.chars().any(|c| control(c as u32))),
        _ => !bytes.iter().any(|&b| control(b.into())),
    }
}

/// The text of a UTF-16 sample, or None when it isn't valid UTF-16. A high
/// surrogate as the last unit may be a character cut by the sample's end.
fn utf16_text(bytes: &[u8], little_endian: bool) -> Option<String> {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| if little_endian { u16::from_le_bytes(*b) } else { u16::from_be_bytes(*b) })
        .collect();
    if let Ok(text) = String::from_utf16(&units) {
        return Some(text);
    }
    match units.last() {
        Some(&last) if (0xD800..=0xDBFF).contains(&last) => String::from_utf16(&units[..units.len() - 1]).ok(),
        _ => None,
    }
}

/// The book's length in text characters: every HTML spine item streamed
/// through [`TextCounter`], reading at most `limit` decompressed bytes in
/// all. Best effort: a missing, corrupt or non-HTML item counts 0. The
/// second value says an item's opening bytes aren't readable text: Kobo's
/// DRM, whose ciphertext follows, so the count stops there.
fn spine_length<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    package_path: &str,
    package: &Node,
    limit: u64,
) -> (u32, bool) {
    let (Some(manifest), Some(spine)) = (package.find("manifest"), package.find("spine")) else { return (0, false) };
    let mut remaining = limit;
    let mut total = 0u64;
    let mut buffer = vec![0; 32 * 1024];
    let items = manifest.items_by_id();
    for itemref in spine.all("itemref") {
        let Some(item) = items.get(itemref.attr("idref")) else { continue };
        if !item.attr("media-type").contains("html") {
            continue;
        }
        let Ok(name) = resolve(package_path, item.attr("href")) else { continue };
        let Ok(mut file) = zip.by_name(&name) else { continue };
        if file.size() == 0 {
            continue;
        }
        let mut sample = [0u8; DRM_SAMPLE];
        let cap = sample.len().min(remaining as usize);
        let Some(filled) = read_sample(&mut file, &mut sample[..cap]) else { continue };
        if !looks_like_xhtml(&sample[..filled]) {
            return (total.min(u32::MAX as u64) as u32, true);
        }
        remaining -= filled as u64;
        let mut counter = TextCounter::default();
        sample[..filled].iter().for_each(|&b| counter.feed(b));
        let mut file = file.take(remaining);
        let ok = loop {
            match file.read(&mut buffer) {
                Ok(0) => break true,
                Ok(n) => {
                    remaining -= n as u64;
                    buffer[..n].iter().for_each(|&b| counter.feed(b));
                }
                Err(_) => break false,
            }
        };
        if ok {
            total += counter.finish();
        }
        if remaining == 0 {
            break;
        }
    }
    (total.min(u32::MAX as u64) as u32, false)
}

/// Whether one of the first [`REFUSE_ITEMS`] non-empty HTML spine items
/// doesn't start with readable text: Kobo's DRM scrambles the entries while
/// leaving the OPF readable, and `META-INF/encryption.xml` doesn't reliably
/// name them. For [`refuse_drm`], on every book open, so it samples a few
/// items rather than all: Kobo encrypts every chapter, and the metadata read
/// already checks them all.
fn spine_encrypted<R: Read + Seek>(zip: &mut ZipArchive<R>, package_path: &str, package: &Node) -> bool {
    let (Some(manifest), Some(spine)) = (package.find("manifest"), package.find("spine")) else { return false };
    let items = manifest.items_by_id();
    let mut checked = 0;
    for itemref in spine.all("itemref") {
        if checked == REFUSE_ITEMS {
            break;
        }
        let Some(item) = items.get(itemref.attr("idref")) else { continue };
        if !item.attr("media-type").contains("html") {
            continue;
        }
        let Ok(name) = resolve(package_path, item.attr("href")) else { continue };
        let Ok(mut file) = zip.by_name(&name) else { continue };
        if file.size() == 0 {
            continue;
        }
        checked += 1;
        let mut sample = [0u8; DRM_SAMPLE];
        if read_sample(&mut file, &mut sample).is_some_and(|filled| !looks_like_xhtml(&sample[..filled])) {
            return true;
        }
    }
    false
}

/// Counts the characters a reader sees in (X)HTML, one byte at a time so
/// chunk boundaries don't matter: UTF-8 characters outside tags, a run of
/// ASCII whitespace as one, an entity as one. Nothing inside `<head>`,
/// `<script>`, `<style>` or comments counts. Not a parser: unclosed or odd
/// markup only makes the count a little off.
#[derive(Default)]
struct TextCounter {
    count: u64,
    space: bool,
    state: Lex,
    /// The element whose content is skipped until its end tag.
    skip: Option<&'static [u8]>,
}

#[derive(Default)]
enum Lex {
    #[default]
    Text,
    /// After `&`: the name or number read so far, counted as text if no `;` ends it.
    Entity(u8),
    Tag(Tag),
    /// Inside `<!-- -->`, with the run of `-` just seen.
    Comment(u8),
}

#[derive(Default)]
struct Tag {
    name: [u8; 8],
    len: usize,
    /// The name is complete (or too long to be one we skip).
    named: bool,
    closing: bool,
    /// The last byte outside quotes that wasn't whitespace was `/`.
    slash: bool,
    quote: Option<u8>,
}

const SKIPPED: [&[u8]; 3] = [b"head", b"script", b"style"];
/// Longer than any entity name in practice; a bare `&` stops being one here.
const ENTITY_MAX: u8 = 16;

impl TextCounter {
    fn feed(&mut self, b: u8) {
        match &mut self.state {
            Lex::Text => self.text(b),
            Lex::Entity(len) => {
                if b == b';' {
                    self.state = Lex::Text;
                } else if (b.is_ascii_alphanumeric() || b == b'#') && *len < ENTITY_MAX {
                    *len += 1;
                } else {
                    // A bare `&` (AT&T): what followed it was text.
                    self.count += *len as u64;
                    self.state = Lex::Text;
                    self.text(b);
                }
            }
            Lex::Comment(dashes) => {
                if b == b'>' && *dashes >= 2 {
                    self.state = Lex::Text;
                } else {
                    *dashes = if b == b'-' { *dashes + 1 } else { 0 };
                }
            }
            Lex::Tag(tag) => {
                // Script and style hold code, not attributes: a quote there
                // isn't one, and a `<` starts over (`if (a<b)` … `</script>`).
                let raw = matches!(self.skip, Some(name) if name != b"head");
                if let Some(quote) = tag.quote {
                    if b == quote {
                        tag.quote = None;
                    }
                } else if b == b'>' {
                    let tag = std::mem::take(tag);
                    self.state = Lex::Text;
                    self.end_tag(tag);
                } else if b == b'<' && raw {
                    *tag = Tag::default();
                } else if !tag.named && tag.len == 0 && b == b'/' && !tag.closing {
                    tag.closing = true;
                } else if !tag.named && (b.is_ascii_alphanumeric() || b == b'!' || b == b'-') {
                    if tag.len == tag.name.len() {
                        tag.named = true;
                        tag.len = 0;
                    } else {
                        tag.name[tag.len] = b.to_ascii_lowercase();
                        tag.len += 1;
                        if &tag.name[..tag.len] == b"!--" {
                            self.state = Lex::Comment(0);
                        }
                    }
                } else {
                    tag.named = true;
                    if !b.is_ascii_whitespace() {
                        tag.slash = b == b'/';
                    }
                    if (b == b'"' || b == b'\'') && !raw {
                        tag.quote = Some(b);
                    }
                }
            }
        }
    }

    fn text(&mut self, b: u8) {
        if b == b'<' {
            self.state = Lex::Tag(Tag::default());
        } else if self.skip.is_some() {
        } else if b.is_ascii_whitespace() {
            if !self.space {
                self.count += 1;
                self.space = true;
            }
        } else {
            self.space = false;
            // UTF-8 continuation bytes belong to a character already counted.
            if b & 0xC0 != 0x80 {
                self.count += 1;
            }
            if b == b'&' {
                self.state = Lex::Entity(0);
            }
        }
    }

    fn end_tag(&mut self, tag: Tag) {
        let name = &tag.name[..tag.len];
        match self.skip {
            Some(skip) if tag.closing && name == skip => self.skip = None,
            None if !tag.closing && !tag.slash => self.skip = SKIPPED.into_iter().find(|s| *s == name),
            _ => {}
        }
    }

    fn finish(self) -> u64 {
        self.count + if let Lex::Entity(len) = self.state { len as u64 } else { 0 }
    }
}

/// EPUB 3 `<meta refines="#id" property="…">` text for an element's id.
fn refinement(meta: &Node, id: &str, property: &str) -> String {
    let id = id.trim();
    if id.is_empty() {
        return String::new();
    }
    text(
        meta.all("meta")
            .find(|n| n.attr("refines").trim().strip_prefix('#') == Some(id) && n.attr("property").trim() == property),
    )
}

/// Series name and number: calibre's metas, else the first EPUB 3 collection
/// whose `collection-type` is `series` (case-insensitive) or absent with a
/// `group-position` (a `set` is no reading order).
fn series(meta: &Node) -> (String, String) {
    let calibre = |name| {
        meta.all("meta").find(|n| n.attr("name") == name).map_or_else(String::new, |n| squash(n.attr("content")))
    };
    let name = calibre("calibre:series");
    if !name.is_empty() {
        return (name, calibre("calibre:series_index"));
    }
    meta.all("meta")
        .filter(|n| n.attr("property").trim() == "belongs-to-collection")
        .filter_map(|n| {
            let name = text(Some(n));
            if name.is_empty() {
                return None;
            }
            let id = n.attr("id");
            let kind = refinement(meta, id, "collection-type");
            let position = refinement(meta, id, "group-position");
            (kind.eq_ignore_ascii_case("series") || (kind.is_empty() && !position.is_empty()))
                .then_some((name, position))
        })
        .next()
        .unwrap_or_default()
}

/// The first title's `file-as` name, else calibre's `calibre:title_sort`.
fn title_sort(meta: &Node) -> String {
    let file_as = meta.find("title").map(|title| file_as(meta, title)).unwrap_or_default();
    if !file_as.is_empty() {
        return file_as;
    }
    meta.all("meta")
        .find(|n| n.attr("name") == "calibre:title_sort")
        .map_or_else(String::new, |n| squash(n.attr("content")))
}

/// The first creator's sort name, whatever its role.
fn author_sort(meta: &Node) -> String {
    let Some(creator) = meta.all("creator").find(|n| !text(Some(n)).is_empty()) else { return String::new() };
    file_as(meta, creator)
}

/// A title's or creator's EPUB 2 `opf:file-as` attribute or EPUB 3 `file-as` refinement.
fn file_as(meta: &Node, element: &Node) -> String {
    let attribute = squash(element.attr("file-as"));
    if attribute.is_empty() { refinement(meta, element.attr("id"), "file-as") } else { attribute }
}

/// The creators whose role (EPUB 2 `opf:role` or an EPUB 3 `role`
/// refinement) is absent or `aut`, each with its own sort name.
fn creators(meta: &Node) -> Vec<super::Creator> {
    meta.all("creator")
        .filter_map(|n| {
            let name = text(Some(n));
            let mut role = squash(n.attr("role"));
            if role.is_empty() {
                role = refinement(meta, n.attr("id"), "role");
            }
            (!name.is_empty() && (role.is_empty() || role.eq_ignore_ascii_case("aut")))
                .then(|| super::Creator { name, sort: file_as(meta, n) })
        })
        .collect()
}

/// Whether a description shows any text once its markup is left out.
fn has_text(description: &str) -> bool {
    let mut tag = false;
    description.chars().any(|c| {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ => return !tag && c.is_alphanumeric(),
        }
        false
    })
}

/// Extracts a normalized ISBN-10 or ISBN-13 from a `dc:identifier` value,
/// rejecting UUIDs, URLs, and arbitrary tool IDs.
fn extract_isbn(scheme: &str, raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains("://") {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("urn:uuid:") || lower.starts_with("uuid:") {
        return None;
    }
    let stripped = if lower.starts_with("urn:isbn:") {
        trimmed[9..].trim()
    } else if lower.starts_with("isbn:") {
        trimmed[5..].trim()
    } else {
        trimmed
    };
    if stripped.is_empty() {
        return None;
    }
    let compact: Vec<char> = stripped.chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    if compact.iter().any(|c| !c.is_ascii_alphanumeric()) {
        return None;
    }
    let is_isbn13 = compact.len() == 13
        && compact.iter().all(|c| c.is_ascii_digit())
        && (compact.starts_with(&['9', '7', '8']) || compact.starts_with(&['9', '7', '9']));
    let is_isbn10 = compact.len() == 10
        && compact[..9].iter().all(|c| c.is_ascii_digit())
        && (compact[9].is_ascii_digit() || compact[9].eq_ignore_ascii_case(&'x'));
    let scheme_isbn = scheme.eq_ignore_ascii_case("isbn") && matches!(compact.len(), 10 | 13);
    if !is_isbn13 && !is_isbn10 && !scheme_isbn {
        return None;
    }
    let mut out = stripped.to_owned();
    if is_isbn10 && out.ends_with('x') {
        out.pop();
        out.push('X');
    }
    Some(out)
}

/// Reads additional bibliographic metadata (publisher, publication date, ISBN,
/// translators, synopsis) from an EPUB package on demand.
pub fn extra_metadata(path: &Path) -> Result<super::ExtraMetadata> {
    extra_metadata_from_reader(source::open(path)?)
}

/// Reads [`super::ExtraMetadata`] from an already-opened seekable EPUB reader.
pub fn extra_metadata_from_reader<R: Read + Seek>(reader: R) -> Result<super::ExtraMetadata> {
    let mut zip = open_reader(reader)?;
    let (_, package) = package(&mut zip)?;
    let mut out = super::ExtraMetadata::default();
    let Some(meta) = package.find("metadata") else {
        return Ok(out);
    };
    out.publisher = meta.all("publisher").map(|n| text(Some(n))).find(|s| !s.is_empty());
    let mut fallback_date = None;
    for node in meta.all("date") {
        let value = text(Some(node));
        if value.is_empty() {
            continue;
        }
        let event = node.attr("event").trim();
        if event.eq_ignore_ascii_case("publication") {
            out.published = Some(value);
            break;
        }
        if event.is_empty() && out.published.is_none() {
            out.published = Some(value);
        } else if fallback_date.is_none() {
            fallback_date = Some(value);
        }
    }
    if out.published.is_none() {
        out.published = fallback_date;
    }
    for node in meta.all("identifier") {
        let scheme = node.attr("scheme").trim();
        if let Some(isbn) = extract_isbn(scheme, &text(Some(node))) {
            out.isbn = Some(isbn);
            break;
        }
    }
    for node in meta.all("contributor").chain(meta.all("creator")) {
        let mut role = squash(node.attr("role"));
        if role.is_empty() {
            role = refinement(meta, node.attr("id"), "role");
        }
        if role.eq_ignore_ascii_case("trl") {
            let name = text(Some(node));
            if !name.is_empty() && !out.translators.iter().any(|t| t.eq_ignore_ascii_case(&name)) {
                out.translators.push(name);
            }
        }
    }
    out.synopsis = meta.all("description").find(|n| has_text(&n.text)).map(|n| n.text.trim().to_owned());
    Ok(out)
}

/// The book's description (synopsis) as written in the package: usually
/// HTML, sometimes plain text with blank lines between paragraphs. `None`
/// when it has no text.
pub fn synopsis(path: &Path) -> Result<Option<String>> {
    let mut zip = open(path)?;
    let (_, package) = package(&mut zip)?;
    Ok(package
        .find("metadata")
        .and_then(|meta| meta.all("description").find(|n| has_text(&n.text)))
        .map(|n| n.text.trim().to_owned()))
}

pub fn read(path: &Path) -> Result<Metadata> {
    let mut result = read_metadata(path)?;
    if result.title.is_empty() {
        result.title = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    }
    Ok(result)
}

/// How much markup an SVG cover may stand for once usvg copies in what each
/// `<use>` points to (64 per element plus its text and attributes): no more
/// than the parse limits allow without one. Nested uses multiply, so a 1 KB
/// file could otherwise build a tree of hundreds of megabytes.
const SVG_EXPANDED_LIMIT: u64 = XML_LIMIT + 64 * XML_NODES as u64;
/// Longer `<use>` chains than any real cover has; this also ends cycles.
const SVG_USE_DEPTH: usize = 8;

/// Self-contained vector covers only. Resource references and filters fall back
/// rather than reading external files or allocating large intermediate surfaces.
pub fn validate_svg(bytes: &[u8]) -> Result<()> {
    fn index<'a>(node: &'a Node, ids: &mut HashMap<&'a str, Vec<&'a Node>>) {
        if let Some(id) = node.attrs.get("id") {
            ids.entry(id.as_str()).or_default().push(node);
        }
        for child in &node.children {
            index(child, ids);
        }
    }
    /// Adds the markup `node` stands for, `<use>` targets copied in, to
    /// `total`; `None` once it passes the limit. A repeated id counts every
    /// element that has it.
    fn expand(node: &Node, ids: &HashMap<&str, Vec<&Node>>, depth: usize, total: &mut u64) -> Option<()> {
        *total += 64 + node.text.len() as u64 + node.attrs.iter().map(|(k, v)| (k.len() + v.len()) as u64).sum::<u64>();
        if *total > SVG_EXPANDED_LIMIT {
            return None;
        }
        for child in &node.children {
            expand(child, ids, depth, total)?;
        }
        if node.name == "use"
            && let Some(targets) = node.attrs.get("href").and_then(|h| ids.get(h.trim_start_matches('#')))
        {
            if depth == SVG_USE_DEPTH {
                return None;
            }
            for target in targets {
                expand(target, ids, depth + 1, total)?;
            }
        }
        Some(())
    }
    fn validate(node: &Node) -> Result<()> {
        ensure!(
            !matches!(node.name.as_str(), "image" | "filter" | "foreignObject" | "text"),
            "unsupported SVG resource"
        );
        for (key, value) in &node.attrs {
            if key == "href" {
                ensure!(value.starts_with('#'), "external SVG resource");
            }
        }
        for child in &node.children {
            validate(child)?;
        }
        Ok(())
    }
    let root = xml(bytes)?;
    validate(&root)?;
    let mut ids = HashMap::new();
    index(&root, &mut ids);
    ensure!(expand(&root, &ids, 0, &mut 0).is_some(), "SVG cover expands too far");
    Ok(())
}

#[cfg(any(test, feature = "test-support"))]
pub mod tests {
    use super::*;
    use std::io::Write;
    pub fn fixture(path: &Path, opf: &str, extra: &[(&str, &[u8])]) -> Result<()> {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path)?);
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in [
            ("META-INF/container.xml", br#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.as_slice()),
            ("OPS/book.opf", opf.as_bytes()),
        ].into_iter().chain(extra.iter().copied()) {
            zip.start_file(name, options)?;
            zip.write_all(data)?;
        }
        zip.finish()?;
        Ok(())
    }

    #[test]
    fn length_counts_visible_text() {
        let length = |html: &str| {
            let mut counter = TextCounter::default();
            html.bytes().for_each(|b| counter.feed(b));
            counter.finish()
        };
        for (html, expected) in [
            ("<p class=\"a\">Hello</p>", 5),
            ("<html><head><title>Title</title></head><body><p>ab</p></body></html>", 2),
            ("<SCRIPT>if (a<b) x = \"</p>\";</SCRIPT>ab<style>p { color: red }</style>", 2),
            ("<!-- a > b -- c -->ab", 2),
            ("<script src=\"x.js\"/>ab<head/>cd<style/>ef", 6),
            ("<header>ab</header>", 2),
            ("<p title=\"a>b\">c</p>", 1),
            ("AT&T &amp; b&#233; &", 11),
            ("a  \n\t b</p>\n  <p> c", 5),
            ("é世😀", 3),
        ] {
            assert_eq!(length(html), expected, "{html}");
        }
    }

    #[test]
    fn length_sums_html_spine_items_within_the_byte_limit() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-length-{}.epub", std::process::id()));
        let one = b"<html><body><p>Hello</p></body></html>";
        fixture(
            &path,
            r#"<package><manifest><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/><item id="gone" href="gone.xhtml" media-type="application/xhtml+xml"/><item id="pic" href="pic.png" media-type="image/png"/><item id="two" href="text/two.html" media-type="text/html"/></manifest><spine><itemref idref="one"/><itemref idref="gone"/><itemref idref="pic"/><itemref idref="none"/><itemref idref="two"/></spine></package>"#,
            &[("OPS/one.xhtml", one), ("OPS/pic.png", b"png bytes"), ("OPS/text/two.html", b"<html>abcdef</html>")],
        )?;
        assert_eq!(read(&path)?.length, 11);
        let mut zip = open(&path)?;
        let (package_path, package) = package(&mut zip)?;
        // The limit cuts the second item's opening tag and three letters of
        // its text; the count stops there and the cut isn't taken for DRM.
        assert_eq!(
            spine_length(&mut zip, &package_path, &package, one.len() as u64 + "<html>abc".len() as u64),
            (8, false)
        );
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn epub2_and_3_metadata_and_cover_paths() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-metadata-{}.epub", std::process::id()));
        fixture(
            &path,
            r#"<package><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Граф &amp; 世界</dc:title><dc:creator>One</dc:creator><dc:creator>Two</dc:creator><dc:language>ru</dc:language><meta name="cover" content="old"/></metadata><manifest><item id="old" href="old.png" media-type="image/png"/><item href="../images/a%20b.png" properties="nav cover-image"/></manifest></package>"#,
            &[("images/a b.png", b"png"), ("OPS/old.png", b"old")],
        )?;
        let m = read(&path)?;
        assert_eq!(m.title, "Граф & 世界");
        assert_eq!(m.authors, "One, Two");
        assert_eq!(m.cover.as_deref(), Some("images/a b.png"));
        fixture(
            &path,
            r#"<package><metadata><meta name="cover" content="old"/></metadata><manifest><item id="old" href="old.png" media-type="image/png"/></manifest></package>"#,
            &[("OPS/old.png", b"old")],
        )?;
        assert_eq!(read(&path)?.cover.as_deref(), Some("OPS/old.png"));
        fixture(
            &path,
            r#"<package><guide><reference type="cover" href="cover.xhtml"/></guide></package>"#,
            &[("OPS/cover.xhtml", br#"<!DOCTYPE html PUBLIC 'example' 'https://example.invalid/test.dtd'><html><body><img src="../cover.png"/></body></html>"#), ("cover.png", b"png")],
        )?;
        assert_eq!(read(&path)?.cover.as_deref(), Some("cover.png"));
        // A page is parsed once however often it's listed, and only the
        // first few pages are.
        let page =
            |img: bool| format!("<html><body>{}</body></html>", if img { r#"<img src="../cover.png"/>"# } else { "" });
        let (blank, cover) = (page(false), page(true));
        for (refs, found) in [("aaabc", true), ("abcd", false)] {
            let guide: String =
                refs.chars().map(|c| format!(r#"<reference type="cover" href="{c}.xhtml"/>"#)).collect();
            fixture(
                &path,
                &format!(r#"<package><guide>{guide}<reference type="cover" href="z.xhtml"/></guide></package>"#),
                &[
                    ("OPS/a.xhtml", blank.as_bytes()),
                    ("OPS/b.xhtml", blank.as_bytes()),
                    ("OPS/c.xhtml", blank.as_bytes()),
                    ("OPS/d.xhtml", blank.as_bytes()),
                    ("OPS/z.xhtml", cover.as_bytes()),
                    ("cover.png", b"png"),
                ],
            )?;
            assert_eq!(read(&path)?.cover.is_some(), found, "{refs}");
        }
        fixture(&path, "<package/>", &[])?;
        assert_eq!(read(&path)?.title, path.file_stem().unwrap().to_string_lossy());
        fixture(&path, "<package>", &[])?;
        assert!(read(&path).is_err());
        std::fs::write(&path, b"not an EPUB")?;
        assert!(read(&path).is_err());
        std::fs::remove_file(path)?;
        Ok(())
    }
    #[test]
    fn series_and_author_sort_names() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-series-{}.epub", std::process::id()));
        let read_opf = |metadata: &str| -> Result<Metadata> {
            fixture(
                &path,
                &format!(
                    r#"<package><metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">{title}{metadata}</metadata></package>"#,
                    title = if metadata.contains("<dc:title") { "" } else { "<dc:title>T</dc:title>" },
                ),
                &[],
            )?;
            read(&path)
        };
        let fields = |m: Metadata| (m.series, m.series_index, m.author_sort);
        // calibre, with EPUB 2's file-as attribute on the first creator.
        let m = read_opf(
            r#"<dc:creator opf:file-as="Sanderson, Brandon">Brandon Sanderson</dc:creator><dc:creator opf:file-as="Other">Other</dc:creator><meta name="calibre:series" content="Mistborn"/><meta name="calibre:series_index" content="3.0"/>"#,
        )?;
        assert_eq!(fields(m), ("Mistborn".into(), "3.0".into(), "Sanderson, Brandon".into()));
        // EPUB 3 refinements: a set is skipped, the series is found by its id,
        // and file-as refines the creator.
        let m = read_opf(
            r##"<dc:creator id="a">Ryan Cahill</dc:creator><meta refines="#a" property="file-as">Cahill, Ryan</meta><meta property="belongs-to-collection" id="set">Modern Library 100</meta><meta refines="#set" property="collection-type">set</meta><meta property="belongs-to-collection" id="c">The Bound and the Broken</meta><meta refines="#c" property="collection-type">series</meta><meta refines="#c" property="group-position">1.5</meta>"##,
        )?;
        assert_eq!(fields(m), ("The Bound and the Broken".into(), "1.5".into(), "Cahill, Ryan".into()));
        // A set (even with a group-position) and an untyped collection without
        // a group-position are ignored; no number leaves just the name.
        let m = read_opf(
            r##"<meta property="belongs-to-collection" id="set">Modern Library 100</meta><meta refines="#set" property="collection-type">set</meta><meta refines="#set" property="group-position">42</meta>"##,
        )?;
        assert_eq!(fields(m), Default::default());
        let m = read_opf(r#"<meta property="belongs-to-collection" id="u">Anthology</meta>"#)?;
        assert_eq!(fields(m), Default::default());
        // Case-insensitive `Series` collection-type, absent collection-type
        // with a non-empty group-position, and whitespace around refines/id/property.
        let m = read_opf(
            r##"<meta property="belongs-to-collection" id="s">Stormlight</meta><meta refines="#s" property="collection-type">Series</meta><meta refines="#s" property="group-position">4</meta>"##,
        )?;
        assert_eq!(fields(m), ("Stormlight".into(), "4".into(), String::new()));
        let m = read_opf(
            r##"<meta property="belongs-to-collection" id="v">First Law</meta><meta refines="#v" property="group-position">2</meta>"##,
        )?;
        assert_eq!(fields(m), ("First Law".into(), "2".into(), String::new()));
        let m = read_opf(
            r##"<dc:creator id=" a ">Ursula K. Le Guin</dc:creator><meta refines=" #a " property=" file-as ">Le Guin, Ursula K.</meta><meta property=" belongs-to-collection " id=" c ">Earthsea</meta><meta refines=" #c " property=" collection-type "> Series </meta><meta refines=" #c " property=" group-position "> 1 </meta>"##,
        )?;
        assert_eq!(fields(m), ("Earthsea".into(), "1".into(), "Le Guin, Ursula K.".into()));
        let m = read_opf(r#"<meta name="calibre:series" content="Dune"/>"#)?;
        assert_eq!((m.series.as_str(), m.series_index.as_str()), ("Dune", ""));
        // Title sort names: the EPUB 3 refinement or EPUB 2 attribute on the
        // first title, before calibre's meta; none leaves it empty.
        let calibre = r#"<meta name="calibre:title_sort" content=" Hobbit,  The "/>"#;
        for (metadata, expected) in [
            (
                format!(
                    r##"<dc:title id="t">The Hobbit</dc:title><meta refines="#t" property="file-as">Hobbit, The (refined)</meta>{calibre}"##
                ),
                "Hobbit, The (refined)",
            ),
            (
                format!(r#"<dc:title opf:file-as="Hobbit, The (attribute)">The Hobbit</dc:title>{calibre}"#),
                "Hobbit, The (attribute)",
            ),
            (calibre.to_owned(), "Hobbit, The"),
            (String::new(), ""),
        ] {
            assert_eq!(read_opf(&metadata)?.title_sort, expected, "{metadata}");
        }
        std::fs::remove_file(path)?;
        Ok(())
    }
    #[test]
    fn creators_by_role_and_capped_subjects() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-creators-{}.epub", std::process::id()));
        let subjects: String = (0..20).map(|i| format!("<dc:subject> Tag  {i} </dc:subject>")).collect();
        let long = "x".repeat(100);
        fixture(
            &path,
            &format!(
                r##"<package><metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf"><dc:creator opf:role="aut" opf:file-as="Pratchett, Terry">Terry Pratchett</dc:creator><dc:creator opf:role="ill">Josh Kirby</dc:creator><dc:creator id="b">Neil Gaiman</dc:creator><meta refines="#b" property="file-as">Gaiman, Neil</meta><meta refines="#b" property="role" scheme="marc:relators">aut</meta><dc:creator id="t">Ann Translator</dc:creator><meta refines="#t" property="role" scheme="marc:relators">trl</meta><dc:creator>No Role</dc:creator><dc:subject>{long}</dc:subject><dc:subject> </dc:subject>{subjects}</metadata></package>"##
            ),
            &[],
        )?;
        let m = read(&path)?;
        let creator = |name: &str, sort: &str| crate::library::Creator { name: name.into(), sort: sort.into() };
        assert_eq!(
            m.creators,
            [
                creator("Terry Pratchett", "Pratchett, Terry"),
                creator("Neil Gaiman", "Gaiman, Neil"),
                creator("No Role", "")
            ]
        );
        // Display and sort fields keep every creator, as before.
        assert_eq!(m.authors, "Terry Pratchett, Josh Kirby, Neil Gaiman, Ann Translator, No Role");
        assert_eq!(m.author_sort, "Pratchett, Terry");
        assert_eq!(m.subjects.len(), crate::library::MAX_SUBJECTS);
        assert_eq!(m.subjects[0], "x".repeat(crate::library::MAX_SUBJECT_CHARS));
        assert_eq!(m.subjects[1..4], ["Tag 0", "Tag 1", "Tag 2"]);
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn drm_epubs_are_refused_but_font_obfuscation_is_not() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-drm-{}.epub", std::process::id()));
        let encryption = |algorithms: &[&str]| {
            let data: String = algorithms
                .iter()
                .map(|a| format!(r#"<enc:EncryptedData><enc:EncryptionMethod Algorithm="{a}"/><enc:CipherData><enc:CipherReference URI="OPS/x"/></enc:CipherData></enc:EncryptedData>"#))
                .collect();
            format!(
                r#"<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#">{data}</encryption>"#
            )
        };
        let fonts = encryption(&FONT_OBFUSCATION);
        let adept = encryption(&[FONT_OBFUSCATION[0], "http://www.w3.org/2001/04/xmlenc#aes128-cbc"]);
        for (xml, drm) in [(None, false), (Some(&fonts), false), (Some(&adept), true)] {
            let extra: Vec<(&str, &[u8])> = xml.iter().map(|x| ("META-INF/encryption.xml", x.as_bytes())).collect();
            fixture(&path, "<package/>", &extra)?;
            let result = refuse_drm(&path);
            assert_eq!(result.is_err(), drm, "{xml:?}");
            if let Err(e) = result {
                assert_eq!(format!("{e:#}"), DRM_MESSAGE);
                assert_eq!(crate::document::Refused::of(&e), Some(crate::document::Refused::Drm));
            }
        }
        // Kobo's DRM: no `encryption.xml`, the OPF is readable and the
        // entries are scrambled. `refuse_drm` is the safety net for those.
        let package = r#"<package><manifest><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="one"/></spine></package>"#;
        fixture(&path, package, &[("OPS/one.xhtml", &[0x9f, 0x2b, 0x00, 0xff, 0xc3, 0x28])])?;
        let result = refuse_drm(&path);
        assert_eq!(format!("{:#}", result.unwrap_err()), DRM_MESSAGE);
        fixture(&path, package, &[("OPS/one.xhtml", b"<html>ok</html>")])?;
        assert!(refuse_drm(&path).is_ok(), "readable entries are not refused");
        std::fs::remove_file(path)?;
        Ok(())
    }

    /// Kobo's DRM has no reliable `encryption.xml`: the OPF stays readable
    /// and the entries are scrambled. The opening bytes of each spine item
    /// decide, and the first scrambled item stops the length count.
    #[test]
    fn kobo_style_drm_flags_metadata_and_stops_the_length() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-kobo-drm-{}.epub", std::process::id()));
        let package = r#"<package><manifest>
            <item id="one" href="one.xhtml" media-type="application/xhtml+xml"/>
            <item id="two" href="two.xhtml" media-type="application/xhtml+xml"/>
            <item id="three" href="three.xhtml" media-type="application/xhtml+xml"/>
        </manifest><spine><itemref idref="one"/><itemref idref="two"/><itemref idref="three"/></spine></package>"#;
        let ciphertext: &[u8] = &[0x9f, 0x2b, 0x00, 0xff, 0xc3, 0x28, 0x81, 0x7f];
        // `encryption.xml` flags the book without reading any spine item.
        let enc = r#"<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#"><enc:EncryptedData><enc:EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/></enc:EncryptedData></encryption>"#;
        fixture(
            &path,
            package,
            &[("OPS/one.xhtml", b"<html>Hello</html>"), ("META-INF/encryption.xml", enc.as_bytes())],
        )?;
        let meta = read_metadata(&path)?;
        assert!(meta.drm_protected);
        assert_eq!(meta.length, 0, "an encrypted book's length is not counted");
        // A readable first item, then ciphertext: the count stops there.
        fixture(
            &path,
            package,
            &[
                ("OPS/one.xhtml", b"<html>Hello</html>"),
                ("OPS/two.xhtml", ciphertext),
                ("OPS/three.xhtml", b"<html>World</html>"),
            ],
        )?;
        let meta = read_metadata(&path)?;
        assert!(meta.drm_protected);
        assert_eq!(meta.length, 5, "the count stops at the ciphertext, before 'World'");
        // Readable opening bytes pass: UTF-8 with a BOM, a multi-byte
        // character cut by byte 512, UTF-16 with a BOM, and Latin-1.
        let bom = b"\xEF\xBB\xBF<html>Hello</html>".to_vec();
        let mut straddle = b"<html>".to_vec();
        straddle.extend(vec![b'a'; DRM_SAMPLE - 6 - 2]);
        straddle.extend_from_slice("€".as_bytes());
        straddle.extend_from_slice(b"</html>");
        let mut utf16 = vec![0xFF, 0xFE];
        utf16.extend("<html>Hello</html>".encode_utf16().flat_map(u16::to_le_bytes));
        let mut utf16_be = vec![0xFE, 0xFF];
        utf16_be.extend("<html>Hello</html>".encode_utf16().flat_map(u16::to_be_bytes));
        let latin1: &[u8] = b"<?xml version=\"1.0\" encoding=\"iso-8859-1\"?><html>Caf\xE9</html>";
        for bytes in [bom.as_slice(), straddle.as_slice(), utf16.as_slice(), utf16_be.as_slice(), latin1] {
            fixture(&path, package, &[("OPS/one.xhtml", bytes)])?;
            let meta = read_metadata(&path)?;
            assert!(!meta.drm_protected, "{bytes:?}");
        }
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn rooted_package_and_cover_paths_resolve() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-rooted-{}.epub", std::process::id()));
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path)?);
        let options = zip::write::SimpleFileOptions::default();
        for (name, data) in [
            (
                "META-INF/container.xml",
                r#"<container><rootfiles><rootfile full-path="/OEBPS/content.opf"/></rootfiles></container>"#,
            ),
            (
                "OEBPS/content.opf",
                r#"<package><metadata><meta name="cover" content="c"/></metadata><manifest><item id="c" href="/OEBPS/images/cover.png" media-type="image/png"/></manifest></package>"#,
            ),
            ("OEBPS/images/cover.png", "png"),
        ] {
            zip.start_file(name, options)?;
            zip.write_all(data.as_bytes())?;
        }
        zip.finish()?;
        assert_eq!(read(&path)?.cover.as_deref(), Some("OEBPS/images/cover.png"));
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn bounded_xml_and_local_paths() -> Result<()> {
        assert!(resolve("OPS/book.opf", "../../no.png").is_err());
        assert!(resolve("OPS/book.opf", "https://example.com/a.png").is_err());
        assert!(resolve("", "%2fetc/passwd").is_err());
        assert!(resolve("OPS/book.opf", "//example.com/a.png").is_err());
        assert_eq!(resolve("OPS/book.opf", "/images/cover.jpg")?, "images/cover.jpg");
        assert_eq!(resolve("", "/OEBPS/content.opf")?, "OEBPS/content.opf");
        assert_eq!(resolve("OPS/book.opf", "../a%20b.png#fragment")?, "a b.png");
        assert!(xml(b"<!DOCTYPE package [<!ENTITY x 'boom'>]><package/>").is_err());
        assert!(xml(b"<!DOCTYPE html PUBLIC 'example' 'https://example.invalid/test.dtd'><html/>").is_ok());
        assert!(xml("<a>".repeat(70).as_bytes()).is_err());
        // A text field holds its nested text once, not once per element.
        let title = xml(b"<title><span><b>Deep</b> title</span></title>")?;
        assert_eq!((title.text.as_str(), title.children[0].text.as_str()), ("Deep title", ""));
        // A symbol reused many times passes; nested `<use>` multiplies and is
        // refused before usvg builds the copies.
        let svg =
            |body: &str| format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">{body}</svg>"#);
        let reuse = svg(&format!(
            r##"<defs><rect id="r" width="1" height="1"/></defs>{}"##,
            r##"<use href="#r"/>"##.repeat(200)
        ));
        assert!(validate_svg(reuse.as_bytes()).is_ok());
        let mut bomb = String::from(r#"<defs><rect id="l0" width="1" height="1"/>"#);
        for level in 1..6 {
            let uses = format!(r##"<use xlink:href="#l{}"/>"##, level - 1).repeat(40);
            bomb += &format!(r#"<g id="l{level}">{uses}</g>"#);
        }
        bomb += r##"</defs><use href="#l5"/>"##;
        assert!(validate_svg(svg(&bomb).as_bytes()).is_err());
        let cycle = svg(r##"<g id="a"><use href="#b"/></g><g id="b"><use href="#a"/></g>"##);
        assert!(validate_svg(cycle.as_bytes()).is_err());
        let mut data = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut data);
            zip.start_file("huge", zip::write::SimpleFileOptions::default())?;
            zip.write_all(&[0; 1025])?;
            zip.finish()?;
        }
        assert!(entry(&mut ZipArchive::new(data)?, "huge", 1024).is_err());
        Ok(())
    }
    #[test]
    fn synopses_from_escaped_html_xhtml_and_plain_text() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-synopsis-{}.epub", std::process::id()));
        let opf = |description: &str| {
            format!(
                r#"<package><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>T</dc:title>{description}</metadata></package>"#
            )
        };
        // Calibre and most stores escape the HTML.
        fixture(
            &path,
            &opf("<dc:description>&lt;p&gt;A &lt;i&gt;sweeping&lt;/i&gt; saga.&lt;/p&gt;</dc:description>"),
            &[],
        )?;
        assert_eq!(read(&path)?.synopsis, Some(true));
        assert_eq!(synopsis(&path)?.as_deref(), Some("<p>A <i>sweeping</i> saga.</p>"));
        // XHTML elements keep their text and paragraph breaks.
        fixture(
            &path,
            &opf(
                r#"<dc:description><div xmlns="http://www.w3.org/1999/xhtml"><p>One <i>two</i>.</p><p>Three<br/>four</p></div></dc:description>"#,
            ),
            &[],
        )?;
        assert_eq!(synopsis(&path)?.as_deref(), Some("One two.\n\nThree\nfour"));
        // An empty or markup-only description, or none, is no synopsis.
        for description in
            ["<dc:description>  </dc:description>", "<dc:description>&lt;p&gt; &lt;/p&gt;</dc:description>", ""]
        {
            fixture(&path, &opf(description), &[])?;
            assert_eq!(read(&path)?.synopsis, Some(false), "{description}");
            assert_eq!(synopsis(&path)?, None);
        }
        // The first description with text wins.
        fixture(&path, &opf("<dc:description/><dc:description>Plain.\n\nSecond.</dc:description>"), &[])?;
        assert_eq!(synopsis(&path)?.as_deref(), Some("Plain.\n\nSecond."));
        // A package without metadata has been read, not left unknown.
        fixture(&path, "<package/>", &[])?;
        assert_eq!(read(&path)?.synopsis, Some(false));
        std::fs::remove_file(path)?;
        Ok(())
    }
    #[cfg(feature = "audio")]
    #[test]
    fn media_overlays_and_their_duration_come_from_the_package() -> Result<()> {
        for (value, ms) in [
            ("1:02:03.5", Some(3_723_500)),
            ("100:00:00", Some(360_000_000)),
            ("02:03.0049", Some(123_004)),
            (" 1.5h ", Some(5_400_000)),
            ("2min", Some(120_000)),
            ("12.345s", Some(12_345)),
            ("250ms", Some(250)),
            ("7", Some(7_000)),
            ("1:60:00", None),
            ("00:60", None),
            ("1:2", None),
            ("1:00:00:00", None),
            ("-5s", None),
            ("1e9", None),
            ("NaN", None),
            (".5s", None),
            ("", None),
            ("999999999999999999h", None),
            ("99999999999999999999", None),
        ] {
            assert_eq!(clock_ms(value), ms, "{value:?}");
        }
        let path = std::env::temp_dir().join(format!("verso-overlays-{}.epub", std::process::id()));
        let duration =
            |refines: &str, value: &str| format!(r#"<meta property="media:duration"{refines}>{value}</meta>"#);
        let part = |value| duration(r##" refines="#a""##, value);
        let (plain, narrated) = (r#"<item id="a"/>"#, r#"<item id="a" media-overlay="s"/>"#);
        for (what, item, metas, expected) in [
            ("none", plain, String::new(), (false, None)),
            ("empty attribute", r#"<item media-overlay=" "/>"#, String::new(), (false, None)),
            ("the book's own", narrated, part("9s") + &duration("", "1:00") + &part("9s"), (true, Some(60))),
            ("summed", narrated, part("1.4s") + &part("bad") + &part("1.4s"), (true, Some(3))),
            ("the book's unreadable", narrated, duration("", "soon") + &part("5s"), (true, Some(5))),
            ("too long", narrated, duration("", "4294967296s"), (true, None)),
            ("sum overflows", narrated, part("5000000000000h").repeat(2), (true, None)),
        ] {
            fixture(
                &path,
                &format!("<package><metadata>{metas}</metadata><manifest>{item}</manifest></package>"),
                &[],
            )?;
            let m = read(&path)?;
            assert_eq!((m.has_readaloud, m.audio_duration_secs), expected, "{what}");
            assert_eq!(m.audio_version, READALOUD_VERSION);
        }
        std::fs::remove_file(path)?;
        Ok(())
    }

    /// A PNG of `width × height`.
    #[cfg(all(test, feature = "audio"))]
    fn art(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        let image = image::RgbImage::from_pixel(width, height, image::Rgb([200, 30, 40]));
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[cfg(all(test, feature = "audio"))]
    const NARRATED: &str = r#"<package><manifest><item media-overlay="s"/><item href="c.png" properties="cover-image"/></manifest></package>"#;

    /// A cloud book would be downloaded for its overlays, so it waits to be
    /// opened, and one that fails to read is left until the next run.
    #[cfg(feature = "audio")]
    #[test]
    fn the_scan_looks_only_at_local_linked_books_and_at_a_failing_one_once() -> Result<()> {
        use crate::library::{Book, Cover, source, worker::Worker};
        use std::sync::{Arc, Mutex};
        struct Provider(std::path::PathBuf, Arc<Mutex<Vec<String>>>);
        impl source::Opener for Provider {
            fn open(&self, path: &Path) -> std::io::Result<std::fs::File> {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                self.1.lock().unwrap().push(name.clone());
                if name == "failing.epub" {
                    return Err(std::io::ErrorKind::PermissionDenied.into());
                }
                std::fs::File::open(&self.0)
            }
            fn check(&self, _: &Path, _: &std::fs::File, _: u64, _: bool) -> std::io::Result<()> {
                Ok(())
            }
            fn is_local(&self, path: &Path) -> bool {
                !path.ends_with("cloud.epub")
            }
            fn stamp(&self, _: &Path) -> std::io::Result<crate::library::Stamp> {
                Ok(Default::default())
            }
        }
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("book.epub");
        fixture(&file, NARRATED, &[])?;
        let prefix = Path::new(source::ROOT).join("readaloud-scan-test");
        let asked = Arc::new(Mutex::new(Vec::new()));
        let _registered = source::register(prefix.clone(), Arc::new(Provider(file, asked.clone())))?;
        let store = crate::store::Store::at(dir.path().join("state"));
        let mut index = crate::library::LibraryIndex::default();
        for name in ["local.epub", "cloud.epub", "failing.epub"] {
            let mut book: Book =
                crate::library::intake::unread_book(&prefix.join("1-t").join(name), Default::default());
            (book.id, book.fingerprint, book.metadata_pending) = (name.into(), name.into(), false);
            // Nothing but the look opens them.
            book.cover = Cover::Unavailable("none".into());
            index.books.push(book);
        }
        store.save_library(&index)?;
        let worker = Worker::new(store, Vec::new(), crate::device::Waker::new(|| {}));
        let settle = |rescan: u64| {
            let started = std::time::Instant::now();
            while !worker.take_status().is_some_and(|status| !status.working && status.rescan >= rescan) {
                assert!(started.elapsed().as_secs() < 20, "worker timed out");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        settle(0);
        settle(worker.rescan());
        let mut asked = asked.lock().unwrap().clone();
        asked.sort();
        assert_eq!(asked, ["failing.epub", "local.epub"]);
        let looked: Vec<_> = worker.current().books.iter().map(|b| b.metadata.has_readaloud).collect();
        assert_eq!(looked, [true, false, false]);
        Ok(())
    }

    /// Fails every read that starts in the range.
    #[cfg(test)]
    struct Flaky(std::io::Cursor<Vec<u8>>, std::ops::Range<u64>);
    #[cfg(test)]
    impl std::io::Read for Flaky {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.1.contains(&self.0.position()) {
                return Err(std::io::Error::other("the card is gone"));
            }
            self.0.read(buf)
        }
    }
    #[cfg(test)]
    impl std::io::Seek for Flaky {
        fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
            self.0.seek(to)
        }
    }

    #[test]
    fn a_storage_error_in_the_drm_check_fails_the_metadata_read() -> Result<()> {
        use std::io::{Cursor, Write};
        // Longer than what is read with its header; not XML, so only the storage error counts.
        let encryption = vec![b' '; 200_000];
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let container = br#"<container><rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;
        for (name, data) in [
            ("META-INF/container.xml", &container[..]),
            ("book.opf", b"<package><metadata/></package>"),
            ("before", &[0; 1 << 20]),
            ("META-INF/encryption.xml", &encryption),
            ("after", &[0; 1 << 20]),
        ] {
            zip.start_file(name, stored)?;
            zip.write_all(data)?;
        }
        let bytes = zip.finish()?.into_inner();
        let start =
            zip::ZipArchive::new(Cursor::new(&bytes))?.by_name("META-INF/encryption.xml")?.data_start().unwrap();
        assert!(!read_metadata_from_reader(Cursor::new(bytes.clone()))?.drm_protected);
        let failing = Flaky(Cursor::new(bytes), start..start + encryption.len() as u64);
        assert!(read_metadata_from_reader(failing).is_err());
        Ok(())
    }

    #[cfg(feature = "audio")]
    #[test]
    fn a_cover_that_cant_be_read_is_looked_at_again_and_a_damaged_one_is_not_square() -> Result<()> {
        use std::io::Cursor;
        // Far from the parts read ahead with the package and the directory.
        let pad = vec![0; 1 << 20];
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let container = br#"<container><rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;
        let opf = NARRATED.replace("c.png", "c.svg");
        // Longer than what is read with its header.
        let cover = br#"<svg width="300" height="300"/>"#.repeat(20_000);
        for (name, data) in [
            ("META-INF/container.xml", &container[..]),
            ("book.opf", opf.as_bytes()),
            ("before", &pad),
            ("c.svg", &cover),
            ("after", &pad),
        ] {
            zip.start_file(name, stored)?;
            std::io::Write::write_all(&mut zip, data)?;
        }
        let bytes = zip.finish()?.into_inner();
        let data = |bytes: &[u8], name: &str| -> Result<std::ops::Range<u64>> {
            let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
            let entry = zip.by_name(name)?;
            let start = entry.data_start().unwrap();
            Ok(start..start + entry.compressed_size())
        };

        let flaky = || Flaky(Cursor::new(bytes.clone()), data(&bytes, "c.svg").unwrap());
        let read = read_metadata_from_reader(flaky())?;
        assert_eq!((read.has_readaloud, read.audio_version), (true, 0), "the rest of the book is read");
        assert!(look_for_readaloud(flaky(), &read).is_err());

        let dir = tempfile::tempdir()?;
        let path = dir.path().join("damaged.epub");
        fixture(&path, NARRATED, &[("OPS/c.png", &art(300, 300))])?;
        let mut damaged = std::fs::read(path)?;
        let at = data(&damaged, "OPS/c.png")?.start as usize;
        damaged[at] = 0xff;
        let read = read_metadata_from_reader(Cursor::new(damaged))?;
        assert_eq!((read.square_cover, read.audio_version), (false, READALOUD_VERSION));
        Ok(())
    }

    #[cfg(feature = "audio")]
    #[test]
    fn only_a_readaloud_with_near_square_art_has_square_thumbnails() -> Result<()> {
        use crate::gfx::ColorMode;
        use crate::library::{covers, worker::scan};
        let dir = tempfile::tempdir()?;
        let books = dir.path().join("books");
        std::fs::create_dir_all(&books)?;
        let plain = NARRATED.replace(r#" media-overlay="s""#, "");
        let cases = [
            ("square", NARRATED, art(300, 300), true),
            ("near", NARRATED, art(340, 400), true),
            ("portrait", NARRATED, art(336, 400), false),
            ("ebook", plain.as_str(), art(300, 300), false),
        ];
        for (name, opf, cover, _) in &cases {
            fixture(&books.join(format!("{name}.epub")), opf, &[("OPS/c.png", cover)])?;
        }
        let store = crate::store::Store::at(dir.path().join("state")).with_color(ColorMode::Color32);
        let scanned = scan(&books, &Default::default(), false, &|| false, |_| {}).unwrap().index;
        for (name, _, _, square) in &cases {
            let book = scanned.books.iter().find(|b| b.path.ends_with(format!("{name}.epub"))).unwrap();
            let mut book = book.clone();
            assert_eq!(covers::square(&book), *square, "{name}");
            book.cover = covers::generate(&book, &store, &[], &covers::Listing::default(), false)?;
            let crate::library::Cover::Ready(key) = &book.cover else { panic!("{name}: no cover") };
            let size = covers::load(&store.cover_path(key), ColorMode::Color32)?.dimensions();
            assert_eq!(size, (288, if *square { 288 } else { 432 }), "{name}");
            // Readalouds of either shape get colors; other ebooks none.
            covers::refresh_seed(&mut book, &store, true);
            assert_eq!(book.cover_seed.is_some(), *name != "ebook", "{name}");
        }
        Ok(())
    }

    /// A library read before overlays were looked for gets them once, and
    /// keeps the rest of each record.
    #[cfg(feature = "audio")]
    #[test]
    fn epubs_already_in_the_library_are_looked_at_once() -> Result<()> {
        use crate::library::{covers, worker::Worker};
        let dir = tempfile::tempdir()?;
        let books = dir.path().join("books");
        std::fs::create_dir_all(&books)?;
        fixture(&books.join("a.epub"), NARRATED, &[("OPS/c.png", &art(300, 300))])?;
        let store = crate::store::Store::at(dir.path().join("state"));
        let scanned = || {
            let worker = Worker::new(store.clone(), vec![books.clone()], crate::device::Waker::new(|| {}));
            let started = std::time::Instant::now();
            while !worker.take_status().is_some_and(|status| !status.working) {
                assert!(started.elapsed().as_secs() < 20, "worker timed out");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            worker
        };
        let mut old = (*scanned().current()).clone();
        let metadata = &mut old.books[0].metadata;
        (metadata.has_readaloud, metadata.square_cover, metadata.audio_version) = (false, false, 0);
        metadata.title = "As it was".into();
        // With the portrait thumbnail of then.
        old.books[0].cover = covers::generate(&old.books[0], &store, &[], &covers::Listing::default(), false)?;
        store.save_library(&old)?;
        let worker = scanned();
        let looked = worker.current().books[0].metadata.clone();
        assert_eq!(
            (looked.has_readaloud, looked.audio_version, looked.title.as_str()),
            (true, READALOUD_VERSION, "As it was")
        );
        // Its cover is made again, square, without another scan.
        let started = std::time::Instant::now();
        loop {
            let index = store.library_to_edit()?;
            let square = covers::key(&index.books[0], store.color_mode(), false);
            if index.books[0].cover == crate::library::Cover::Ready(square) {
                break;
            }
            assert!(started.elapsed().as_secs() < 20, "cover not made again");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        drop(worker);
        Ok(())
    }

    #[test]
    fn spine_page_progression_direction() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-page-prog-{}.epub", std::process::id()));
        for (spine, expected) in [
            (r#"<spine page-progression-direction="rtl"/>"#, Some(super::super::PageProgression::Rtl)),
            (r#"<spine page-progression-direction="ltr"/>"#, Some(super::super::PageProgression::Ltr)),
            (r#"<spine page-progression-direction=" RTL "/>"#, Some(super::super::PageProgression::Rtl)),
            (r#"<spine page-progression-direction=" Ltr "/>"#, Some(super::super::PageProgression::Ltr)),
            (r#"<spine page-progression-direction="default"/>"#, None),
            (r#"<spine/>"#, None),
        ] {
            let opf = format!(r#"<package><metadata/><manifest/>{spine}</package>"#);
            fixture(&path, &opf, &[])?;
            assert_eq!(read(&path)?.page_progression, expected, "{spine}");
        }
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn extra_metadata_reads_publisher_date_isbn_translators_and_synopsis() -> Result<()> {
        let path = std::env::temp_dir().join(format!("verso-extra-meta-{}.epub", std::process::id()));
        let opf = r##"<package xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
            <metadata>
                <dc:identifier id="uid">urn:uuid:12345678-1234-1234-1234-1234567890ab</dc:identifier>
                <dc:identifier opf:scheme="ISBN">urn:isbn:978-0-06-092987-9</dc:identifier>
                <dc:publisher>Harper Perennial</dc:publisher>
                <dc:date opf:event="modification">2026-01-01</dc:date>
                <dc:date opf:event="publication">1927-11-15</dc:date>
                <dc:contributor opf:role="trl">José Lima</dc:contributor>
                <dc:creator id="t2">Ana Costa</dc:creator>
                <meta refines="#t2" property="role">trl</meta>
                <dc:contributor opf:role="ill">Ignore Me</dc:contributor>
                <dc:description>&lt;p&gt;A bridge in Peru.&lt;/p&gt;</dc:description>
            </metadata>
            <manifest/>
            <spine/>
        </package>"##;
        fixture(&path, opf, &[])?;
        let extra = extra_metadata(&path)?;
        assert_eq!(extra.publisher.as_deref(), Some("Harper Perennial"));
        assert_eq!(extra.published.as_deref(), Some("1927-11-15"));
        assert_eq!(extra.isbn.as_deref(), Some("978-0-06-092987-9"));
        assert_eq!(extra.translators, ["José Lima", "Ana Costa"]);
        assert_eq!(extra.synopsis.as_deref(), Some("<p>A bridge in Peru.</p>"));

        // ISBN extraction edge cases.
        assert_eq!(extract_isbn("", "0-06-092987-x").as_deref(), Some("0-06-092987-X"));
        assert_eq!(extract_isbn("", "9780060929879").as_deref(), Some("9780060929879"));
        assert_eq!(extract_isbn("", "urn:uuid:12345678-1234-1234-1234-1234567890ab"), None);
        assert_eq!(extract_isbn("calibre", "12345"), None);
        assert_eq!(extract_isbn("", "https://example.com/9780060929879"), None);
        std::fs::remove_file(path)?;
        Ok(())
    }
}
