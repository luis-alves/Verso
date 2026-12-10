//! Unit and local-server integration tests for OPDS 1.2 parsing, URL
//! resolution, Basic Auth, OpenSearch, and streaming book downloads.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::OpdsError;
use super::client::{Timeouts, basic_auth_header, build_search_url, download_book, resolve_url};
use super::feed::{SearchLink, parse_feed, parse_opensearch_template};
use super::worker::OpdsWorker;
use crate::net::tests::{Reply, Server};
use crate::platform::Waker;
use crate::platform::wifi::Link;
use crate::platform::wifi::tests::FakeRadio;
use crate::store::OpdsCatalog;

/// Representative Calibre-Web root OPDS 1.2 feed (matching `books.kaza.pt/opds`).
const CALIBRE_WEB_ROOT_XML: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:dcterms="http://purl.org/dc/terms/">
  <id>urn:calibre-web:opds:root</id>
  <title>Kaza Books</title>
  <updated>2026-12-01T12:00:00Z</updated>
  <link href="/opds" rel="start" type="application/atom+xml;profile=opds-catalog;kind=navigation"/>
  <link href="/opds/osd" rel="search" type="application/opensearchdescription+xml"/>
  <link href="/opds/search" rel="search" type="application/atom+xml"/>
  <entry>
    <title>New Books</title>
    <id>calibre-web:new</id>
    <content type="text">Recently added books</content>
    <link href="/opds/new" type="application/atom+xml;profile=opds-catalog;kind=acquisition"/>
  </entry>
  <entry>
    <title>Shelves</title>
    <id>calibre-web:shelfindex</id>
    <summary>Browse public and private shelves</summary>
    <link href="shelfindex" rel="subsection" type="application/atom+xml;profile=opds-catalog;kind=navigation"/>
  </entry>
</feed>"#;

/// Representative Calibre-Web acquisition feed with pagination and multiple formats.
const CALIBRE_WEB_NEW_XML: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <id>urn:calibre-web:opds:new</id>
  <title>New Books</title>
  <link href="/opds/new?offset=20" rel="next" type="application/atom+xml;profile=opds-catalog;kind=acquisition"/>
  <entry>
    <title>Dune: Messiah / Part 1</title>
    <id>urn:uuid:1111</id>
    <author><name>Frank Herbert</name></author>
    <summary type="html">&lt;p&gt;The &lt;b&gt;second&lt;/b&gt; novel in the Dune series.&lt;/p&gt;</summary>
    <link href="/opds/download/42/pdf/" rel="http://opds-spec.org/acquisition" type="application/pdf" length="2400000"/>
    <link href="/opds/download/42/epub/" rel="http://opds-spec.org/acquisition" type="application/epub+zip" length="820000"/>
    <link href="/opds/cover/42" rel="http://opds-spec.org/image/thumbnail" type="image/jpeg"/>
  </entry>
  <entry>
    <title>Kindle Manual</title>
    <id>urn:uuid:2222</id>
    <author><name>Jane Doe</name></author>
    <author><name>John Smith</name></author>
    <link href="/opds/download/99/pdf/" rel="http://opds-spec.org/acquisition/open-access" type="application/pdf"/>
  </entry>
</feed>"#;

const OPENSEARCH_XML: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<OpenSearchDescription xmlns="http://a9.com/-/spec/opensearch/1.1/">
  <ShortName>Kaza Books</ShortName>
  <Url type="application/atom+xml" template="/opds/search/{searchTerms}"/>
</OpenSearchDescription>"#;

fn test_catalog(url: String) -> OpdsCatalog {
    OpdsCatalog { name: "Kaza Books".into(), url, username: Some("luis".into()), password: Some("s3cr3t".into()) }
}

fn short_timeouts() -> Timeouts {
    Timeouts {
        connect: Duration::from_millis(500),
        feed: Duration::from_secs(2),
        download_idle: Duration::from_secs(2),
    }
}

