//! OPDS 1.2 catalog browser and book downloader.
//!
//! Opens straight into the catalog when one is configured in `settings.json`,
//! or lists configured catalogs first. Navigation entries push onto a local
//! history stack (so Back is instant); acquisition entries download on tap
//! with live progress, mark already-downloaded files, and trigger a library
//! rescan on completion. Long-pressing a book entry opens a detail sheet with
//! its summary and a Download / Download again button.
//!
//! Holds Wi-Fi (`wifi::Keeper::hold`) on entry when at least one catalog is
//! configured, and releases it on sleep or exit to preserve battery.
use std::borrow::Cow;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::geom::Rect;
use crate::gfx::HAlign;
use crate::i18n::L10n;
use crate::opds::OpdsError;
use crate::opds::feed::{Entry, Feed, SearchLink};
use crate::opds::worker::{DownloadProgress, OpdsWorker, Snapshot};
use crate::platform::{KeyAction, TextInput, Waker, wifi};
use crate::screens::format::file_size;
use crate::screens::update::sheet;
use crate::screens::{Action, EventCx, Screen};
use crate::store::{OpdsCatalog, Store};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK2, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{
    Button, ButtonKind, Keyboard, List, ListEvent, Pager, PagerEvent, Row, Sheet, TextField, TopBar,
};

/// One visited feed in the local Back stack.
struct HistoryItem {
    feed: Feed,
    page: usize,
}

/// What the screen is currently fetching (or failed to fetch), so Retry can repeat it.
#[derive(Clone)]
enum PendingRequest {
    Feed { catalog: OpdsCatalog, url: String },
    Search { catalog: OpdsCatalog, search_link: Option<SearchLink>, query: String },
}

/// What each row of the currently shown `List` represents.
#[derive(Clone, Debug, PartialEq, Eq)]
enum RowKind {
    Catalog(usize),
    Entry(usize),
    NextPage(String),
}

pub struct OpdsScreen {
    store: Store,
    l10n: L10n,
    screen: Rect,
    top: TopBar,
    field: TextField,
    keyboard: Keyboard,
    list: List,
    list_rect: Rect,
    pager: Pager,
    retry: Button,
    note: Rect,
    catalogs: Vec<OpdsCatalog>,
    download_folder: PathBuf,
    existing_files: HashSet<String>,
    active_catalog: Option<OpdsCatalog>,
    root_search_link: Option<SearchLink>,
    history: Vec<HistoryItem>,
    row_kinds: Vec<RowKind>,
    pending: Option<PendingRequest>,
    pending_id: Option<u64>,
    error: Option<OpdsError>,
    detail_sheet: Option<BookSheet>,
    worker: OpdsWorker,
    worker_rev: u64,
    snapshot: Snapshot,
    wifi_hold: Option<wifi::Hold>,
}

impl OpdsScreen {
    pub fn new(t: &Theme, screen: Rect, store: Store, waker: Waker) -> Self {
        let library = store.library_worker(waker.clone());
        let wifi = store.wifi();
        let worker = OpdsWorker::new(wifi, library, waker);
        Self::with_worker(t, screen, store, worker)
    }

    pub(crate) fn with_worker(t: &Theme, screen: Rect, store: Store, worker: OpdsWorker) -> Self {
        let l10n = store.l10n();
        let settings = store.settings();
        let catalogs = settings.opds.catalogs;
        let download_folder = store.opds_download_folder();
        let existing_files = scan_existing_files(&download_folder);
        let wifi_hold = (!catalogs.is_empty()).then(|| store.wifi().hold("OPDS catalog"));

        let mut top = TopBar::new(l10n.t("opds-title"), true);
        top.show_battery = true;
        top.place(screen, t);

        let mut keyboard = Keyboard::new(&settings.keyboard_layouts);
        keyboard.set_submit(l10n.t("opds-search-submit"));
        keyboard.place(screen, t);
        keyboard.visible = false;

        let snapshot = worker.snapshot();
        let worker_rev = snapshot.revision;

        let mut this = Self {
            store,
            l10n,
            screen,
            top,
            field: TextField::new(l10n.t("opds-search-placeholder")),
            keyboard,
            list: List::new(Vec::new()),
            list_rect: Rect::default(),
            pager: Pager::new(1),
            retry: Button::new(l10n.t("opds-retry"), ButtonKind::Primary),
            note: Rect::default(),
            catalogs,
            download_folder,
            existing_files,
            active_catalog: None,
            root_search_link: None,
            history: Vec::new(),
            row_kinds: Vec::new(),
            pending: None,
            pending_id: None,
            error: None,
            detail_sheet: None,
            worker,
            worker_rev,
            snapshot,
            wifi_hold,
        };

        if this.catalogs.len() == 1 {
            let cat = this.catalogs[0].clone();
            this.open_catalog(cat, t);
        } else {
            this.rebuild(t);
        }
        this
    }

