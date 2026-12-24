//! Unit and local-HTTP tests for the Morning Brief backend module.

use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use super::cache;
use super::client::{self, BriefError};
use super::model::{
    BriefIndex, BriefItem, BriefSection, CachedBrief, ReadState, RefreshReply, Severity, format_iso_short,
    resolve_article_url, validate_item_id,
};
use super::{article_book_id, is_article_id, normalize_base_url};

fn spawn_http_server(responses: Vec<(String, &'static str, &'static str, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for (expected_prefix, status, content_type, body) in responses {
            let Ok((mut stream, _)) = listener.accept() else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(200)));
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            assert!(
                req.starts_with(&expected_prefix),
                "expected request starting with {expected_prefix:?}, got {req:?}"
            );
            // If POST headers arrived without body yet, drain the small body.
            if req.starts_with("POST ") && req.ends_with("\r\n\r\n") {
                let _ = stream.read(&mut buf);
            }
            let header = format!(
                "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });
    format!("http://{addr}")
}

#[test]
fn normalize_base_url_handles_variants() {
    assert_eq!(normalize_base_url("http://brief.local"), Some("http://brief.local".into()));
    assert_eq!(normalize_base_url("  http://brief.local/  "), Some("http://brief.local".into()));
    assert_eq!(normalize_base_url("http://brief.local/brief.json"), Some("http://brief.local".into()));
    assert_eq!(normalize_base_url("http://192.168.1.100:8080/"), Some("http://192.168.1.100:8080".into()));
    assert_eq!(normalize_base_url(""), None);
    assert_eq!(normalize_base_url("brief.local"), None);
    assert_eq!(normalize_base_url("http://"), None);
}

#[test]
fn validate_id_and_resolve_url_reject_traversal() {
    assert!(validate_item_id("secu-4664bbacdfcd"));
    assert!(validate_item_id("tech_01.md"));
    assert!(!validate_item_id(""));
    assert!(!validate_item_id(".."));
    assert!(!validate_item_id("../etc/passwd"));
    assert!(!validate_item_id("a/b"));

    assert_eq!(
        resolve_article_url("http://brief.local/", "/articles/secu-1.md"),
        Some("http://brief.local/articles/secu-1.md".into())
    );
    assert_eq!(resolve_article_url("http://brief.local", "/articles/../secret.md"), None);
    assert_eq!(resolve_article_url("http://brief.local", "http://evil.example/a.md"), None);
    assert_eq!(resolve_article_url("http://brief.local", "//evil.example/a.md"), None);
}

#[test]
fn article_id_prefix_distinguishes_brief_articles() {
    let id = article_book_id("secu-123");
    assert!(is_article_id(&id));
    assert!(!is_article_id("user-guide"));
    assert!(!is_article_id("0123456789abcdef"));
}

#[test]
fn parses_live_contract_json_and_unknown_severity() {
    let json = r#"{
        "generated_at": "2026-12-24T15:19:04Z",
        "sections": [
            {
                "id": "security",
                "title": "Security & Homelab",
                "items": [
                    {
                        "id": "secu-4664bbacdfcd",
                        "title": "Grafana Patches Critical SQL Expressions Flaw",
                        "source": "The Hacker News",
                        "published_at": "2026-12-23T15:43:25Z",
                        "severity": "critical",
                        "summary": "Short summary.",
                        "article_path": "/articles/secu-4664bbacdfcd.md"
                    },
                    {
                        "id": "secu-future",
                        "title": "Future Severity",
                        "source": "Test",
                        "published_at": "2026-12-23T15:00:00Z",
                        "severity": "unknown-level",
                        "summary": "",
                        "article_path": "/articles/secu-future.md"
                    }
                ]
            }
        ]
    }"#;
    let idx: BriefIndex = serde_json::from_str(json).unwrap();
    assert_eq!(idx.total_items(), 2);
    assert_eq!(idx.sections[0].items[0].severity, Some(Severity::Critical));
    assert_eq!(idx.sections[0].items[1].severity, None);
    assert_eq!(format_iso_short(&idx.generated_at), "24 Dec · 15:19");
}