#[test]
fn parses_navigation_and_acquisition_feeds_and_prioritizes_epub() {
    let root = parse_feed(CALIBRE_WEB_ROOT_XML, "https://books.kaza.pt/opds").unwrap();
    assert_eq!(root.title, "Kaza Books");
    assert_eq!(root.search_link, Some(SearchLink::OpenSearchDescription("https://books.kaza.pt/opds/osd".into())));
    assert_eq!(root.entries.len(), 2);
    assert_eq!(root.entries[0].title, "New Books");
    assert_eq!(root.entries[0].summary.as_deref(), Some("Recently added books"));
    assert_eq!(root.entries[0].navigation_url.as_deref(), Some("https://books.kaza.pt/opds/new"));
    assert_eq!(root.entries[1].navigation_url.as_deref(), Some("https://books.kaza.pt/shelfindex"));

    let new_books = parse_feed(CALIBRE_WEB_NEW_XML, "https://books.kaza.pt/opds/new").unwrap();
    assert_eq!(new_books.next_url.as_deref(), Some("https://books.kaza.pt/opds/new?offset=20"));
    assert_eq!(new_books.entries.len(), 2);

    let dune = &new_books.entries[0];
    assert_eq!(dune.summary.as_deref(), Some("The second novel in the Dune series."));
    let best = dune.best_acquisition().expect("EPUB acquisition");
    assert_eq!(best.mime_type, "application/epub+zip");
    assert_eq!(best.href, "https://books.kaza.pt/opds/download/42/epub/");
    assert_eq!(best.format_label(), Some("EPUB"));
    assert_eq!(dune.filename(best), "Dune Messiah Part 1 - Frank Herbert.epub");

    let manual = &new_books.entries[1];
    let best_manual = manual.best_acquisition().expect("PDF fallback");
    assert_eq!(best_manual.format_label(), Some("PDF"));
    assert_eq!(manual.filename(best_manual), "Kindle Manual - Jane Doe, John Smith.pdf");
}

#[test]
fn resolves_relative_urls_and_opensearch_templates() {
    assert_eq!(resolve_url("https://books.kaza.pt/opds", "/opds/new").unwrap(), "https://books.kaza.pt/opds/new");
    assert_eq!(
        resolve_url("https://books.kaza.pt/opds/", "new/page2").unwrap(),
        "https://books.kaza.pt/opds/new/page2"
    );
    assert_eq!(
        resolve_url("https://books.kaza.pt/opds/shelf/1", "../new?offset=10").unwrap(),
        "https://books.kaza.pt/opds/new?offset=10"
    );
    assert_eq!(
        resolve_url("https://books.kaza.pt/opds/new?offset=10", "?offset=20").unwrap(),
        "https://books.kaza.pt/opds/new?offset=20"
    );
    assert_eq!(
        resolve_url("https://books.kaza.pt/opds", "https://cdn.example/book.epub").unwrap(),
        "https://cdn.example/book.epub"
    );

    let tmpl = parse_opensearch_template(OPENSEARCH_XML, "https://books.kaza.pt/opds/osd").unwrap();
    assert_eq!(tmpl.as_deref(), Some("https://books.kaza.pt/opds/search/{searchTerms}"));
    let url = build_search_url(tmpl.as_deref(), None, "https://books.kaza.pt/opds", "dune messiah & co").unwrap();
    assert_eq!(url, "https://books.kaza.pt/opds/search/dune%20messiah%20%26%20co");
}