    fn ensure_wifi_hold(&mut self) {
        if self.wifi_hold.is_none() && !self.catalogs.is_empty() {
            self.wifi_hold = Some(self.store.wifi().hold("OPDS catalog"));
        }
    }

    fn open_catalog(&mut self, catalog: OpdsCatalog, t: &Theme) {
        self.active_catalog = Some(catalog.clone());
        self.root_search_link = None;
        self.history.clear();
        self.field.edit(&TextInput::Clear);
        let url = catalog.url.clone();
        self.start_fetch(PendingRequest::Feed { catalog, url }, t);
    }

    fn start_fetch(&mut self, request: PendingRequest, t: &Theme) {
        self.ensure_wifi_hold();
        self.error = None;
        let id = match &request {
            PendingRequest::Feed { catalog, url } => self.worker.fetch_feed(catalog.clone(), url.clone()),
            PendingRequest::Search { catalog, search_link, query } => {
                self.worker.search(catalog.clone(), search_link.clone(), query.clone())
            }
        };
        self.pending = Some(request);
        self.pending_id = Some(id);
        self.snapshot = self.worker.snapshot();
        self.worker_rev = self.snapshot.revision;
        self.rebuild(t);
    }

    fn current_search_link(&self) -> Option<SearchLink> {
        self.history.last().and_then(|item| item.feed.search_link.clone()).or_else(|| self.root_search_link.clone())
    }

    fn submit_search(&mut self, t: &Theme) {
        let query = self.field.value().trim().to_owned();
        if query.is_empty() {
            return;
        }
        let Some(catalog) = self.active_catalog.clone() else {
            return;
        };
        let search_link = self.current_search_link();
        self.start_fetch(PendingRequest::Search { catalog, search_link, query }, t);
    }

    fn is_downloaded(&self, filename: &str) -> bool {
        self.existing_files.contains(filename) || self.snapshot.downloaded_files.contains(filename)
    }

    fn download_entry(&mut self, entry: &Entry, t: &Theme, cx: &mut EventCx) {
        let Some(catalog) = self.active_catalog.clone() else {
            return;
        };
        let Some(acq) = entry.best_acquisition() else {
            cx.toast(self.l10n.t("opds-toast-no-format"), None);
            return;
        };
        let filename = entry.filename(acq);
        if self.snapshot.downloading.as_ref().is_some_and(|d| d.entry_id == entry.id)
            || self.snapshot.queued.iter().any(|id| id == &entry.id)
        {
            cx.toast(self.l10n.t("opds-toast-already-downloading"), None);
            return;
        }
        self.ensure_wifi_hold();
        if self.worker.download(
            catalog,
            entry.id.clone(),
            entry.title.clone(),
            acq.href.clone(),
            self.download_folder.clone(),
            filename,
        ) {
            cx.toast(self.l10n.fmt("opds-toast-downloading", &[("title", entry.title.as_str().into())]), None);
            self.snapshot = self.worker.snapshot();
            self.worker_rev = self.snapshot.revision;
            self.rebuild(t);
        }
    }

    fn show_search_bar(&self) -> bool {
        self.active_catalog.is_some()
    }

    fn update_title(&mut self) {
        self.top.title = if let Some(item) = self.history.last() {
            if !item.feed.title.is_empty() {
                localize_feed_text(&item.feed.title, self.l10n).into_owned()
            } else {
                self.active_catalog
                    .as_ref()
                    .map_or_else(|| self.l10n.t("opds-title").into_owned(), |c| c.name.clone())
            }
        } else if let Some(cat) = &self.active_catalog {
            cat.name.clone()
        } else {
            self.l10n.t("opds-title").into_owned()
        };
    }

