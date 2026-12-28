//! One explicit send. Only this worker reads credentials and report files,
//! prepares the gzip body and waits for the network. Dropping Sending cancels
//! the wait or preparation. A request already on the wire has bounded timeouts.

use crate::app_store::Store;
use crate::platform::{self, storage, sysinfo};
use crate::update::Paths;
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use verso_core::device::Waker;
use verso_core::network::{self, Network};
use verso_core::report::{self, Attachment, DeviceInfo, Platform, Redactor, ReportEnvelope, ReportKind};
use verso_core::sync::config::{READEST_FALLBACK_USERNAME, ReadestLogin};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendError {
    Offline,
    RedactionUnavailable,
    Failed,
}

pub struct Sending {
    cancel: Arc<AtomicBool>,
    result: Receiver<Result<(), SendError>>,
}

impl Sending {
    #[cfg(test)]
    pub fn done(outcome: Result<(), SendError>) -> Self {
        let (tx, result) = channel();
        tx.send(outcome).unwrap();
        Self { cancel: Arc::new(AtomicBool::new(false)), result }
    }

    pub fn start(store: &Store, filename: String, waker: Waker) -> Self {
        let data = store.root();
        let model = store.model_name().unwrap_or_else(|| "unknown".into());
        Self::spawn(store.wifi(), waker, move || bundle(&data, &filename, model), report::upload)
    }

    fn spawn(
        network: Arc<dyn Network>,
        waker: Waker,
        prepare: impl FnOnce() -> Result<Vec<u8>, SendError> + Send + 'static,
        upload: impl FnOnce(&[u8]) -> Result<(), report::UploadError> + Send + 'static,
    ) -> Self {
        let (tx, result) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let worker = move || {
            let cancelled = || flag.load(Ordering::Relaxed);
            let _hold = network::reach(&*network, "report", network::CONNECT_WAIT, &cancelled)
                .map_err(|_| SendError::Offline)?;
            if cancelled() {
                return Err(SendError::Failed);
            }
            let bytes = prepare()?;
            if cancelled() {
                return Err(SendError::Failed);
            }
            upload(&bytes).map_err(|_| SendError::Failed)
        };
        let wake = waker.clone();
        if std::thread::Builder::new()
            .name("verso-report-send".into())
            .spawn(move || {
                let _ = tx.send(worker());
                wake.wake();
            })
            .is_err()
        {
            waker.wake();
        }
        Self { cancel, result }
    }

    pub fn finished(&self) -> Option<Result<(), SendError>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(SendError::Failed)),
        }
    }
}

impl Drop for Sending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

