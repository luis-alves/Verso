use super::*;
use crate::platform::wifi::{Keeper, tests::FakeRadio};
use std::fs;
use std::time::{Duration, Instant};
use tempfile::tempdir;
use verso_core::net::{
    Client,
    test_server::{Reply, Server},
};

#[test]
fn gathers_disk_secrets_and_folders_but_keeps_default_labels() {
    let dir = tempdir().unwrap();
    let settings = dir.path().join("settings.json");
    fs::write(&settings, serde_json::to_vec(&crate::app_store::Settings::default()).unwrap()).unwrap();
    assert_eq!(redactor(dir.path()).unwrap().redact("verso Readest"), "verso Readest");
    fs::write(
        &settings,
        r#"{
        "deepl_api_key":"api-token", "hostname":"reader-host",
        "progress_sync":{"address":"sync-host","username":"sync-user","key":"sync-key",
            "readest":{"username":"account","key":"session","key_id":"key-id"}},
        "calibre":{"address":"cal-host","password":"cal-pass","folder":"Incoming"},
        "brief":{"url":"brief-host"},
        "opds":{"catalogs":[{"url":"legacy-opds-url","username":"legacy-opds-user","password":"legacy-opds-pass"}]},
        "library_folder":"Legacy","library_folders":["Private","Novels"],
        "catalog_folder":"Downloads","sleep_picture":"Family.jpg"
    }"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("catalogs.json"),
        r#"{"version":1,"catalogs":[
        {"url":"catalog-url","username":"cat-user","password":"cat-pass"},{"password":"other-pass"}
    ]}"#,
    )
    .unwrap();
    let r = redactor(dir.path()).unwrap();
    let secrets = "api-token reader-host sync-host sync-user sync-key account session key-id cal-host cal-pass
                   brief-host legacy-opds-url legacy-opds-user legacy-opds-pass
                   Incoming Legacy Private Novels Downloads Family.jpg catalog-url cat-user cat-pass other-pass";
    for secret in secrets.split_whitespace() {
        assert_eq!(r.redact(secret), "<redacted>", "{secret}");
    }
    fs::write(
        settings,
        r#"{"hostname":"verso","progress_sync":{"readest":{"username":"Readest","key":"session","key_id":"key-id"}}}"#,
    )
    .unwrap();
    assert_eq!(redactor(dir.path()).unwrap().redact("verso Readest session"), "verso Readest <redacted>");
}

#[test]
fn damaged_secrets_block_sending_without_mutating_the_files() {
    let dir = tempdir().unwrap();
    let send = || bundle(dir.path(), "report-1.txt", "model".into());
    assert_eq!(send(), Err(SendError::Failed));
    for (file, bytes) in [
        ("settings.json", "{"),
        ("settings.json", "[]"),
        ("settings.json", &" ".repeat(256 * 1024 + 1)),
        ("settings.json.bad", "broken"),
        ("settings.json", r#"{"progress_sync":{"key":4}}"#),
        ("catalogs.json", "{"),
        ("catalogs.json", r#"{"version":2,"catalogs":[]}"#),
        ("catalogs.json", &" ".repeat(256 * 1024 + 1)),
        ("catalogs.json.bad", "broken"),
    ] {
        let path = dir.path().join(file);
        fs::write(&path, bytes).unwrap();
        assert_eq!(send(), Err(SendError::RedactionUnavailable));
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
        fs::remove_file(path).unwrap();
    }
}

#[test]
fn kobo_uses_only_firmware_and_attaches_both_logs_from_adds() {
    let dir = tempdir().unwrap();
    let paths = storage::kobo(dir.path());
    fs::create_dir(dir.path().join(".kobo")).unwrap();
    let version = dir.path().join(".kobo/version");
    fs::write(&version, "SERIAL,other,4.46.23852,more").unwrap();
    assert_eq!(firmware(true, paths.storage.as_deref()).as_deref(), Some("4.46.23852"));
    fs::write(&version, "SERIAL,other").unwrap();
    assert_eq!(firmware(true, paths.storage.as_deref()), None);
    let app = paths.app();
    fs::create_dir_all(app.join("reports")).unwrap();
    fs::write(app.join("reports/crash-1.txt"), b"oops\xff\n").unwrap();
    fs::write(app.join("verso.log"), "current").unwrap();
    fs::write(app.join("verso.log.old"), "old").unwrap();
    let r =
        envelope(paths.install_root.as_deref().unwrap(), "crash-1.txt", "model".into(), &Redactor::default()).unwrap();
    assert_eq!(r.kind, ReportKind::Crash);
    assert_eq!(r.files[0].name, "crash.txt");
    assert_eq!(r.files[0].content, "oops�\n");
    assert_eq!(r.files[1].content, "current");
    assert_eq!(r.files[2].content, "old");
}

#[test]
fn old_crash_reports_omit_partially_scrubbed_titles() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("crash-1.txt");
    let header = "Verso crash report - format 1\nEnded: old";
    fs::write(&path, format!("{header}\n== Last 300 log lines ==\nopened <book 1>'s Guide.epub\n")).unwrap();
    assert_eq!(attachment(&path, false, &Redactor::default()).unwrap().content, header);
}

#[test]
fn manual_attachment_skips_logs_through_last_hardware_header_or_eof() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("report-1.txt");
    for (tail, expected) in [
        ("no hardware", "system"),
        (
            "== 5. Hardware diagnostics ==\nlog\n== 5. Hardware diagnostics ==\nreal",
            "system\n== 5. Hardware diagnostics ==\nreal",
        ),
    ] {
        fs::write(&path, format!("system\n== 4. Logs (last) ==\n{}\n{tail}", "L".repeat(600_000))).unwrap();
        let a = attachment(&path, true, &Redactor::default()).unwrap();
        assert_eq!(a.name, "system.txt");
        assert_eq!(a.content, expected);
    }
}

