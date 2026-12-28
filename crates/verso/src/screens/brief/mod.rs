//! Morning Brief screen: paginated, high-contrast daily briefing grouped by
//! section, with manual on-demand refresh, local offline caching, read-state
//! tracking, and direct handoff to Verso's native Markdown reader.

mod layout;

use std::collections::HashSet;
use std::time::{Duration, Instant};

use layout::{PageRow, is_alert, paginate};

use crate::app_store::Store;
use crate::brief::model::{BriefItem, CachedBrief, ReadState, Severity, format_iso_short};
use crate::brief::worker::{BriefReply, BriefSnapshot, BriefWorker};
use crate::brief::{book_for_article, cache};
use crate::gfx::{HAlign, Icon, TextStyle, Weight};
use crate::i18n::L10n;
use crate::platform::{KeyAction, RefreshMode};
use crate::screens::settings::PageId;
use crate::screens::{Action, EventCx, Screen};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{FILL, INK, INK_FILL, INK2, INK3, LINE, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::{BusyDots, Button, ButtonKind, IconButton, Pager, PagerEvent, TopBar};
use verso_core::device::Waker;
use verso_core::geom::{Point, Rect};

const BUSY_STEP: Duration = Duration::from_millis(350);

pub struct BriefScreen {
    screen: Rect,
    store: Store,
    worker: BriefWorker,
    top: TopBar,
    refresh_btn: IconButton,
    settings_btn: Button,
    pager: Pager,
    content_area: Rect,
    status_rect: Rect,

    cached: Option<CachedBrief>,
    read_state: ReadState,
    cached_articles: HashSet<String>,
    pages: Vec<Vec<PageRow>>,
    item_presses: Vec<Press>,

    loading_cache: bool,
    refreshing: bool,
    opening_item_id: Option<String>,
    pending_open: Option<verso_core::library::Book>,
    busy_dots: BusyDots,
    busy_at: Option<Instant>,
    page_turns: u32,
}

impl BriefScreen {
    pub fn new(t: &Theme, screen: Rect, store: Store, waker: Waker) -> Self {
        let l10n = store.l10n();
        let mut top = TopBar::new(l10n.t("brief-title"), true);
        top.show_battery = false;
        top.place(screen, t);

        let mut refresh_btn = IconButton::new(Icon::Refresh);
        let rx = screen.right() - t.margin - t.target / 2 + t.mm(2.0);
        refresh_btn.place_at(Point::new(rx, top.rect().center().y), t);
        top.trailing = screen.right() - refresh_btn.rect().x + t.mm(4.0);

        let status_h = t.mm(7.0);
        let status_rect =
            Rect::new(screen.x + t.margin, top.rect().bottom() + t.mm(1.0), screen.w - 2 * t.margin, status_h);

        let pager_h = t.target + t.mm(2.0);
        let pager_rect =
            Rect::new(screen.x + t.margin, screen.bottom() - t.margin / 2 - pager_h, screen.w - 2 * t.margin, pager_h);
        let mut pager = Pager::new(1);
        pager.place(pager_rect, t);

        let content_top = status_rect.bottom() + t.mm(1.0);
        let content_area = Rect::new(
            screen.x + t.margin,
            content_top,
            screen.w - 2 * t.margin,
            (pager_rect.y - t.mm(1.5) - content_top).max(1),
        );

        let mut settings_btn = Button::new(l10n.t("brief-open-settings"), ButtonKind::Secondary);
        let btn_w = t.mm(52.0).min(content_area.w);
        settings_btn.place(
            Rect::new(content_area.center().x - btn_w / 2, content_area.center().y + t.mm(8.0), btn_w, t.button_h),
            t,
        );

        let worker = BriefWorker::new(store.root().to_path_buf(), store.wifi(), waker);
        worker.load_cached();

        Self {
            screen,
            store,
            worker,
            top,
            refresh_btn,
            settings_btn,
            pager,
            content_area,
            status_rect,
            cached: None,
            read_state: ReadState::default(),
            cached_articles: HashSet::new(),
            pages: vec![Vec::new()],
            item_presses: Vec::new(),
            loading_cache: true,
            refreshing: false,
            opening_item_id: None,
            pending_open: None,
            busy_dots: BusyDots::default(),
            busy_at: None,
            page_turns: 0,
        }
    }

    fn rebuild_pages(&mut self, t: &Theme) {
        self.pages = match &self.cached {
            Some(c) => paginate(&c.index, self.content_area, t),
            None => vec![Vec::new()],
        };
        let count = self.pages.len().max(1);
        let page = self.pager.page.min(count - 1);
        self.pager.set(page, count);
        self.sync_presses();
    }

    fn sync_presses(&mut self) {
        let len = self.pages.get(self.pager.page).map_or(0, Vec::len);
        self.item_presses = vec![Press::default(); len];
    }

    fn start_refresh(&mut self, cx: &mut EventCx) {
        if self.refreshing {
            return;
        }
        let s = self.store.settings();
        let Some(url) = s.brief.normalized_url() else {
            cx.toast(cx.l10n.t("brief-not-configured"), None);
            return;
        };
        self.refreshing = true;
        self.busy_at = Some(cx.now + BUSY_STEP);
        self.worker.refresh(url, s.wifi_auto);
        cx.redraw();
    }

    fn apply_snapshot(&mut self, snapshot: BriefSnapshot, t: &Theme) {
        self.cached = snapshot.cached;
        self.read_state = snapshot.read_state;
        self.cached_articles = snapshot.cached_articles;
        self.rebuild_pages(t);
    }

    fn open_article(&mut self, item: &BriefItem, cx: &mut EventCx) -> Action {
        if self.read_state.mark_read(&item.id) {
            self.worker.save_read_state(self.read_state.clone());
        }
        if let Some(path) = cache::article_path(&self.store.root(), &item.id)
            && path.is_file()
        {
            return Action::OpenBriefArticle(Box::new(book_for_article(item, path)));
        }
        let s = self.store.settings();
        let Some(url) = s.brief.normalized_url() else {
            cx.toast(cx.l10n.t("brief-not-configured"), None);
            return Action::None;
        };
        self.opening_item_id = Some(item.id.clone());
        self.busy_at = Some(cx.now + BUSY_STEP);
        self.worker.fetch_article(url, item.clone(), s.wifi_auto);
        cx.redraw();
        Action::None
    }

    fn go_page(&mut self, page: usize, cx: &mut EventCx) {
        if page >= self.pages.len() {
            return;
        }
        self.pager.set(page, self.pages.len().max(1));
        self.sync_presses();
        self.page_turns = self.page_turns.wrapping_add(1);
        let flash = self.store.settings().screen_flash;
        let mode = if flash > 0 && self.page_turns.is_multiple_of(flash) { RefreshMode::Full } else { RefreshMode::Ui };
        cx.refresh(self.content_area, mode);
        cx.redraw();
    }

    fn status_line(&self, l10n: L10n) -> String {
        if self.refreshing {
            return l10n.t("brief-refreshing").into_owned();
        }
        if self.opening_item_id.is_some() {
            return l10n.t("brief-loading-article").into_owned();
        }
        if let Some(cached) = &self.cached {
            let when = format_iso_short(&cached.index.generated_at);
            return l10n.fmt("brief-updated", &[("when", when.into())]);
        }
        let s = self.store.settings();
        match s.brief.normalized_url() {
            Some(url) => {
                url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")).unwrap_or(&url).to_owned()
            }
            None => l10n.t("brief-not-configured").into_owned(),
        }
    }

    fn draw_row(&self, row: &PageRow, pressed: bool, cx: &mut DrawCx) {
        let t = cx.theme;
        match row {
            PageRow::SectionHeader { title, rect } => {
                let label_rect = Rect::new(rect.x, rect.y + t.mm(1.0), rect.w, rect.h - t.mm(2.0));
                cx.section_label(title, label_rect);
                cx.hline(rect.bottom() - t.hairline, rect.x, rect.right(), t.border, INK);
            }
            PageRow::Item { item, rect } => {
                if pressed {
                    cx.fill(*rect, INK_FILL);
                }
                let read = self.read_state.is_read(&item.id);
                let alert = is_alert(item);
                let mut left_x = rect.x;
                if alert {
                    let bar_w = if item.severity == Some(Severity::Critical) { t.mm(1.3) } else { t.mm(0.8) };
                    let bar_rect = Rect::new(rect.x, rect.y + t.mm(1.5), bar_w, (rect.h - t.mm(3.0)).max(1));
                    cx.fill(bar_rect, if read { INK3 } else { INK });
                    left_x += bar_w + t.mm(2.0);
                } else if !read {
                    // Subtle unread dot on the left margin.
                    let dot = t.mm(1.6).max(3);
                    let dot_rect = Rect::new(rect.x + t.mm(0.4), rect.y + t.mm(3.2), dot, dot);
                    cx.canvas.fill_rounded_rect(dot_rect, dot as f32 / 2.0, INK);
                    left_x += dot + t.mm(2.2);
                } else {
                    left_x += t.mm(3.8);
                }

                let inner_w = (rect.right() - left_x).max(1);
                let pad_y = t.mm(1.5);
                let meta_h = t.mm(4.5);
                let title_h = t.mm(6.0);

                // Top meta row: optional severity badge + source · timestamp (+ Read badge)
                let mut meta_x = left_x;
                let meta_y = rect.y + pad_y;
                if let Some(sev @ (Severity::Critical | Severity::High)) = item.severity {
                    let badge_text = match sev {
                        Severity::Critical => cx.l10n.t("brief-severity-critical"),
                        Severity::High => cx.l10n.t("brief-severity-high"),
                        Severity::Info => unreachable!(),
                    };
                    let badge_style = TextStyle {
                        weight: Weight::SemiBold,
                        gray: if sev == Severity::Critical { PAPER } else { INK },
                        ..t.caption
                    };
                    let (bw, _) = cx.text.measure(&badge_text, badge_style, None);
                    let pad_x = t.mm(1.6);
                    let badge_w = (bw.ceil() as i32 + 2 * pad_x).min(inner_w / 2);
                    let badge_rect = Rect::new(meta_x, meta_y, badge_w, meta_h);
                    if sev == Severity::Critical {
                        cx.canvas.fill_rounded_rect(badge_rect, t.mm(0.8) as f32, if read { INK3 } else { INK });
                    } else {
                        cx.canvas.fill_rounded_rect(badge_rect, t.mm(0.8) as f32, FILL);
                        cx.canvas.stroke_rounded_rect(
                            badge_rect,
                            t.mm(0.8) as f32,
                            t.hairline.max(1) as f32,
                            if read { INK3 } else { INK },
                        );
                    }
                    cx.line(&badge_text, badge_style, badge_rect, HAlign::Center);
                    meta_x += badge_w + t.mm(2.0);
                }

                let when = format_iso_short(&item.published_at);
                let meta_text = if item.source.is_empty() {
                    when
                } else if when.is_empty() {
                    item.source.clone()
                } else {
                    format!("{} · {}", item.source, when)
                };
                let meta_style = TextStyle { gray: if read { INK3 } else { INK2 }, ..t.caption };
                let meta_rect = Rect::new(meta_x, meta_y, (rect.right() - meta_x).max(1), meta_h);
                cx.line(&meta_text, meta_style, meta_rect, HAlign::Left);

                // Title line
                let title_y = meta_y + meta_h + t.mm(0.4);
                let title_style = TextStyle {
                    weight: if read { Weight::Regular } else { Weight::SemiBold },
                    gray: if read { INK2 } else { INK },
                    ..t.body
                };
                let title_rect = Rect::new(left_x, title_y, inner_w, title_h);
                cx.line(&item.title, title_style, title_rect, HAlign::Left);

                // Optional 1-2 line summary
                if !item.summary.trim().is_empty() {
                    let sum_y = title_y + title_h + t.mm(0.3);
                    let sum_h = (rect.bottom() - t.mm(1.2) - sum_y).max(0);
                    if sum_h >= t.mm(4.0) {
                        let sum_style = TextStyle { gray: if read { INK3 } else { INK2 }, ..t.small };
                        let sum_rect = Rect::new(left_x, sum_y, inner_w, sum_h);
                        cx.paragraph(&item.summary, sum_style, sum_rect, HAlign::Left);
                    }
                }

                // Bottom hairline divider
                cx.hline(rect.bottom() - t.hairline, rect.x, rect.right(), t.hairline, LINE);
            }
        }
    }
}

impl Screen for BriefScreen {
    fn allows_top_drawer(&self) -> bool {
        true
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        cx.fill(self.screen, PAPER);
        self.top.draw(cx);
        self.refresh_btn.enabled = !self.refreshing && self.store.settings().brief.normalized_url().is_some();
        self.refresh_btn.draw(cx);

        // Status strip under the top bar
        let status = self.status_line(cx.l10n);
        let status_style = TextStyle { gray: INK2, ..t.small };
        if self.refreshing || self.opening_item_id.is_some() {
            let text = format!("{status}{}", self.busy_dots.dots());
            cx.line(&text, status_style, self.status_rect, HAlign::Left);
        } else {
            cx.line(&status, status_style, self.status_rect, HAlign::Left);
        }
        cx.hline(self.status_rect.bottom(), self.screen.x, self.screen.right(), t.hairline, LINE);

        let has_url = self.store.settings().brief.normalized_url().is_some();
        match &self.cached {
            Some(c) if c.index.total_items() > 0 => {
                if let Some(rows) = self.pages.get(self.pager.page) {
                    for (idx, row) in rows.iter().enumerate() {
                        let pressed = self.item_presses.get(idx).is_some_and(Press::is_down);
                        self.draw_row(row, pressed, cx);
                    }
                }
                if self.pager.visible() {
                    self.pager.draw(cx);
                }
            }
            Some(_) => {
                let msg = cx.l10n.t("brief-empty-sections");
                let rect = Rect::new(
                    self.content_area.x,
                    self.content_area.center().y - t.mm(6.0),
                    self.content_area.w,
                    t.mm(12.0),
                );
                cx.line(&msg, TextStyle { gray: INK2, ..t.body }, rect, HAlign::Center);
            }
            None if !self.loading_cache => {
                let title = if has_url { cx.l10n.t("brief-offline-empty") } else { cx.l10n.t("brief-not-configured") };
                let hint = if has_url { Some(cx.l10n.t("brief-offline-hint")) } else { None };
                let title_rect = Rect::new(
                    self.content_area.x,
                    self.content_area.center().y - t.mm(12.0),
                    self.content_area.w,
                    t.mm(8.0),
                );
                cx.line(&title, t.heading, title_rect, HAlign::Center);
                if let Some(h) = hint {
                    let hint_rect = Rect::new(
                        self.content_area.x,
                        self.content_area.center().y - t.mm(2.0),
                        self.content_area.w,
                        t.mm(14.0),
                    );
                    cx.paragraph(&h, TextStyle { gray: INK2, ..t.body }, hint_rect, HAlign::Center);
                } else {
                    self.settings_btn.draw(cx);
                }
            }
            None => {}
        }
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let was_pressed = (self.top.is_pressed(), self.refresh_btn.is_pressed());
        if self.top.on_gesture(&g) {
            return Action::Pop;
        }
        if self.refresh_btn.on_gesture(&g) {
            self.start_refresh(cx);
            return Action::None;
        }
        if self.cached.is_none()
            && self.store.settings().brief.normalized_url().is_none()
            && self.settings_btn.on_gesture(&g)
        {
            return Action::OpenSettings(Some(PageId::MorningBrief));
        }
        if self.pager.visible()
            && let Some(PagerEvent::Changed(page)) = self.pager.on_gesture(&g)
        {
            self.go_page(page, cx);
            return Action::None;
        }
        if (self.top.is_pressed(), self.refresh_btn.is_pressed()) != was_pressed {
            cx.redraw();
        }
        if let Gesture::Swipe { dir: dir @ (Direction::Left | Direction::Right), .. } = g
            && let Some(page) = self.pager.on_swipe(dir)
        {
            self.go_page(page, cx);
            return Action::None;
        }
        // Item row taps
        let mut tapped_item: Option<BriefItem> = None;
        if let Some(rows) = self.pages.get(self.pager.page) {
            for (idx, row) in rows.iter().enumerate() {
                let PageRow::Item { item, rect } = row else { continue };
                let Some(press) = self.item_presses.get_mut(idx) else { continue };
                let was_down = press.is_down();
                if let Some(PressEvent::Tap) = press.on_gesture(&g, *rect) {
                    tapped_item = Some(item.clone());
                    cx.redraw();
                } else if press.is_down() != was_down {
                    cx.redraw();
                }
            }
        }
        if let Some(item) = tapped_item {
            return self.open_article(&item, cx);
        }
        Action::None
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        if let Some(page) = self.pager.on_key(key) {
            self.go_page(page, cx);
        }
        Action::None
    }

    fn busy(&self) -> bool {
        self.loading_cache || self.refreshing || self.opening_item_id.is_some() || self.pending_open.is_some()
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let replies = self.worker.take_replies();
        for reply in replies {
            match reply {
                BriefReply::Loaded(snapshot) => {
                    self.loading_cache = false;
                    self.apply_snapshot(snapshot, cx.theme);
                    cx.redraw();
                }
                BriefReply::Refreshed { snapshot, prefetch_failed } => {
                    self.refreshing = false;
                    self.busy_at = None;
                    let total = snapshot.cached.as_ref().map_or(0, |c| c.index.total_items());
                    self.apply_snapshot(snapshot, cx.theme);
                    let msg = if prefetch_failed > 0 {
                        cx.l10n.fmt(
                            "brief-toast-refreshed-partial",
                            &[("count", total.into()), ("failed", prefetch_failed.into())],
                        )
                    } else {
                        cx.l10n.fmt("brief-toast-refreshed", &[("count", total.into())])
                    };
                    cx.toast(msg, None);
                    cx.refresh(self.content_area, RefreshMode::Clean);
                    cx.redraw();
                }
                BriefReply::RefreshFailed(err) => {
                    self.refreshing = false;
                    self.busy_at = None;
                    cx.toast(err.message(cx.l10n), None);
                    cx.redraw();
                }
                BriefReply::ArticleReady { item, path } => {
                    self.opening_item_id = None;
                    self.cached_articles.insert(item.id.clone());
                    self.pending_open = Some(book_for_article(&item, path));
                    self.busy_at = Some(cx.now);
                    cx.redraw();
                }
                BriefReply::ArticleFailed(error) => {
                    self.opening_item_id = None;
                    self.busy_at = None;
                    cx.toast(error.message(cx.l10n), None);
                    cx.redraw();
                }
            }
        }
    }

    fn on_return(&mut self, cx: &mut EventCx) {
        // Reload cache/read state in case Settings cleared it or article was read.
        self.worker.load_cached();
        cx.refresh(self.screen, RefreshMode::Clean);
        cx.redraw();
    }

    fn deadline(&self) -> Option<Instant> {
        self.busy_at
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if let Some(book) = self.pending_open.take() {
            if !self.refreshing && self.opening_item_id.is_none() {
                self.busy_at = None;
            }
            return Action::OpenBriefArticle(Box::new(book));
        }
        if let Some(at) = self.busy_at
            && cx.now >= at
        {
            if self.refreshing || self.opening_item_id.is_some() {
                self.busy_dots.ensure_started(cx.now);
                self.busy_at = Some(cx.now + BUSY_STEP);
                cx.redraw();
            } else {
                self.busy_dots.stop();
                self.busy_at = None;
            }
        }
        Action::None
    }
}