    fn rebuild(&mut self, t: &Theme) {
        self.update_title();
        self.row_kinds.clear();
        let mut rows = Vec::new();

        if self.active_catalog.is_none() {
            for (i, cat) in self.catalogs.iter().enumerate() {
                rows.push(Row::new(&cat.name).sub(&cat.url).chevron());
                self.row_kinds.push(RowKind::Catalog(i));
            }
        } else if self.pending.is_none()
            && self.error.is_none()
            && let Some(item) = self.history.last()
        {
            for (i, entry) in item.feed.entries.iter().enumerate() {
                rows.push(self.build_entry_row(entry));
                self.row_kinds.push(RowKind::Entry(i));
            }
            if let Some(next_url) = &item.feed.next_url {
                rows.push(Row::new(self.l10n.t("opds-next-page")).sub(self.l10n.t("opds-next-page-sub")).chevron());
                self.row_kinds.push(RowKind::NextPage(next_url.clone()));
            }
        }

        let s = self.screen;
        let c = s.split_top(t.top_bar).1.inset_xy(t.margin, 0);
        let top = if self.show_search_bar() {
            self.field.place(Rect::new(c.x, c.y + t.mm(2.0), c.w, t.target));
            c.y + t.mm(2.0) + t.target + t.mm(2.0)
        } else {
            c.y + t.mm(2.0)
        };

        let bottom = if self.keyboard.visible {
            self.keyboard.rect().y
        } else {
            self.note = Rect::new(c.x, s.bottom() - t.margin - t.mm(11.0), c.w, t.mm(11.0));
            self.pager.place(Rect::new(c.x, self.note.y - t.mm(12.0), c.w, t.mm(11.0)), t);
            self.pager.rect().y
        };

        self.list.rows = rows;
        self.list_rect = Rect::new(s.x, top, s.w, (bottom - top).max(0));
        self.list.place(self.list_rect, t.row2, t.margin);
        if let Some(item) = self.history.last()
            && self.pending.is_none()
            && self.error.is_none()
        {
            self.list.page = self.list.paging().clamp(item.page);
        }
        self.pager.set(self.list.page, self.list.paging().pages());
        self.list.page = self.pager.page;

        let retry_w = t.mm(44.0).min(c.w);
        self.retry.place(Rect::new(c.x + (c.w - retry_w) / 2, top + t.mm(28.0), retry_w, t.button_h), t);
    }

    fn build_entry_row(&self, entry: &Entry) -> Row {
        if let Some(acq) = entry.best_acquisition() {
            let filename = entry.filename(acq);
            let fmt = acq.format_label().map(Cow::Borrowed).unwrap_or_else(|| self.l10n.t("opds-format-book"));
            let mut sub_parts = Vec::new();
            let author = entry.author_line();
            if !author.is_empty() {
                sub_parts.push(author);
            }
            sub_parts.push(fmt.into_owned());
            if let Some(len) = acq.length
                && len > 0
            {
                sub_parts.push(file_size(len, self.l10n));
            }
            let row = Row::new(&entry.title).sub(sub_parts.join(" · "));
            if let Some(dl) = &self.snapshot.downloading
                && dl.entry_id == entry.id
            {
                return row.value(format_download_progress(dl, self.l10n));
            }
            if self.snapshot.queued.iter().any(|id| id == &entry.id) {
                return row.value(self.l10n.t("opds-status-waiting"));
            }
            if self.is_downloaded(&filename) {
                return row.value(self.l10n.t("opds-status-downloaded")).check();
            }
            row
        } else {
            let mut row = Row::new(localize_feed_text(&entry.title, self.l10n));
            if let Some(summary) = &entry.summary {
                row = row.sub(localize_feed_text(summary, self.l10n));
            } else {
                let author = entry.author_line();
                if !author.is_empty() {
                    row = row.sub(author);
                }
            }
            if entry.navigation_url.is_some() { row.chevron() } else { row.dim() }
        }
    }

    fn note_text(&self) -> String {
        if let Some(dl) = &self.snapshot.downloading {
            return format!("{}: {}", dl.title, format_download_progress(dl, self.l10n));
        }
        if self.pending_id.is_some() {
            let connecting = self.store.wifi().status().state == Some(wifi::State::Connecting);
            return if connecting {
                self.l10n.t("opds-note-connecting-wifi").into_owned()
            } else {
                self.l10n.t("opds-note-loading").into_owned()
            };
        }
        if let Some(err) = &self.error {
            return err.localized(self.l10n);
        }
        if self.catalogs.is_empty() {
            let path = self.store.root().join("settings.json").display().to_string();
            return self.l10n.fmt("opds-note-settings-file", &[("path", path.into())]);
        }
        if self.active_catalog.is_none() {
            return self.l10n.t("opds-note-choose-catalog").into_owned();
        }
        if let Some(item) = self.history.last() {
            let has_books = item.feed.entries.iter().any(Entry::is_book);
            if has_books {
                return self.l10n.t("opds-note-tap-book").into_owned();
            }
        }
        self.l10n.t("opds-note-tap-category").into_owned()
    }