// The normal sync loader silently defaults malformed fields, which could
// omit a password or a whole Readest login from the redaction list.
#[derive(Default, Deserialize)]
#[serde(default)]
struct SyncSecrets {
    address: String,
    username: String,
    key: String,
    readest: ReadestLogin,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct LegacyOpdsCatalog {
    url: String,
    username: String,
    password: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct LegacyOpdsSecrets {
    catalogs: Vec<LegacyOpdsCatalog>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Secrets {
    deepl_api_key: Option<String>,
    progress_sync: SyncSecrets,
    calibre: crate::calibre::Config,
    brief: crate::brief::Config,
    opds: Option<LegacyOpdsSecrets>,
    hostname: String,
    library_folder: Option<PathBuf>,
    library_folders: Option<Vec<PathBuf>>,
    catalog_folder: Option<PathBuf>,
    sleep_picture: Option<String>,
}

fn bounded(path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn redactor(data: &Path) -> Result<Redactor> {
    const LIMIT: usize = 256 * 1024;
    let settings: Secrets = match bounded(&data.join("settings.json"), LIMIT) {
        // Startup sets damaged settings aside before the reader can send.
        Err(e) if e.kind() == ErrorKind::NotFound && !data.join("settings.json.bad").try_exists()? => {
            Secrets::default()
        }
        bytes => {
            let bytes = bytes?;
            // Serde also accepts positional arrays for structs. Only
            // named settings can reliably identify the stored secrets.
            ensure!(bytes.len() <= LIMIT && bytes.trim_ascii_start().starts_with(b"{"));
            serde_json::from_slice(&bytes)?
        }
    };
    let catalogs = verso_core::store::catalogs_for_redaction(data)?;
    let sync = &settings.progress_sync;
    let login = &sync.readest;
    let calibre = &settings.calibre;
    let mut secrets: Vec<&str> =
        vec![&sync.address, &sync.username, &sync.key, &login.key, &login.key_id, &calibre.address, &calibre.password];
    secrets.extend(settings.deepl_api_key.as_deref());
    secrets.push(&settings.brief.url);
    if login.username != READEST_FALLBACK_USERNAME {
        secrets.push(&login.username);
    }
    if settings.hostname != verso_mdns::DEFAULT_LABEL {
        secrets.push(&settings.hostname);
    }
    for catalog in &catalogs {
        secrets.extend([catalog.url.as_str(), catalog.username.as_str(), catalog.password.as_str()]);
    }
    if let Some(opds) = &settings.opds {
        for catalog in &opds.catalogs {
            secrets.extend([catalog.url.as_str(), catalog.username.as_str(), catalog.password.as_str()]);
        }
    }
    let mut folders: Vec<_> = storage::paths()
        .library_folders
        .iter()
        .chain(settings.library_folders.iter().flatten())
        .chain(&settings.library_folder)
        .chain(&settings.catalog_folder)
        .chain(&calibre.folder)
        .filter_map(|p| p.to_str())
        .collect();
    folders.extend(settings.sleep_picture.as_deref());
    Ok(Redactor::new(&secrets, &folders))
}

fn firmware(kobo: bool, storage: Option<&Path>) -> Option<String> {
    if kobo {
        let bytes = bounded(&storage?.join(".kobo/version"), 4096).ok()?;
        // The first field is a serial number. Never fall back to the whole line.
        let version = std::str::from_utf8(&bytes).ok()?.lines().next()?.split(',').nth(2)?.trim();
        return (!version.is_empty()).then(|| version.to_owned());
    }
    let bytes = bounded(Path::new("/etc/prettyversion.txt"), 4096).ok()?;
    sysinfo::parse_firmware(std::str::from_utf8(&bytes).ok()?)
}

const TEXT_LIMIT: usize = 512 * 1024;
const HEAD: usize = 448 * 1024;

fn truncate_lines(body: &mut String, limit: usize) {
    let end = body.floor_char_boundary(limit.min(body.len()));
    body.truncate(body[..end].rfind('\n').map_or(0, |i| i + 1));
}

fn attachment(path: &Path, manual: bool, redactor: &Redactor) -> Result<Attachment> {
    let limit = if manual { 6 * 1024 * 1024 } else { HEAD };
    let bytes = bounded(path, limit)?;
    let truncated = bytes.len() > limit;
    let mut body = String::from_utf8_lossy(&bytes).into_owned();
    drop(bytes);
    if truncated {
        truncate_lines(&mut body, limit);
    }
    if manual && let Some(start) = body.find("\n== 4. Logs") {
        let end = body[start..].rfind("\n== 5. Hardware diagnostics ==").map_or(body.len(), |i| start + i);
        body.replace_range(start..end, "");
    }
    // Like report.sh, omit format 1's log tail. Its path substitutions
    // left partial titles without a recognizable path prefix.
    if !manual
        && body.lines().next().is_some_and(|line| line.ends_with(" format 1"))
        && let Some(start) = body.find("\n== Last ")
    {
        body.truncate(start);
    }
    if body.len() > HEAD {
        truncate_lines(&mut body, HEAD);
    }
    // Even a single character can be a password. In that case the usual
    // headroom may be insufficient. Keep the original for encode's own pass.
    while redactor.redact(&body).len() > TEXT_LIMIT {
        let shorter = body.len() / 2;
        truncate_lines(&mut body, shorter);
    }
    ensure!(!body.is_empty());
    Ok(Attachment::text(if manual { "system.txt" } else { "crash.txt" }, body))
}

fn envelope(root: &Path, filename: &str, model: String, redactor: &Redactor) -> Result<ReportEnvelope> {
    ensure!(Path::new(filename).file_name().is_some_and(|n| n == filename) && filename.ends_with(".txt"));
    let app = root.join("verso");
    let manual = filename.starts_with("report-");
    ensure!(manual || filename.starts_with("crash-"));
    let kobo = platform::is_kobo();
    let os = firmware(kobo, storage::paths().storage.as_deref()).unwrap_or_else(|| "unknown".into());
    let mut report = ReportEnvelope {
        schema: 1,
        platform: if kobo { Platform::Kobo } else { Platform::Kindle },
        kind: if manual { ReportKind::Manual } else { ReportKind::Crash },
        app_version: env!("CARGO_PKG_VERSION").into(),
        build_id: env!("VERSO_GIT_COMMIT").into(),
        created_at_unix: verso_core::clock::unix_now() as i64,
        device: DeviceInfo { model, os, abi: std::env::consts::ARCH.into(), low_ram: None },
        feedback: None,
        files: vec![attachment(&app.join("reports").join(filename), manual, redactor)?],
    };
    report.attach_logs(&app)?;
    Ok(report)
}

fn bundle(data: &Path, filename: &str, model: String) -> Result<Vec<u8>, SendError> {
    let redactor = redactor(data).map_err(|_| SendError::RedactionUnavailable)?;
    envelope(&Paths::for_device(data).root, filename, model, &redactor)
        .and_then(|report| report.encode(&redactor))
        .map_err(|_| SendError::Failed)
}

#[cfg(test)]
mod tests;
