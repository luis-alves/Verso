//! Settings → Wi-Fi & transfer → Morning Brief: base URL, connection test
//! (`GET /status`), on-demand server rebuild (`POST /refresh`), and clearing
//! the local offline cache.

use std::sync::{Arc, Mutex};

use crate::app_store::Settings;
use crate::brief::client::{self, BriefError};
use crate::brief::model::{BriefStatus, RefreshReply, format_iso_short};
use crate::brief::worker::ensure_wifi;
use crate::brief::{PLACEHOLDER_URL, cache, normalize_base_url};
use crate::i18n::L10n;
use crate::platform::TextInput;
use crate::screens::brief::BriefScreen;
use crate::screens::{Action, EventCx};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::ButtonKind;
use verso_core::geom::Rect;
use verso_core::lock::MutexExt;

use super::input_panel::{InputPanel, PanelEvent};
use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{Env, PageId, save};

pub(super) fn summary(s: &Settings, l10n: L10n) -> String {
    match s.brief.normalized_url() {
        Some(url) => url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")).unwrap_or(&url).to_owned(),
        None => l10n.t("brief-url-not-set").into_owned(),
    }
}

#[derive(Clone, Debug)]
enum TestState {
    Idle,
    Testing,
    Ok(BriefStatus),
    Failed(BriefError),
}

#[derive(Clone, Debug)]
enum RebuildState {
    Idle,
    Running,
    Done(Result<RefreshReply, BriefError>),
}

pub(super) struct BriefSettingsPage {
    env: Env,
    screen: Rect,
    editing: Option<InputPanel>,
    test: Arc<Mutex<TestState>>,
    rebuild: Arc<Mutex<RebuildState>>,
}

impl BriefSettingsPage {
    pub(super) fn new(screen: Rect, env: Env) -> Self {
        Self {
            env,
            screen,
            editing: None,
            test: Arc::new(Mutex::new(TestState::Idle)),
            rebuild: Arc::new(Mutex::new(RebuildState::Idle)),
        }
    }

    fn edit_url(&mut self, t: &Theme, l10n: L10n) {
        let s = self.env.store.settings();
        let mut panel =
            InputPanel::new(t, self.screen, &s.keyboard_layouts, l10n.t("brief-url-label"), PLACEHOLDER_URL, l10n);
        panel.open(t, &s.brief.url, 256);
        self.editing = Some(panel);
    }

    fn save_url(&mut self, cx: &mut EventCx) {
        let Some(panel) = &self.editing else { return };
        let typed = panel.field.value().trim();
        let value = if typed.is_empty() {
            String::new()
        } else if let Some(norm) = normalize_base_url(typed) {
            norm
        } else {
            cx.toast(cx.l10n.t("brief-err-invalid-url"), None);
            return;
        };
        if save(&self.env.store, cx, "settings-what-brief-url", |s| s.brief.url = value) {
            *self.test.lock_unpoisoned() = TestState::Idle;
            self.editing = None;
        }
    }

    fn start_test(&mut self) {
        let s = self.env.store.settings();
        let Some(url) = s.brief.normalized_url() else {
            *self.test.lock_unpoisoned() = TestState::Failed(BriefError::InvalidUrl);
            return;
        };
        *self.test.lock_unpoisoned() = TestState::Testing;
        let test = self.test.clone();
        let wifi = self.env.store.wifi();
        let waker = self.env.waker.clone();
        let wifi_auto = s.wifi_auto;
        let _ = std::thread::Builder::new().name("verso-brief-test".into()).spawn(move || {
            let outcome = match ensure_wifi(&wifi, wifi_auto) {
                Ok(_hold) => match client::fetch_status(&url) {
                    Ok(status) => TestState::Ok(status),
                    Err(e) => TestState::Failed(e),
                },
                Err(e) => TestState::Failed(e),
            };
            *test.lock_unpoisoned() = outcome;
            waker.wake();
        });
    }

    fn start_rebuild(&mut self) {
        let s = self.env.store.settings();
        let Some(url) = s.brief.normalized_url() else {
            *self.rebuild.lock_unpoisoned() = RebuildState::Done(Err(BriefError::InvalidUrl));
            return;
        };
        *self.rebuild.lock_unpoisoned() = RebuildState::Running;
        let rebuild = self.rebuild.clone();
        let wifi = self.env.store.wifi();
        let waker = self.env.waker.clone();
        let wifi_auto = s.wifi_auto;
        let _ = std::thread::Builder::new().name("verso-brief-rebuild".into()).spawn(move || {
            let outcome = match ensure_wifi(&wifi, wifi_auto) {
                Ok(_hold) => RebuildState::Done(client::trigger_refresh(&url)),
                Err(e) => RebuildState::Done(Err(e)),
            };
            *rebuild.lock_unpoisoned() = outcome;
            waker.wake();
        });
    }