    fn go_back(&mut self, t: &Theme) -> Action {
        if self.detail_sheet.is_some() {
            self.detail_sheet = None;
            return Action::None;
        }
        if self.keyboard.visible {
            (self.keyboard.visible, self.field.focused) = (false, false);
            self.rebuild(t);
            return Action::None;
        }
        if self.pending.is_some() || self.error.is_some() {
            self.worker.cancel_feed();
            self.pending = None;
            self.pending_id = None;
            self.error = None;
            if self.history.is_empty() {
                if self.catalogs.len() > 1 {
                    self.active_catalog = None;
                    self.rebuild(t);
                    return Action::None;
                }
                return Action::Pop;
            }
            self.rebuild(t);
            return Action::None;
        }
        if self.history.len() > 1 {
            self.history.pop();
            self.rebuild(t);
            return Action::None;
        }
        if self.catalogs.len() > 1 && self.active_catalog.is_some() {
            self.history.clear();
            self.active_catalog = None;
            self.root_search_link = None;
            self.rebuild(t);
            return Action::None;
        }
        Action::Pop
    }

    fn edit_search(&mut self, input: &TextInput, cx: &mut EventCx) {
        match input {
            TextInput::Submit => {
                (self.keyboard.visible, self.field.focused) = (false, false);
                self.submit_search(cx.theme);
            }
            TextInput::Dismiss => {
                (self.keyboard.visible, self.field.focused) = (false, false);
                self.rebuild(cx.theme);
            }
            _ => {
                self.field.edit(input);
            }
        }
        cx.redraw();
    }

    fn draw_empty_state(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let area = self.list_rect.inset_xy(t.margin, t.mm(4.0));
        if self.catalogs.is_empty() {
            cx.line(&self.l10n.t("opds-empty-title"), t.heading, Rect { h: t.mm(10.0), ..area }, HAlign::Left);
            let help = format!(
                "{}\n\n\
                 {{\n  \"opds\": {{\n    \"catalogs\": [\n      {{\n        \
                 \"name\": \"My Library\",\n        \"url\": \"https://books.kaza.pt/opds\",\n        \
                 \"username\": \"user\",\n        \"password\": \"pass\"\n      }}\n    ]\n  }}\n}}",
                self.l10n.t("opds-empty-help")
            );
            let max_h = (area.h - t.mm(12.0)).max(0);
            let h = (cx.text.measure(&help, t.small, Some(area.w as f32)).1.ceil() as i32).min(max_h);
            cx.paragraph(&help, t.small.gray(INK2), Rect::new(area.x, area.y + t.mm(12.0), area.w, h), HAlign::Left);
            return;
        }
        if self.pending_id.is_some() {
            let connecting = self.store.wifi().status().state == Some(wifi::State::Connecting);
            let msg = if connecting { self.l10n.t("opds-note-connecting-wifi") } else { self.l10n.t("opds-loading") };
            cx.line(&msg, t.body.gray(INK2), Rect { h: t.row, ..area }, HAlign::Left);
            return;
        }
        if let Some(err) = &self.error {
            cx.paragraph(&err.localized(self.l10n), t.body.gray(INK2), Rect { h: t.mm(22.0), ..area }, HAlign::Center);
            self.retry.draw(cx);
            return;
        }
        if self.active_catalog.is_some() && self.row_kinds.is_empty() {
            cx.line(&self.l10n.t("opds-empty-feed"), t.body.gray(INK2), Rect { h: t.row, ..area }, HAlign::Left);
        }
    }
}

impl Screen for OpdsScreen {
    fn name(&self) -> &'static str {
        "OPDS"
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        self.top.draw(cx);
        if self.show_search_bar() {
            self.field.draw(cx);
        }
        if self.row_kinds.is_empty() {
            self.draw_empty_state(cx);
        } else {
            self.list.draw(cx);
        }
        if self.keyboard.visible {
            self.keyboard.draw(cx);
        } else {
            if self.pager.visible() {
                self.pager.draw(cx);
            }
            cx.paragraph(&self.note_text(), cx.theme.small.gray(INK2), self.note, HAlign::Left);
        }
        if let Some(sheet) = &self.detail_sheet {
            sheet.draw(cx);
        }
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        if self.detail_sheet.is_none()
            && let Some(page) = self.pager.on_key(key)
        {
            self.list.page = page;
            if let Some(item) = self.history.last_mut() {
                item.page = page;
            }
            cx.redraw();
        }
        Action::None
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        cx.redraw();
        let t = cx.theme;