#[test]
fn sends_basic_auth_across_same_host_redirect_and_downloads_atomically() {
    let epub_bytes = b"PK\x03\x04fake-epub-book-bytes".to_vec();
    let expected_auth = basic_auth_header(&test_catalog("http://example".into())).unwrap();
    let auth_check = expected_auth.clone();
    let book_data = epub_bytes.clone();

    let server = Server::answering(move |req| {
        if req.authorization != auth_check {
            return Reply::Status(401);
        }
        match req.path.as_str() {
            "/opds" => Reply::Redirect("/opds/".into()),
            "/opds/" => Reply::Ok(CALIBRE_WEB_ROOT_XML.to_vec()),
            "/opds/osd" => Reply::Ok(OPENSEARCH_XML.to_vec()),
            "/opds/search/dune" => Reply::Ok(CALIBRE_WEB_NEW_XML.to_vec()),
            "/opds/download/42/epub/" => Reply::Ok(book_data.clone()),
            _ => Reply::Status(404),
        }
    });

    let catalog = test_catalog(server.url("/opds"));
    let mut worker = OpdsWorker::for_test(
        None,
        Duration::from_millis(500),
        Box::new(|| Ok(Link::Connected)),
        short_timeouts(),
        None,
        Waker::new(|| {}),
    );

    // Fetch root through a redirect — Basic Auth must survive same-host redirects.
    let id = worker.fetch_feed(catalog.clone(), catalog.url.clone());
    let started = Instant::now();
    let reply = loop {
        if let Some(reply) = worker.take_feed_reply() {
            break reply;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "root fetch timed out");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(reply.id, id);
    let root = reply.result.expect("root feed");
    assert_eq!(root.title, "Kaza Books");

    // Search resolves OpenSearch description and fetches results.
    let search_id = worker.search(catalog.clone(), root.search_link.clone(), "dune".into());
    let started = Instant::now();
    let reply = loop {
        if let Some(reply) = worker.take_feed_reply() {
            break reply;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "search timed out");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(reply.id, search_id);
    let results = reply.result.expect("search feed");
    let dune = &results.entries[0];
    let acq = dune.best_acquisition().unwrap();

    // Download book into a temporary folder and verify atomic rename + cleanup.
    let dir = tempfile::tempdir().unwrap();
    let filename = dune.filename(acq);
    assert!(worker.download(
        catalog.clone(),
        dune.id.clone(),
        dune.title.clone(),
        acq.href.clone(),
        dir.path().to_path_buf(),
        filename.clone(),
    ));
    let started = Instant::now();
    let notice = loop {
        let mut notices = worker.take_notices();
        if let Some(n) = notices.pop() {
            break n;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "download timed out");
        std::thread::sleep(Duration::from_millis(10));
    };
    let saved = notice.result.expect("download succeeded");
    assert_eq!(saved, dir.path().join(&filename));
    assert_eq!(std::fs::read(&saved).unwrap(), epub_bytes);
    assert!(!dir.path().join(format!(".{filename}.part")).exists());
    assert!(worker.snapshot().downloaded_files.contains(&filename));
}

#[test]
fn cancelled_or_failed_download_cleans_up_part_file() {
    let server = Server::start(vec![("/book.epub", Reply::Ok(vec![b'a'; 200_000]))]);
    let dir = tempfile::tempdir().unwrap();
    let cancel = AtomicBool::new(true);
    let cat = OpdsCatalog { name: "Test".into(), url: server.url("/opds"), username: None, password: None };
    let res = download_book(
        &server.url("/book.epub"),
        &cat,
        dir.path(),
        "Test.epub",
        short_timeouts(),
        &cancel,
        &mut |_, _| {},
    );
    assert_eq!(res, Err(OpdsError::Cancelled));
    assert!(!dir.path().join("Test.epub").exists());
    assert!(!dir.path().join(".Test.epub.part").exists());
}

#[test]
fn worker_holds_automatic_wifi_before_fetching() {
    let server = Server::start(vec![("/opds", Reply::Ok(CALIBRE_WEB_ROOT_XML.to_vec()))]);
    let (radio, keeper) = FakeRadio::auto_keeper();
    let catalog = OpdsCatalog { name: "Test".into(), url: server.url("/opds"), username: None, password: None };
    let mut worker = OpdsWorker::for_test(
        Some(keeper.clone()),
        Duration::from_secs(2),
        Box::new(|| Ok(Link::Off)),
        short_timeouts(),
        None,
        Waker::new(|| {}),
    );
    worker.fetch_feed(catalog.clone(), catalog.url.clone());
    let started = Instant::now();
    let reply = loop {
        if let Some(reply) = worker.take_feed_reply() {
            break reply;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "auto-wifi fetch timed out");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(reply.result.is_ok());
    assert!(radio.calls().iter().any(|c| c == "wifi true"));
    // Dropping the worker must not block or panic.
    let _ = Ordering::Relaxed;
}