    fn test_note(&self, l10n: L10n) -> String {
        match &*self.test.lock_unpoisoned() {
            TestState::Idle => l10n.t("brief-test-idle").into_owned(),
            TestState::Testing => l10n.t("brief-test-running").into_owned(),
            TestState::Ok(st) => {
                if st.is_building {
                    l10n.t("brief-test-building").into_owned()
                } else {
                    let count = st.total_items();
                    let when = st.generated_at.as_deref().map(format_iso_short).unwrap_or_default();
                    let errs = st.feed_error_count();
                    if errs > 0 {
                        l10n.fmt(
                            "brief-test-ok-errors",
                            &[("count", count.into()), ("when", when.into()), ("errors", errs.into())],
                        )
                    } else {
                        l10n.fmt("brief-test-ok", &[("count", count.into()), ("when", when.into())])
                    }
                }
            }
            TestState::Failed(e) => e.message(l10n),
        }
    }

    fn rebuild_note(&self, l10n: L10n) -> String {
        match &*self.rebuild.lock_unpoisoned() {
            RebuildState::Idle => l10n.t("brief-rebuild-note").into_owned(),
            RebuildState::Running => l10n.t("brief-rebuild-requesting").into_owned(),
            RebuildState::Done(Ok(RefreshReply::Started)) => l10n.t("brief-rebuild-started").into_owned(),
            RebuildState::Done(Ok(RefreshReply::AlreadyRunning)) => l10n.t("brief-rebuild-already").into_owned(),
            RebuildState::Done(Err(e)) => e.message(l10n),
        }
    }
}

impl Page for BriefSettingsPage {
    fn id(&self) -> PageId {
        PageId::MorningBrief
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.env.store.settings();
        let l10n = self.env.store.l10n();
        let testing = matches!(*self.test.lock_unpoisoned(), TestState::Testing);
        let rebuilding = matches!(*self.rebuild.lock_unpoisoned(), RebuildState::Running);
        let has_url = s.brief.normalized_url().is_some();
        vec![
            Section::new(vec![
                Row::button("open", l10n.t("brief-open"), ButtonKind::Primary)
                    .note(l10n.t("brief-open-note"))
                    .keywords(l10n.keywords("brief-kw-open")),
            ]),
            Section::new(vec![
                Row::link("url", l10n.t("brief-url-label"))
                    .value(summary(&s, l10n))
                    .note(l10n.t("brief-url-note"))
                    .keywords(l10n.keywords("brief-kw-url")),
                Row::button("test", l10n.t("brief-test-connection"), ButtonKind::Secondary)
                    .note(self.test_note(l10n))
                    .enabled(has_url && !testing)
                    .keywords(l10n.keywords("brief-kw-test")),
                Row::button("rebuild", l10n.t("brief-rebuild-server"), ButtonKind::Secondary)
                    .note(self.rebuild_note(l10n))
                    .enabled(has_url && !rebuilding)
                    .keywords(l10n.keywords("brief-kw-rebuild")),
            ]),
            Section::new(vec![
                Row::button("clear", l10n.t("brief-clear-cache"), ButtonKind::Secondary)
                    .note(l10n.t("brief-clear-cache-note"))
                    .keywords(l10n.keywords("brief-kw-clear")),
            ]),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("open", RowEvent::Tap) => {
                let (store, waker) = (self.env.store.clone(), self.env.waker.clone());
                return Action::Push(Box::new(BriefScreen::new(cx.theme, cx.screen, store, waker)));
            }
            ("url", RowEvent::Tap) => self.edit_url(cx.theme, cx.l10n),
            ("test", RowEvent::Tap) => self.start_test(),
            ("rebuild", RowEvent::Tap) => self.start_rebuild(),
            ("clear", RowEvent::Tap) => match cache::clear_cache(&self.env.store.root()) {
                Ok(()) => cx.toast(cx.l10n.t("brief-cache-cleared"), None),
                Err(e) => cx.toast(e.to_string(), None),
            },
            _ => {}
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        cx.redraw();
    }

    fn has_overlay(&self) -> bool {
        self.editing.is_some()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(panel) = &mut self.editing {
            panel.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let Some(panel) = &mut self.editing else { return Action::None };
        match panel.on_gesture(g, cx.theme) {
            Some(PanelEvent::Input(TextInput::Submit)) | Some(PanelEvent::Save) => self.save_url(cx),
            Some(PanelEvent::Input(input)) => {
                panel.field.edit(&input);
            }
            Some(PanelEvent::Cancel) => self.editing = None,
            None => {}
        }
        Action::None
    }

    fn on_text_input(&mut self, input: &TextInput, cx: &mut EventCx) -> bool {
        let Some(panel) = &mut self.editing else { return false };
        if matches!(input, TextInput::Submit) {
            self.save_url(cx);
        } else {
            panel.field.edit(input);
        }
        true
    }
}