        if let Some(open) = &mut self.detail_sheet {
            let Some(choice) = open.on_gesture(&g) else {
                return Action::None;
            };
            let entry = open.entry.clone();
            self.detail_sheet = None;
            if choice == SheetChoice::Download {
                self.download_entry(&entry, t, cx);
            }
            return Action::None;
        }

        if self.keyboard.visible
            && let Some(input) = self.keyboard.on_gesture_inside(&g, t)
        {
            if let Some(input) = input {
                self.edit_search(&input, cx);
            }
            self.rebuild(t);
            return Action::None;
        }

        if self.top.on_gesture(&g) {
            return self.go_back(t);
        }

        if self.show_search_bar() && self.field.on_gesture(&g) {
            (self.keyboard.visible, self.field.focused) = (true, true);
            self.rebuild(t);
            return Action::None;
        }

        if self.error.is_some() && self.retry.on_gesture(&g) {
            if let Some(req) = self.pending.clone() {
                self.start_fetch(req, t);
            }
            return Action::None;
        }

        let paged = match g {
            Gesture::Swipe { dir, .. } => self.pager.on_swipe(dir).is_some(),
            _ => !self.keyboard.visible && matches!(self.pager.on_gesture(&g), Some(PagerEvent::Changed(_))),
        };
        if paged {
            self.list.page = self.pager.page;
            if let Some(item) = self.history.last_mut() {
                item.page = self.pager.page;
            }
            return Action::None;
        }

        match self.list.on_gesture(&g) {
            Some(ListEvent::Tapped(idx)) => {
                (self.keyboard.visible, self.field.focused) = (false, false);
                match self.row_kinds.get(idx).cloned() {
                    Some(RowKind::Catalog(i)) => {
                        if let Some(cat) = self.catalogs.get(i).cloned() {
                            self.open_catalog(cat, t);
                        }
                    }
                    Some(RowKind::Entry(i)) => {
                        let entry = self.history.last().and_then(|h| h.feed.entries.get(i)).cloned();
                        if let Some(entry) = entry {
                            if let Some(acq) = entry.best_acquisition() {
                                let filename = entry.filename(acq);
                                if self.is_downloaded(&filename) {
                                    cx.toast(self.l10n.t("opds-toast-already-downloaded"), None);
                                } else {
                                    self.download_entry(&entry, t, cx);
                                }
                            } else if let Some(url) = entry.navigation_url
                                && let Some(catalog) = self.active_catalog.clone()
                            {
                                self.start_fetch(PendingRequest::Feed { catalog, url }, t);
                            }
                        }
                    }
                    Some(RowKind::NextPage(url)) => {
                        if let Some(catalog) = self.active_catalog.clone() {
                            self.start_fetch(PendingRequest::Feed { catalog, url }, t);
                        }
                    }
                    None => {}
                }
            }
            Some(ListEvent::LongPressed(idx)) => {
                (self.keyboard.visible, self.field.focused) = (false, false);
                if let Some(RowKind::Entry(i)) = self.row_kinds.get(idx).cloned()
                    && let Some(entry) = self.history.last().and_then(|h| h.feed.entries.get(i)).cloned()
                    && let Some(acq) = entry.best_acquisition()
                {
                    let downloaded = self.is_downloaded(&entry.filename(acq));
                    self.detail_sheet = Some(BookSheet::new(t, self.screen, entry, downloaded, self.l10n));
                }
            }
            _ => {}
        }