#[test]
fn cuts_at_complete_lines_even_when_redaction_expands_them() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("crash-1.txt");
    let line = "x-private\n";
    fs::write(&path, line.repeat(60_000)).unwrap();
    let r = Redactor::new(&["x"], &[]);
    let a = attachment(&path, false, &r).unwrap();
    assert!(a.content.ends_with(line));
    assert!(r.redact(&a.content).len() <= TEXT_LIMIT);
}

struct Manual(Option<network::Link>);

impl Network for Manual {
    fn link(&self) -> Result<network::Link> {
        self.0.ok_or_else(|| anyhow::anyhow!("no reading"))
    }
    fn auto_hold(&self, _: &'static str) -> Option<network::Hold> {
        None
    }
}

const WAIT: Duration = Duration::from_secs(5);

#[test]
fn worker_checks_link_and_maps_upload_status() {
    let server =
        Server::start(vec![("/ok", Reply::Status(202)), ("/bad", Reply::Status(400)), ("/busy", Reply::Status(500))]);
    let dir = tempdir().unwrap();
    let reports = super::super::reports_dir(dir.path());
    fs::create_dir_all(&reports).unwrap();
    fs::write(reports.join("report-1.txt"), "system\n").unwrap();
    let run = |network: Arc<dyn Network>, path| {
        let url = server.url(path);
        let data = dir.path().to_owned();
        let (tx, rx) = channel();
        let sending = Sending::spawn(
            network,
            Waker::new(move || tx.send(()).unwrap()),
            move || bundle(&data, "report-1.txt", "model".into()),
            move |bytes| report::upload_to(&Client::new(WAIT, WAIT, false), &url, bytes),
        );
        rx.recv_timeout(WAIT).unwrap();
        sending.finished().unwrap()
    };
    for link in [network::Link::Off, network::Link::Connecting] {
        assert_eq!(run(Arc::new(Manual(Some(link))), "/ok"), Err(SendError::Offline));
    }
    assert!(server.paths().is_empty());
    let (_, keeper) = FakeRadio::auto_keeper();
    assert_eq!(run(keeper.clone(), "/ok"), Ok(()));
    assert!(!keeper.held());
    assert_eq!(run(Arc::new(Manual(None)), "/ok"), Ok(()));
    for path in ["/bad", "/busy"] {
        assert_eq!(run(Arc::new(Manual(Some(network::Link::Connected))), path), Err(SendError::Failed));
    }
    assert_eq!(server.paths(), ["/ok", "/ok", "/bad", "/busy"]);
}

#[test]
fn dropping_worker_cancels_wait_and_releases_wifi() {
    let keeper = Arc::new(Keeper::new(FakeRadio::new(false), true));
    let (tx, rx) = channel();
    let sending = Sending::spawn(
        keeper.clone(),
        Waker::new(move || tx.send(()).unwrap()),
        || panic!("prepared after cancellation"),
        |_| panic!("sent after cancellation"),
    );
    let start = Instant::now();
    while !keeper.held() {
        assert!(start.elapsed() < WAIT);
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(sending);
    rx.recv_timeout(WAIT).unwrap();
    assert!(!keeper.held());
}
