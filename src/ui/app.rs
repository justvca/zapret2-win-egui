use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use eframe::egui;
use egui::Context;

use crate::core::{
    assets, autostart, diagnostics, dpi, service,
    settings::{IpsetMode, Settings},
    strategies::Strategy,
    targets,
    tester::{self, StrategyReport},
    AppPaths,
};
use crate::single_instance::SingleInstance;

use super::style;
use super::views;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Settings,
    Tests,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Ok,
    Error,
    Info,
}

/// How long a toast stays on screen before it is dismissed automatically.
pub const TOAST_LIFETIME: Duration = Duration::from_millis(3500);

static TOAST_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_toast_id() -> u64 {
    TOAST_SEQ.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TestKind {
    /// HTTP/ping checks from `utils/targets.txt`.
    #[default]
    Standard,
    /// DPI-checkers TCP 16-20 freeze suite.
    Dpi,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestState {
    pub running: bool,
    pub cancel_requested: bool,
    pub current: usize,
    pub total: usize,
    pub progress_current: usize,
    pub progress_total: usize,
    pub current_name: String,
    pub reports: Vec<StrategyReport>,
    pub dpi_reports: Vec<dpi::DpiReport>,
    pub kind: TestKind,
    pub started_at: String,
}

impl Default for TestState {
    fn default() -> Self {
        Self {
            running: false,
            cancel_requested: false,
            current: 0,
            total: 0,
            progress_current: 0,
            progress_total: 0,
            current_name: String::new(),
            reports: Vec::new(),
            dpi_reports: Vec::new(),
            kind: TestKind::Standard,
            started_at: String::new(),
        }
    }
}

impl TestState {
    /// Restores the results of the previous test run so the "Тесты и
    /// диагностика" tab shows them immediately after launch.
    pub fn from_last_run(paths: &AppPaths) -> Self {
        let Some(run) = tester::TestRun::load(paths) else {
            return Self::default();
        };
        let total = run.results.len();
        Self {
            running: false,
            cancel_requested: false,
            current: total,
            total,
            progress_current: total,
            progress_total: total,
            current_name: "Последний запуск".to_string(),
            reports: run.results,
            dpi_reports: Vec::new(),
            kind: TestKind::Standard,
            started_at: run.started_at,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestRequest {
    pub only_selected: bool,
    pub kind: TestKind,
}

#[derive(Debug, Clone)]
pub enum DetailsModal {
    Standard(tester::StrategyReport),
    Dpi(dpi::DpiReport),
}

/// Mutable state shared between the egui render pass and the asynchronous
/// worker tasks. Every field is updated under a single short-lived mutex lock.
pub struct UiState {
    pub tab: Tab,
    pub settings: Settings,
    pub strategies: Vec<Strategy>,
    pub status: service::StatusSnapshot,
    pub ipset: IpsetMode,
    pub fakes: Vec<String>,
    pub discord_fake: Option<String>,
    pub game_fake: Option<String>,
    pub toast: Option<Toast>,
    pub logs: Vec<String>,
    /// True after a setting that changes the service command line was edited.
    pub settings_dirty: bool,
    pub diag: Vec<diagnostics::DiagItem>,
    /// Diagnostics results are shown only after the user explicitly opens them.
    pub diag_open: bool,
    pub diag_busy: bool,
    pub conflicts_busy: bool,
    pub update_busy: bool,
    pub hosts_busy: bool,
    pub service_busy: bool,
    pub autostart_enabled: bool,
    pub autostart_busy: bool,
    pub tester: TestState,
    pub details: Option<DetailsModal>,
    pub test_only_selected: bool,
    pub test_kind: TestKind,
}

impl UiState {
    pub fn show_toast(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.toast = Some(Toast {
            id: next_toast_id(),
            kind,
            text: text.into(),
        });
    }

    pub fn add_log(&mut self, text: impl Into<String>) {
        let text = capitalize_log_line(&text.into());
        self.logs.push(text);
        if self.logs.len() > 180 {
            let drop = self.logs.len() - 180;
            self.logs.drain(0..drop);
        }
    }

    pub fn mark_dirty(&mut self) {
        self.settings_dirty = true;
    }

    pub fn persist(&mut self, paths: &AppPaths) {
        let settings = self.settings.clone();
        if let Err(err) = settings.save(paths) {
            self.show_toast(
                ToastKind::Error,
                format!("Не удалось сохранить настройки: {err}"),
            );
            return;
        }
        if let Err(err) = assets::sync_game_filter_flag(paths, &settings) {
            self.show_toast(
                ToastKind::Error,
                format!("Не удалось обновить game_filter.enabled: {err}"),
            );
        }
        if let Err(err) = assets::sync_youtube_ws_flag(paths, &settings) {
            self.show_toast(
                ToastKind::Error,
                format!("Не удалось обновить youtube_ws.enabled: {err}"),
            );
        }
    }

    pub fn selected_strategy(&self) -> Option<Strategy> {
        selected_strategy(&self.settings, &self.strategies)
    }
}

/// Event-log lines are displayed as sentence-like phrases: capitalise the
/// first character (including Cyrillic) of messages coming from the core.
fn capitalize_log_line(line: &str) -> String {
    let mut chars = line.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out: String = first.to_uppercase().collect();
    out.push_str(chars.as_str());
    out
}

pub fn selected_strategy(settings: &Settings, strategies: &[Strategy]) -> Option<Strategy> {
    settings
        .strategy
        .as_deref()
        .and_then(|id| strategies.iter().find(|strategy| strategy.id == id))
        .cloned()
        .or_else(|| strategies.first().cloned())
}

pub type SharedState = Arc<Mutex<UiState>>;

fn lock_state(state: &SharedState) -> MutexGuard<'_, UiState> {
    state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub enum Action {
    InstallService,
    DeleteService,
    StartTest(TestRequest),
    UpdateLists,
    UpdateHosts,
    RunDiagnostics,
    FixTimestamps,
    ClearDiscordCache,
    StopConflicts,
    SetAutostart(bool),
}

pub struct App {
    state: SharedState,
    paths: AppPaths,
    runtime: tokio::runtime::Runtime,
    ctx: Context,
    toast_deadline: Option<(u64, Instant)>,
    _single_instance: SingleInstance,
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        paths: AppPaths,
        single_instance: SingleInstance,
    ) -> Self {
        style::configure(&cc.egui_ctx);

        let mut initial_settings = Settings::load(&paths);
        initial_settings.ipset_mode = assets::ipset_mode(&paths);
        initial_settings.sanitize();

        let strategies = crate::core::strategies::discover(&paths);
        let status = service::snapshot();
        let autostart_enabled = autostart::is_enabled();
        let ipset = assets::ipset_mode(&paths);
        let fakes = assets::list_fakes(&paths);
        let discord_fake = assets::current_fake(&paths, assets::FakeKind::Discord);
        let game_fake = assets::current_fake(&paths, assets::FakeKind::Game);
        let tester = TestState::from_last_run(&paths);
        let logs = vec![format!("Zapret 2 GUI запущен · {}", paths.root.display())];

        let state = Arc::new(Mutex::new(UiState {
            tab: Tab::Dashboard,
            settings: initial_settings,
            strategies,
            status,
            ipset,
            fakes,
            discord_fake,
            game_fake,
            toast: None,
            logs,
            settings_dirty: false,
            diag: Vec::new(),
            diag_open: false,
            diag_busy: false,
            conflicts_busy: false,
            update_busy: false,
            hosts_busy: false,
            service_busy: false,
            autostart_enabled,
            autostart_busy: false,
            tester,
            details: None,
            test_only_selected: false,
            test_kind: TestKind::Standard,
        }));

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("zapret2-async")
            .build()
            .expect("не удалось создать tokio runtime");

        let app = Self {
            state,
            paths,
            runtime,
            ctx: cc.egui_ctx.clone(),
            toast_deadline: None,
            _single_instance: single_instance,
        };

        let status_state = app.state.clone();
        let status_ctx = app.ctx.clone();
        let status_paths = app.paths.clone();
        app.runtime.spawn(async move {
            status_loop(status_state, status_ctx, status_paths).await;
        });

        app
    }

    fn update_toast(&mut self) {
        let current_id = lock_state(&self.state).toast.as_ref().map(|toast| toast.id);
        match current_id {
            Some(id) => match self.toast_deadline {
                Some((shown_id, shown_at)) if shown_id == id => {
                    if shown_at.elapsed() >= TOAST_LIFETIME {
                        lock_state(&self.state).toast = None;
                        self.toast_deadline = None;
                    }
                }
                _ => self.toast_deadline = Some((id, Instant::now())),
            },
            None => self.toast_deadline = None,
        }
    }

    fn handle_action(&mut self, ctx: &Context, action: Action) {
        match action {
            Action::InstallService => self.spawn_install_service(ctx),
            Action::DeleteService => self.spawn_delete_service(ctx),
            Action::StartTest(request) => {
                let state = self.state.clone();
                let paths = self.paths.clone();
                let ctx = ctx.clone();
                self.runtime.spawn(async move {
                    run_strategy_test(state, paths, ctx, request).await;
                });
            }
            Action::UpdateLists => self.spawn_update_lists(ctx),
            Action::UpdateHosts => self.spawn_update_hosts(ctx),
            Action::RunDiagnostics => self.spawn_run_diagnostics(ctx),
            Action::FixTimestamps => self.spawn_fix_timestamps(ctx),
            Action::ClearDiscordCache => self.spawn_clear_discord_cache(ctx),
            Action::StopConflicts => self.spawn_stop_conflicts(ctx),
            Action::SetAutostart(enabled) => self.spawn_set_autostart(ctx, enabled),
        }
    }

    fn spawn_set_autostart(&mut self, ctx: &Context, enabled: bool) {
        {
            let mut st = lock_state(&self.state);
            if st.autostart_busy {
                return;
            }
            st.autostart_busy = true;
        }
        let state = self.state.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(move || autostart::set_enabled(enabled)).await;
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(Ok(())) => {
                        st.autostart_enabled = enabled;
                        let message = if enabled {
                            "Автозапуск включён"
                        } else {
                            "Автозапуск выключен"
                        };
                        st.add_log(message);
                        st.show_toast(ToastKind::Ok, message);
                    }
                    Ok(Err(err)) => {
                        let message = format!("Не удалось изменить автозапуск: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                    Err(err) => {
                        let message = format!("Задача изменения автозапуска: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                }
                st.autostart_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_install_service(&mut self, ctx: &Context) {
        let (settings, strategies, busy) = {
            let st = lock_state(&self.state);
            (st.settings.clone(), st.strategies.clone(), st.service_busy)
        };
        if busy {
            return;
        }
        let Some(strategy) = selected_strategy(&settings, &strategies) else {
            lock_state(&self.state).show_toast(ToastKind::Error, "Сначала выберите стратегию");
            ctx.request_repaint();
            return;
        };
        lock_state(&self.state).service_busy = true;

        let state = self.state.clone();
        let paths = self.paths.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(move || -> anyhow::Result<String> {
                assets::apply_ipset(&paths, settings.ipset_mode)?;
                assets::sync_game_filter_flag(&paths, &settings)?;
                assets::sync_youtube_ws_flag(&paths, &settings)?;
                service::install(&paths, &strategy, &settings)
            })
            .await;
            let snapshot = tokio::task::spawn_blocking(service::snapshot).await.ok();

            {
                let mut st = lock_state(&state);
                match result {
                    Ok(Ok(message)) => {
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Ok, message);
                        st.settings_dirty = false;
                    }
                    Ok(Err(err)) => {
                        let message = format!("Не удалось установить или обновить службу: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                    Err(err) => {
                        let message =
                            format!("Задача установки службы завершилась с ошибкой: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                }
                if let Some(snapshot) = snapshot {
                    st.status = snapshot;
                }
                st.service_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_delete_service(&mut self, ctx: &Context) {
        {
            let mut st = lock_state(&self.state);
            if st.service_busy {
                return;
            }
            st.service_busy = true;
        }
        let state = self.state.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(service::delete_service).await;
            let snapshot = tokio::task::spawn_blocking(service::snapshot).await.ok();
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(Ok(())) => {
                        let message = "Служба остановлена и удалена".to_string();
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Ok, message);
                    }
                    Ok(Err(err)) => {
                        let message = format!("Не удалось удалить службу: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                    Err(err) => {
                        let message =
                            format!("Задача удаления службы завершилась с ошибкой: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                }
                if let Some(snapshot) = snapshot {
                    st.status = snapshot;
                }
                st.service_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_update_lists(&mut self, ctx: &Context) {
        {
            let mut st = lock_state(&self.state);
            if st.update_busy {
                return;
            }
            st.update_busy = true;
        }
        let state = self.state.clone();
        let paths = self.paths.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(60))
                .user_agent("zapret2-gui/0.1")
                .build();
            let result = match client {
                Ok(client) => assets::update_all(&client, &paths).await,
                Err(err) => Err(anyhow::anyhow!("HTTP-клиент: {err}")),
            };
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(lines) => {
                        st.ipset = assets::ipset_mode(&paths);
                        let message = lines.join(" · ");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Ok, message);
                    }
                    Err(err) => {
                        let message = format!("Не удалось обновить списки: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                }
                st.update_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_update_hosts(&mut self, ctx: &Context) {
        {
            let mut st = lock_state(&self.state);
            if st.hosts_busy {
                return;
            }
            st.hosts_busy = true;
        }
        let state = self.state.clone();
        let paths = self.paths.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(60))
                .user_agent("zapret2-gui/0.1")
                .build();
            let result = match client {
                Ok(client) => assets::update_hosts(&client, &paths).await,
                Err(err) => Err(anyhow::anyhow!("HTTP-клиент: {err}")),
            };
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(message) => {
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Ok, message);
                    }
                    Err(err) => {
                        let message = format!("Не удалось обновить файл hosts: {err}");
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Error, message);
                    }
                }
                st.hosts_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_run_diagnostics(&mut self, ctx: &Context) {
        {
            let mut st = lock_state(&self.state);
            if st.diag_busy || st.conflicts_busy {
                return;
            }
            if st.diag_open {
                st.diag_open = false;
                drop(st);
                ctx.request_repaint();
                return;
            }
            st.diag_open = true;
            st.diag_busy = true;
        }
        let state = self.state.clone();
        let paths = self.paths.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(move || diagnostics::run(&paths)).await;
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(items) => {
                        let errors = items
                            .iter()
                            .filter(|item| item.status == diagnostics::CheckStatus::Error)
                            .count();
                        st.diag = items;
                        let message = if errors == 0 {
                            "Диагностика завершена: критических проблем не найдено".to_string()
                        } else {
                            format!("Диагностика завершена: критических проблем — {errors}")
                        };
                        st.add_log(message.clone());
                        st.show_toast(ToastKind::Info, message);
                    }
                    Err(_) => {
                        st.show_toast(ToastKind::Error, "Задача диагностики завершилась с ошибкой");
                    }
                }
                st.diag_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_fix_timestamps(&mut self, ctx: &Context) {
        {
            let mut st = lock_state(&self.state);
            if st.diag_busy || st.conflicts_busy {
                return;
            }
            st.diag_busy = true;
        }
        let state = self.state.clone();
        let paths = self.paths.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(diagnostics::enable_tcp_timestamps).await;
            let items = tokio::task::spawn_blocking(move || diagnostics::run(&paths)).await;
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(Ok(message)) => {
                        st.show_toast(ToastKind::Ok, message.clone());
                        st.add_log(message);
                    }
                    Ok(Err(err)) => {
                        st.show_toast(ToastKind::Error, format!("Метки времени TCP: {err}"));
                    }
                    Err(err) => {
                        st.show_toast(
                            ToastKind::Error,
                            format!("Задача установки меток времени TCP: {err}"),
                        );
                    }
                }
                if let Ok(items) = items {
                    st.diag = items;
                }
                st.diag_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_clear_discord_cache(&mut self, ctx: &Context) {
        {
            let mut st = lock_state(&self.state);
            if st.diag_busy || st.conflicts_busy {
                return;
            }
            st.diag_busy = true;
        }
        let state = self.state.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(diagnostics::clear_discord_cache).await;
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(lines) => {
                        for line in lines.iter() {
                            st.add_log(line.clone());
                        }
                        st.show_toast(
                            ToastKind::Info,
                            format!("Кэш Discord: {}", lines.join(" · ")),
                        );
                    }
                    Err(err) => {
                        st.show_toast(
                            ToastKind::Error,
                            format!("Задача очистки кэша Discord: {err}"),
                        );
                    }
                }
                st.diag_busy = false;
            }
            ctx.request_repaint();
        });
    }

    fn spawn_stop_conflicts(&mut self, ctx: &Context) {
        {
            let mut st = lock_state(&self.state);
            if st.diag_busy || st.conflicts_busy {
                return;
            }
            st.conflicts_busy = true;
        }
        let state = self.state.clone();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(diagnostics::stop_conflicting_services).await;
            {
                let mut st = lock_state(&state);
                match result {
                    Ok(lines) => {
                        for line in lines.iter() {
                            st.add_log(line.clone());
                        }
                        st.show_toast(ToastKind::Info, lines.join(" · "));
                    }
                    Err(err) => {
                        st.show_toast(
                            ToastKind::Error,
                            format!("Задача остановки конфликтов: {err}"),
                        );
                    }
                }
                st.conflicts_busy = false;
            }
            ctx.request_repaint();
        });
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.update_toast();

        // Keep timers (status polling, toast lifetime) alive even when no
        // input events arrive.
        ctx.request_repaint_after(Duration::from_millis(100));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut actions = Vec::new();
        {
            let mut st = lock_state(&self.state);
            views::render(ui, &mut st, &self.paths, &mut actions);
        }
        for action in actions {
            self.handle_action(&ctx, action);
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        style::BG.to_normalized_gamma_f32()
    }
}

async fn status_loop(state: SharedState, ctx: Context, paths: AppPaths) {
    let mut sync_marker = String::new();
    loop {
        let (strategies, test_running) = {
            let st = lock_state(&state);
            (st.strategies.clone(), st.tester.running)
        };
        let paths_probe = paths.clone();
        let probe = tokio::task::spawn_blocking(move || {
            let snapshot = service::snapshot();
            let detected =
                service::detect_active(&paths_probe, &strategies, snapshot.process_running);
            let fallback_ipset = assets::ipset_mode(&paths_probe);
            let autostart = autostart::is_enabled();
            (snapshot, detected, fallback_ipset, autostart)
        })
        .await;

        if let Ok((snapshot, detected, fallback_ipset, autostart)) = probe {
            let mut st = lock_state(&state);
            let process_running = snapshot.process_running;
            st.status = snapshot;
            if !st.autostart_busy {
                st.autostart_enabled = autostart;
            }

            // Pause the service -> UI synchronization for the whole test run
            // instead of following the temporary process. The final strategy
            // is applied by the tester itself.
            if !test_running && !st.tester.running {
                match detected {
                    Some(detected) => {
                        let signature = detected.signature();
                        if sync_marker.as_str() != signature.as_str() {
                            let detected_ipset = detected.ipset_mode;
                            let label = detected.label();
                            detected.apply_to(&mut st.settings);
                            st.settings.sanitize();
                            if let Some(mode) = detected_ipset {
                                st.ipset = mode;
                            }
                            st.persist(&paths);
                            sync_marker = signature;
                            st.add_log(format!("Состояние синхронизировано со службой: {label}"));
                        }
                    }
                    None => {
                        sync_marker.clear();
                        if !process_running {
                            st.ipset = fallback_ipset;
                        }
                    }
                }
            }
        }
        ctx.request_repaint();
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

fn abort_test_with_error(shared: &SharedState, ctx: &Context, message: String) {
    {
        let mut st = lock_state(shared);
        st.tester.running = false;
        st.tester.cancel_requested = false;
        st.tester.current_name = "Ошибка".to_string();
        st.add_log(message.clone());
        st.show_toast(ToastKind::Error, message);
    }
    ctx.request_repaint();
}

async fn run_strategy_test(
    shared: SharedState,
    paths: AppPaths,
    ctx: Context,
    request: TestRequest,
) {
    let only_selected = request.only_selected;
    let kind = request.kind;

    {
        let mut st = lock_state(&shared);
        if st.tester.running {
            return;
        }
        if !paths.is_installed() {
            st.show_toast(
                ToastKind::Error,
                "Файл bin/winws2.exe не найден. Разместите GUI рядом с ресурсами zapret 2.",
            );
            drop(st);
            ctx.request_repaint();
            return;
        }
        if st.status.service_running {
            st.show_toast(
                ToastKind::Error,
                "Остановите службу Windows zapret/zapret2 перед запуском автотеста.",
            );
            drop(st);
            ctx.request_repaint();
            return;
        }
    }

    if lock_state(&shared).status.process_running {
        // A leftover quick-launch would make every strategy fail.
        let _ = tokio::task::spawn_blocking(|| {
            let _ = service::stop_direct();
            service::wait_for_process_exit(Duration::from_secs(3));
        })
        .await;
    }

    let (settings, run_list, previous_strategy, target_list, started_at_unix, started_at) = {
        let mut st = lock_state(&shared);
        if st.tester.running {
            return;
        }
        let settings = st.settings.clone();
        let all_strategies = st.strategies.clone();
        let selected = selected_strategy(&settings, &all_strategies);
        let run_list = if only_selected {
            selected.into_iter().collect::<Vec<_>>()
        } else {
            all_strategies
        };
        if run_list.is_empty() {
            st.show_toast(
                ToastKind::Error,
                "Стратегии не найдены. Проверьте наличие файлов general*.bat в каталоге дистрибутива Flowseal.",
            );
            drop(st);
            ctx.request_repaint();
            return;
        }

        let target_list = if kind == TestKind::Standard {
            let targets = targets::load(&paths.utils.join("targets.txt"));
            if targets.is_empty() {
                st.show_toast(
                    ToastKind::Error,
                    "Файл utils/targets.txt не найден или не содержит целей",
                );
                drop(st);
                ctx.request_repaint();
                return;
            }
            targets
        } else {
            Vec::new()
        };

        let progress_total = if kind == TestKind::Standard {
            run_list.len() * target_list.len()
        } else {
            run_list.len()
        };
        let (started_at_unix, started_at) = tester::now_local();
        let previous_strategy = st.settings.strategy.clone();
        st.tester = TestState {
            running: true,
            cancel_requested: false,
            current: 0,
            total: run_list.len(),
            progress_current: 0,
            progress_total,
            current_name: "Подготовка…".to_string(),
            reports: Vec::new(),
            dpi_reports: Vec::new(),
            kind,
            started_at: started_at.clone(),
        };
        (
            settings,
            run_list,
            previous_strategy,
            target_list,
            started_at_unix,
            started_at,
        )
    };
    ctx.request_repaint();

    let prepare = tokio::task::spawn_blocking({
        let paths = paths.clone();
        let settings = settings.clone();
        move || -> anyhow::Result<()> {
            assets::apply_ipset(&paths, settings.ipset_mode)?;
            assets::sync_game_filter_flag(&paths, &settings)?;
            assets::sync_youtube_ws_flag(&paths, &settings)?;
            Ok(())
        }
    })
    .await;
    match prepare {
        Ok(Ok(())) => {}
        Ok(Err(err)) => {
            abort_test_with_error(&shared, &ctx, format!("Не удалось подготовить тест: {err}"));
            return;
        }
        Err(err) => {
            abort_test_with_error(&shared, &ctx, format!("Задача подготовки теста: {err}"));
            return;
        }
    }

    // DPI-checker mode: fetch the public suite once and temporarily switch the
    // IPSet filter to "any" for the whole run, exactly like `test zapret.ps1`.
    let mut suite: Vec<dpi::SuiteEntry> = Vec::new();
    let mut ipset_guard: Option<dpi::IpsetTestGuard> = None;
    if kind == TestKind::Dpi {
        {
            let mut st = lock_state(&shared);
            st.tester.current_name = "Загрузка suite DPI-checkers…".to_string();
        }
        ctx.request_repaint();
        let client = match reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent("zapret2-gui/0.1")
            .build()
        {
            Ok(client) => client,
            Err(err) => {
                abort_test_with_error(
                    &shared,
                    &ctx,
                    format!("Не удалось создать HTTP-клиент: {err}"),
                );
                return;
            }
        };
        match dpi::fetch_suite(&client).await {
            Ok(entries) if !entries.is_empty() => suite = entries,
            Ok(_) => {
                abort_test_with_error(
                    &shared,
                    &ctx,
                    "Suite DPI-checkers пуст или недоступен".to_string(),
                );
                return;
            }
            Err(err) => {
                abort_test_with_error(
                    &shared,
                    &ctx,
                    format!("Не удалось загрузить suite DPI-checkers: {err}"),
                );
                return;
            }
        }
        match dpi::IpsetTestGuard::begin(&paths) {
            Ok(guard) => {
                {
                    let mut st = lock_state(&shared);
                    st.add_log(format!(
                        "DPI: IPSet временно переключён в режим «Все адреса» (было: {})",
                        guard.original().label()
                    ));
                }
                ipset_guard = Some(guard);
            }
            Err(err) => {
                abort_test_with_error(&shared, &ctx, err.to_string());
                return;
            }
        }
    }

    for (index, strategy) in run_list.iter().enumerate() {
        let cancelled = lock_state(&shared).tester.cancel_requested;
        if cancelled {
            break;
        }
        {
            let mut st = lock_state(&shared);
            st.tester.current = index;
            st.tester.current_name = strategy.name.clone();
        }
        ctx.request_repaint();

        if kind == TestKind::Dpi {
            let report = tester::test_dpi_strategy(
                &paths,
                strategy,
                &settings,
                &suite,
                dpi::DEFAULT_TIMEOUT,
            )
            .await;
            {
                let mut st = lock_state(&shared);
                st.tester.current = index + 1;
                st.tester.progress_current = index + 1;
                st.tester.dpi_reports.push(report);
            }
            ctx.request_repaint();
            continue;
        }

        let targets_per_strategy = target_list.len();
        let base = index * targets_per_strategy;
        let progress_state = shared.clone();
        let progress_ctx = ctx.clone();
        let report = tester::test_strategy(
            &paths,
            strategy,
            &settings,
            &target_list,
            Duration::from_secs(2),
            |completed| {
                let mut st = lock_state(&progress_state);
                let total = st.tester.progress_total;
                st.tester.progress_current = (base + completed).min(total);
                drop(st);
                progress_ctx.request_repaint();
            },
        )
        .await;

        {
            let mut st = lock_state(&shared);
            st.tester.current = index + 1;
            let total = st.tester.progress_total;
            st.tester.progress_current = ((index + 1) * targets_per_strategy).min(total);
            st.tester.reports.push(report);
        }
        ctx.request_repaint();
    }

    let cancelled = {
        let mut st = lock_state(&shared);
        let cancelled = st.tester.cancel_requested;
        st.tester.running = false;
        st.tester.cancel_requested = false;
        if !cancelled {
            let total = st.tester.total;
            let progress_total = st.tester.progress_total;
            st.tester.current = total;
            st.tester.progress_current = progress_total;
        }
        st.tester.current_name = if cancelled {
            "Отменено".to_string()
        } else {
            "Завершено".to_string()
        };
        cancelled
    };

    // DPI mode: restore the user's IPSet mode before anything else so a
    // cancelled or failed run never leaves the filter switched to "any".
    if let Some(mut guard) = ipset_guard.take() {
        match guard.restore_now() {
            Ok(()) => {
                let mut st = lock_state(&shared);
                st.ipset = assets::ipset_mode(&paths);
                st.add_log("DPI: режим IPSet восстановлен".to_string());
            }
            Err(err) => {
                lock_state(&shared).add_log(format!("DPI: {err}"));
            }
        }
    }
    let snapshot = tokio::task::spawn_blocking(service::snapshot)
        .await
        .unwrap_or_default();
    lock_state(&shared).status = snapshot;
    ctx.request_repaint();

    if kind == TestKind::Dpi {
        let (message, clean) = {
            let st = lock_state(&shared);
            let state = &st.tester;
            let message = if cancelled {
                "DPI-проверка отменена".to_string()
            } else if only_selected {
                state
                    .dpi_reports
                    .last()
                    .map(|report| report.summary())
                    .unwrap_or_else(|| "DPI-проверка завершена без результатов".to_string())
            } else if let Some(report) = dpi::best_report(&state.dpi_reports) {
                format!(
                    "DPI: {} · {} целей с зависанием из {}",
                    report.strategy_name,
                    report.blocked_targets(),
                    report.targets.len()
                )
            } else {
                "DPI-проверка завершена · результаты отсутствуют".to_string()
            };
            let clean = !state.dpi_reports.is_empty()
                && state.dpi_reports.iter().all(|report| report.is_clean());
            (message, clean)
        };
        {
            let mut st = lock_state(&shared);
            st.add_log(message.clone());
            st.show_toast(
                if !cancelled && clean {
                    ToastKind::Ok
                } else {
                    ToastKind::Info
                },
                message,
            );
        }
        ctx.request_repaint();
        return;
    }

    let reports = lock_state(&shared).tester.reports.clone();
    let run = tester::TestRun::new(started_at_unix, started_at.clone(), reports);
    if !run.results.is_empty() {
        if let Err(err) = run.save(&paths) {
            lock_state(&shared).add_log(format!("Не удалось сохранить результаты теста: {err}"));
        }
    }

    // The live service -> UI synchronization is paused during the test, so
    // apply the outcome explicitly here: the best strategy when one was found,
    // otherwise the strategy that was selected before the run (also on cancel).
    let best_id = {
        let st = lock_state(&shared);
        tester::best_report(&st.tester.reports).map(|report| report.strategy_id.clone())
    };
    let target_strategy = if cancelled {
        previous_strategy.clone()
    } else {
        best_id.or_else(|| previous_strategy.clone())
    };
    if let Some(target) = target_strategy {
        let changed = {
            let st = lock_state(&shared);
            st.settings.strategy.as_deref() != Some(target.as_str())
        };
        if changed {
            let name = {
                let st = lock_state(&shared);
                st.strategies
                    .iter()
                    .find(|strategy| strategy.id == target)
                    .map(|strategy| strategy.name.clone())
                    .unwrap_or_else(|| target.clone())
            };
            {
                let mut st = lock_state(&shared);
                st.settings.strategy = Some(target);
                st.persist(&paths);
                st.add_log(format!("Выбрана стратегия: {name}"));
            }
        }
    }

    let message = if cancelled {
        "Тест стратегий отменён".to_string()
    } else {
        let st = lock_state(&shared);
        match tester::best_report(&st.tester.reports) {
            Some(report) => format!("Тест стратегий завершён · {}", report.summary()),
            None => "Тест стратегий завершён · рабочая стратегия не найдена".to_string(),
        }
    };
    {
        let mut st = lock_state(&shared);
        st.add_log(message.clone());
        st.show_toast(ToastKind::Info, message);
    }
    ctx.request_repaint();
}