        Action::None
    }

    fn on_text_input(&mut self, input: &TextInput, cx: &mut EventCx) -> bool {
        if !self.field.focused {
            return false;
        }
        self.edit_search(input, cx);
        true
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let mut changed = false;

        if let Some(reply) = self.worker.take_feed_reply()
            && self.pending_id == Some(reply.id)
        {
            self.pending_id = None;
            match reply.result {
                Ok(feed) => {
                    if let Some(link) = &feed.search_link {
                        self.root_search_link = Some(link.clone());
                    }
                    self.pending = None;
                    self.error = None;
                    self.history.push(HistoryItem { feed, page: 0 });
                }
                Err(OpdsError::Cancelled) => {
                    self.pending = None;
                }
                Err(err) => {
                    // Keep `self.pending` so "Try again" can re-issue the request.
                    self.error = Some(err);
                }
            }
            changed = true;
        }

        for notice in self.worker.take_notices() {
            match notice.result {
                Ok(_) => {
                    self.existing_files.insert(notice.filename);
                    cx.toast(self.l10n.fmt("opds-toast-downloaded", &[("title", notice.title.as_str().into())]), None);
                }
                Err(OpdsError::Cancelled) => {
                    cx.toast(self.l10n.t("opds-toast-cancelled"), None);
                }
                Err(err) => {
                    let detail = err.localized(self.l10n);
                    cx.toast(self.l10n.fmt("opds-toast-download-failed", &[("error", detail.into())]), None);
                }
            }
            changed = true;
        }

        let rev = self.worker.revision();
        if rev != self.worker_rev {
            self.worker_rev = rev;
            self.snapshot = self.worker.snapshot();
            changed = true;
        }

        if changed {
            self.rebuild(cx.theme);
            cx.redraw();
        }
    }

    fn on_sleep(&mut self) {
        self.worker.cancel_feed();
        self.worker.cancel_downloads();
        self.wifi_hold = None;
    }

    fn on_quit(&mut self) -> anyhow::Result<()> {
        self.on_sleep();
        Ok(())
    }

    fn busy(&self) -> bool {
        self.pending_id.is_some() || self.worker.has_active_downloads()
    }
}

fn format_download_progress(dl: &DownloadProgress, l10n: L10n) -> String {
    match dl.total {
        Some(total) if total > 0 => {
            l10n.fmt("opds-downloading-pct", &[("percent", (dl.done.saturating_mul(100) / total).into())])
        }
        _ if dl.done > 0 => l10n.fmt("opds-downloading-size", &[("size", file_size(dl.done, l10n).into())]),
        _ => l10n.t("opds-downloading").into_owned(),
    }
}

/// Translates common OPDS server (e.g. Grimmory) navigation titles and
/// subtitles into the active interface language, leaving unknown text as-is.
fn localize_feed_text<'a>(text: &'a str, l10n: L10n) -> Cow<'a, str> {
    if l10n.code() == crate::i18n::DEFAULT_CODE {
        return Cow::Borrowed(text);
    }
    let key = match text {
        "Grimmory Catalog" => Some("opds-cat-grimmory"),
        "All Books" => Some("opds-cat-all-books"),
        "Browse all available books" => Some("opds-cat-all-books-sub"),
        "Recently Added" => Some("opds-cat-recently-added"),
        "Recently Added Books" | "Recently added books" => Some("opds-cat-recently-added-books"),
        "Libraries" => Some("opds-cat-libraries"),
        "Browse books by library" => Some("opds-cat-libraries-sub"),
        "Shelves" => Some("opds-cat-shelves"),
        "Browse your personal shelves" => Some("opds-cat-shelves-sub"),
        "Personal shelf collection" => Some("opds-cat-personal-shelf"),
        "Favorites" => Some("opds-cat-favorites"),
        "Magic Shelves" => Some("opds-cat-magic-shelves"),
        "Browse your smart, dynamic shelves" => Some("opds-cat-magic-shelves-sub"),
        "Authors" => Some("opds-cat-authors"),
        "Browse books by author" => Some("opds-cat-authors-sub"),
        "Series" => Some("opds-cat-series"),
        "Browse books by series" => Some("opds-cat-series-sub"),
        "Surprise Me" => Some("opds-cat-surprise"),
        "25 random books from the catalog" => Some("opds-cat-surprise-sub"),
        _ => None,
    };
    if let Some(key) = key {
        return l10n.t(key);
    }
    if let Some(author) = text.strip_prefix("Books by ") {
        return Cow::Owned(l10n.fmt("opds-cat-books-by", &[("author", author.into())]));
    }
    if let Some(series) = text.strip_prefix("Books in the ").and_then(|rest| rest.strip_suffix(" series")) {
        return Cow::Owned(l10n.fmt("opds-cat-books-in-series", &[("series", series.into())]));
    }
    Cow::Borrowed(text)
}

fn scan_existing_files(dir: &Path) -> HashSet<String> {
    let mut files = HashSet::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return files;
    };
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str()
            && !name.starts_with('.')
        {
            files.insert(name.to_owned());
        }
    }
    files
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SheetChoice {
    Close,
    Download,
}