#[test]
fn cache_roundtrip_and_pruning() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    let cached = CachedBrief {
        fetched_at: 1_700_000_000,
        base_url: "http://brief.local".into(),
        index: BriefIndex {
            generated_at: "2026-12-24T06:00:00Z".into(),
            sections: vec![BriefSection {
                id: "security".into(),
                title: "Security & Homelab".into(),
                items: vec![BriefItem {
                    id: "secu-1".into(),
                    title: "Item 1".into(),
                    source: "THN".into(),
                    published_at: "2026-12-24T05:00:00Z".into(),
                    severity: Some(Severity::High),
                    summary: "Summary".into(),
                    article_path: "/articles/secu-1.md".into(),
                }],
            }],
        },
    };
    cache::save_index(root, &cached).unwrap();
    assert_eq!(cache::load_index(root), Some(cached));

    let mut read = ReadState::default();
    assert!(read.mark_read("secu-1"));
    assert!(!read.mark_read("secu-1"));
    cache::save_read_state(root, &read).unwrap();
    assert!(cache::load_read_state(root).is_read("secu-1"));

    cache::save_article(root, "secu-1", b"# Item 1\n\nBody text.").unwrap();
    cache::save_article(root, "old-99", b"# Old\n\nOld text.").unwrap();
    assert!(cache::has_article(root, "secu-1"));
    assert!(cache::has_article(root, "old-99"));

    let keep: HashSet<&str> = ["secu-1"].into_iter().collect();
    cache::prune_articles(root, &keep);
    assert!(cache::has_article(root, "secu-1"));
    assert!(!cache::has_article(root, "old-99"));

    assert!(cache::save_article(root, "../escape", b"# Bad").is_err());
    cache::clear_cache(root).unwrap();
    assert!(cache::load_index(root).is_none());
}

#[test]
fn client_fetches_index_article_status_and_handles_503_404() {
    let base = spawn_http_server(vec![
        (
            "GET /brief.json ".into(),
            "200 OK",
            "application/json",
            br#"{"generated_at":"2026-12-24T06:00:00Z","sections":[]}"#.to_vec(),
        ),
        (
            "GET /articles/secu-1.md ".into(),
            "200 OK",
            "text/markdown; charset=utf-8",
            b"# Hello\n\nClean article.".to_vec(),
        ),
        ("GET /brief.json ".into(), "503 Service Unavailable", "application/json", b"{}".to_vec()),
        ("GET /articles/expired.md ".into(), "404 Not Found", "text/plain", b"not found".to_vec()),
        (
            "GET /status ".into(),
            "200 OK",
            "application/json",
            br#"{"generated_at":"2026-12-24T06:00:00Z","is_building":false,"section_counts":{"security":4,"tech":6}}"#
                .to_vec(),
        ),
        ("POST /refresh ".into(), "202 Accepted", "application/json", br#"{"status":"started"}"#.to_vec()),
    ]);

    let idx = client::fetch_index(&base).unwrap();
    assert_eq!(idx.generated_at, "2026-12-24T06:00:00Z");

    let md = client::fetch_article(&base, "/articles/secu-1.md").unwrap();
    assert!(md.starts_with(b"# Hello"));

    assert_eq!(client::fetch_index(&base), Err(BriefError::Building));
    assert_eq!(client::fetch_article(&base, "/articles/expired.md"), Err(BriefError::Expired));

    let st = client::fetch_status(&base).unwrap();
    assert_eq!(st.total_items(), 10);
    assert!(!st.is_building);

    assert_eq!(client::trigger_refresh(&base), Ok(RefreshReply::Started));
}

#[test]
fn demote_body_h1_keeps_title_and_code_blocks() {
    let input = "# Main Title\n\n*Meta*\n\n---\n\n# Body Heading\n\n```sh\n# shell comment\n```\n\n# Second Heading\n";
    let expected =
        "# Main Title\n\n*Meta*\n\n---\n\n## Body Heading\n\n```sh\n# shell comment\n```\n\n## Second Heading\n";
    assert_eq!(cache::demote_body_h1(input), expected);
}