/// Book details bottom sheet opened by long-pressing an acquisition entry.
struct BookSheet {
    sheet: Sheet,
    entry: Entry,
    body: String,
    body_rect: Rect,
    close: Button,
    download: Button,
}

impl BookSheet {
    fn new(t: &Theme, screen: Rect, entry: Entry, downloaded: bool, l10n: L10n) -> Self {
        let mut lines = Vec::new();
        let author = entry.author_line();
        if !author.is_empty() {
            lines.push(author);
        }
        if let Some(acq) = entry.best_acquisition() {
            let fmt = acq.format_label().map(Cow::Borrowed).unwrap_or_else(|| l10n.t("opds-format-book"));
            let meta = match acq.length {
                Some(len) if len > 0 => l10n.fmt(
                    "opds-format-size-line",
                    &[("format", fmt.as_ref().into()), ("size", file_size(len, l10n).into())],
                ),
                _ => l10n.fmt("opds-format-line", &[("format", fmt.as_ref().into())]),
            };
            lines.push(meta);
        }
        if let Some(summary) = &entry.summary {
            lines.push(String::new());
            lines.push(summary.clone());
        }
        let body = lines.join("\n");
        let sheet = sheet(entry.title.clone(), t.mm(100.0), screen, t);
        let c = sheet.content(t);
        let buttons_y = c.bottom() - t.margin - t.button_h;
        let gap = t.mm(3.0);
        let w = (c.w - gap) / 2;
        let mut close = Button::new(l10n.t("opds-sheet-close"), ButtonKind::Secondary);
        close.place(Rect::new(c.x, buttons_y, w, t.button_h), t);
        let dl_label = if downloaded { l10n.t("opds-sheet-download-again") } else { l10n.t("opds-sheet-download") };
        let mut download = Button::new(dl_label, ButtonKind::Primary);
        download.place(Rect::new(c.right() - w, buttons_y, w, t.button_h), t);
        let body_rect = Rect::new(c.x, c.y, c.w, (buttons_y - gap - c.y).max(0));
        Self { sheet, entry, body, body_rect, close, download }
    }

    fn draw(&self, cx: &mut DrawCx) {
        self.sheet.draw(cx);
        let t = cx.theme;
        let h = cx.text.measure(&self.body, t.body, Some(self.body_rect.w as f32)).1.ceil() as i32;
        cx.paragraph(&self.body, t.body, Rect { h: h.min(self.body_rect.h), ..self.body_rect }, HAlign::Left);
        self.close.draw(cx);
        self.download.draw(cx);
    }

    fn on_gesture(&mut self, g: &Gesture) -> Option<SheetChoice> {
        if self.sheet.on_gesture(g) || self.close.on_gesture(g) {
            return Some(SheetChoice::Close);
        }
        self.download.on_gesture(g).then_some(SheetChoice::Download)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;
    use crate::net::tests::{Reply, Server};
    use crate::opds::client::Timeouts;
    use crate::platform::wifi::Link;
    use std::time::{Duration, Instant};

    const ROOT_XML: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Kaza Books</title>
  <entry>
    <title>New Books</title>
    <id>new</id>
    <link href="/opds/new" type="application/atom+xml;profile=opds-catalog;kind=acquisition"/>
  </entry>
</feed>"#;

    const NEW_XML: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>New Books</title>
  <entry>
    <title>Dune</title>
    <id>book-42</id>
    <author><name>Frank Herbert</name></author>
    <link href="/opds/download/42/epub/" rel="http://opds-spec.org/acquisition" type="application/epub+zip"/>
  </entry>
</feed>"#;

    fn cx<'a>(
        t: &'a Theme,
        screen: Rect,
        toast: &'a mut Option<crate::ui::widgets::Toast>,
        forced: &'a mut Vec<crate::platform::Update>,
        redraw: &'a mut bool,
        swipe: &'a mut Option<crate::platform::TurnDirection>,
    ) -> EventCx<'a> {
        EventCx {
            theme: t,
            screen,
            now: Instant::now(),
            battery: None,
            dark: false,
            l10n: L10n::default(),
            toast,
            forced,
            needs_redraw: redraw,
            swipe,
        }
    }

    fn tap(screen: &mut OpdsScreen, p: Point, cx: &mut EventCx) -> Action {
        screen.on_gesture(Gesture::Down(p), cx);
        screen.on_gesture(Gesture::Tap(p), cx)
    }

    #[test]
    fn browses_downloads_and_pops_history_stack() {
        let epub = b"PK\x03\x04test-book".to_vec();
        let server = Server::start(vec![
            ("/opds", Reply::Ok(ROOT_XML.to_vec())),
            ("/opds/new", Reply::Ok(NEW_XML.to_vec())),
            ("/opds/download/42/epub/", Reply::Ok(epub.clone())),
        ]);
        let dir = tempfile::tempdir().unwrap();
        let books = dir.path().join("books");
        std::fs::create_dir_all(&books).unwrap();
        let store = Store::at(dir.path().join("data"));
        store
            .update_settings(|s| {
                s.opds.catalogs.push(OpdsCatalog {
                    name: "Kaza Books".into(),
                    url: server.url("/opds"),
                    username: None,
                    password: None,
                });
                s.opds.download_folder = Some(books.clone());
            })
            .unwrap();

        let t = Theme::for_dpi(300);
        let bounds = Rect::new(0, 0, 1272, 1696);
        let worker = OpdsWorker::for_test(
            None,
            Duration::from_millis(500),
            Box::new(|| Ok(Link::Connected)),
            Timeouts {
                connect: Duration::from_millis(500),
                feed: Duration::from_secs(2),
                download_idle: Duration::from_secs(2),
            },
            None,
            Waker::new(|| {}),
        );
        let mut screen = OpdsScreen::with_worker(&t, bounds, store, worker);

        let (mut toast, mut forced, mut redraw, mut swipe) = (None, Vec::new(), false, None);
        let settle = |screen: &mut OpdsScreen,
                      toast: &mut Option<crate::ui::widgets::Toast>,
                      forced: &mut Vec<crate::platform::Update>,
                      redraw: &mut bool,
                      swipe: &mut Option<crate::platform::TurnDirection>| {
            let started = Instant::now();
            while screen.busy() {
                assert!(started.elapsed() < Duration::from_secs(5), "screen stayed busy");
                let mut e = cx(&t, bounds, toast, forced, redraw, swipe);
                screen.on_background(&mut e);
                std::thread::sleep(Duration::from_millis(10));
            }
            let mut e = cx(&t, bounds, toast, forced, redraw, swipe);
            screen.on_background(&mut e);
        };

        // Root feed loads automatically when one catalog is configured.
        settle(&mut screen, &mut toast, &mut forced, &mut redraw, &mut swipe);
        assert_eq!(screen.top.title, "Kaza Books");
        assert_eq!(screen.row_kinds, vec![RowKind::Entry(0)]);

        // Tap "New Books" navigation entry -> pushes sub-feed.
        let row0 = screen.list.row_rect(0).center();
        {
            let mut e = cx(&t, bounds, &mut toast, &mut forced, &mut redraw, &mut swipe);
            assert!(matches!(tap(&mut screen, row0, &mut e), Action::None));
        }
        settle(&mut screen, &mut toast, &mut forced, &mut redraw, &mut swipe);
        assert_eq!(screen.top.title, "New Books");
        assert_eq!(screen.history.len(), 2);

        // Tap "Dune" acquisition entry -> downloads EPUB and marks it Downloaded.
        let book_row = screen.list.row_rect(0).center();
        {
            let mut e = cx(&t, bounds, &mut toast, &mut forced, &mut redraw, &mut swipe);
            tap(&mut screen, book_row, &mut e);
        }
        settle(&mut screen, &mut toast, &mut forced, &mut redraw, &mut swipe);
        assert_eq!(std::fs::read(books.join("Dune - Frank Herbert.epub")).unwrap(), epub);
        assert_eq!(screen.list.rows[0].value.as_deref(), Some("Downloaded"));

        // Back pops to root feed; second Back exits the screen.
        let back_pt = Point::new(t.margin + t.target / 2, t.top_bar / 2);
        {
            let mut e = cx(&t, bounds, &mut toast, &mut forced, &mut redraw, &mut swipe);
            assert!(matches!(tap(&mut screen, back_pt, &mut e), Action::None));
        }
        assert_eq!(screen.top.title, "Kaza Books");
        {
            let mut e = cx(&t, bounds, &mut toast, &mut forced, &mut redraw, &mut swipe);
            assert!(matches!(tap(&mut screen, back_pt, &mut e), Action::Pop));
        }
    }
}
