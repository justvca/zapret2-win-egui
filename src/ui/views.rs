//! egui views for the native Zapret 2 GUI.
//!
//! All views are pure immediate-mode rendering functions. They mutate shared
//! `UiState` for simple local changes and push asynchronous or window-level
//! requests into `actions` so `App` can schedule them after the render pass.

use eframe::egui::{
    self, pos2, Align, Color32, CornerRadius, CursorIcon, FontId, Frame, Label, Layout, Margin,
    Rect, Response, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use crate::core::{
    assets,
    diagnostics::{CheckStatus, DiagItem},
    dpi, service,
    settings::{GameFilterMode, IpsetMode, YoutubeWsMode},
    targets,
    tester::{self, StrategyReport},
    AppPaths,
};

use super::app::{Action, DetailsModal, TestKind, TestRequest, ToastKind, UiState};
use super::style::{self, Tone};

// ---------------------------------------------------------------------------
// Small shared helpers
// ---------------------------------------------------------------------------

fn game_filter_text(mode: GameFilterMode) -> String {
    if mode == GameFilterMode::Disabled {
        "Фильтр игр: выключен".to_string()
    } else {
        format!("Фильтр игр: {}", mode.label())
    }
}

fn ipset_list_loaded(paths: &AppPaths) -> bool {
    std::fs::metadata(paths.lists.join("ipset-all.txt"))
        .map(|meta| meta.len() > 0)
        .unwrap_or(false)
}

fn ipset_status_text(paths: &AppPaths, mode: IpsetMode) -> &'static str {
    match mode {
        IpsetMode::Loaded => {
            if ipset_list_loaded(paths) {
                "IPSet: загружен"
            } else {
                "IPSet: пустой"
            }
        }
        IpsetMode::None => "IPSet: выключен",
        IpsetMode::Any => "IPSet: все IP",
    }
}

fn ipset_is_active(paths: &AppPaths, mode: IpsetMode) -> bool {
    match mode {
        IpsetMode::Loaded => ipset_list_loaded(paths),
        IpsetMode::None => false,
        IpsetMode::Any => true,
    }
}

fn open_install_folder(paths: &AppPaths, st: &mut UiState) {
    if let Err(err) = service::open_path(&paths.root) {
        st.show_toast(
            ToastKind::Error,
            format!("Не удалось открыть папку {}: {err}", paths.root.display()),
        );
    }
}

fn tone_color(tone: Tone) -> Color32 {
    tone.colors().0
}

/// Horizontal settings row: title (and optional subtitle) on the left
/// and a compact control on the right, separated by vertical spacing only.
fn setting_row(
    ui: &mut Ui,
    title: &str,
    subtitle: Option<&str>,
    right_width: f32,
    add_right: impl FnOnce(&mut Ui),
) {
    let width = ui.available_width();
    let height = 40.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let right_w = right_width.min((width * 0.6).max(80.0));
    let gap = 12.0;
    let left_w = (width - right_w - gap).max(40.0);

    let content_h = if subtitle.is_some() { 29.0 } else { 17.0 };
    let left_rect = Rect::from_min_size(
        pos2(rect.left(), rect.center().y - content_h / 2.0),
        Vec2::new(left_w, content_h),
    );
    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    left_ui.set_width(left_w);
    left_ui.spacing_mut().item_spacing.y = 1.0;
    left_ui.label(RichText::new(title).size(12.5).color(style::TEXT));
    if let Some(subtitle) = subtitle {
        left_ui
            .add(Label::new(RichText::new(subtitle).size(10.0).color(style::MUTED_DIM)).truncate());
    }

    let right_rect = Rect::from_min_max(pos2(rect.right() - right_w, rect.top()), rect.max);
    let mut right_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    right_ui.set_width(right_w);
    add_right(&mut right_ui);
}

fn section_header_with(ui: &mut Ui, title: &str, right: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        Vec2::new(width, 26.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.label(RichText::new(title).size(13.0).strong().color(style::TEXT));
            let remaining = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(remaining, 26.0),
                Layout::right_to_left(Align::Center),
                right,
            );
        },
    );
}

fn score_bar(ui: &mut Ui, width: f32, fraction: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 4.0), Sense::hover());
    let radius = CornerRadius::same(2);
    ui.painter()
        .rect_filled(rect, radius, Color32::from_rgb(28, 34, 48));
    let frac = fraction.clamp(0.0, 1.0);
    let fill_width = rect.width() * frac;
    if fill_width > 0.5 {
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_width, rect.height()));
        let mut mesh = egui::Mesh::default();
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(fill_rect.left_top(), style::ACCENT);
        mesh.colored_vertex(fill_rect.right_top(), style::SUCCESS);
        mesh.colored_vertex(fill_rect.right_bottom(), style::SUCCESS);
        mesh.colored_vertex(fill_rect.left_bottom(), style::ACCENT);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
        ui.painter().with_clip_rect(fill_rect).add(mesh);
    }
}

// ---------------------------------------------------------------------------
// Title bar, sidebar and root render
// ---------------------------------------------------------------------------

fn title_button(ui: &mut Ui, label: &str, danger: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(46.0, 32.0), Sense::click());
    let hovered = response.hovered();
    if ui.is_rect_visible(rect) {
        if hovered {
            let fill = if danger {
                Color32::from_rgb(229, 72, 77)
            } else {
                style::SURFACE
            };
            ui.painter().rect_filled(rect, CornerRadius::same(0), fill);
        }
        let color = if hovered {
            Color32::WHITE
        } else {
            style::MUTED
        };
        let galley =
            ui.painter()
                .layout_no_wrap(label.to_string(), FontId::proportional(13.0), color);
        let pos = pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley, color);
    }
    if response.hovered() {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

fn title_bar(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let frame = Frame::new().fill(style::BG).inner_margin(Margin::same(0));
    egui::Panel::top("zapret-titlebar")
        .exact_size(32.0)
        .resizable(false)
        .frame(frame)
        .show(ui, |ui| {
            ui.set_height(32.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;

                if title_button(ui, "✕", true).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }

                if title_button(ui, "—", false).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }

                let drag_width = ui.available_width().max(0.0);
                let (_, drag_resp) =
                    ui.allocate_exact_size(Vec2::new(drag_width, 32.0), Sense::drag());
                if drag_resp.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    // The OS owns the move now; release egui's drag capture so
                    // it doesn't stick after the button is released.
                    ctx.stop_dragging();
                }
            });
        });
}

fn sidebar(ui: &mut Ui, st: &mut UiState) {
    let frame = Frame::new().fill(style::SIDEBAR_BG).inner_margin(Margin {
        left: 14,
        right: 12,
        top: 18,
        bottom: 14,
    });
    let response = egui::Panel::left("zapret-sidebar")
        .exact_size(206.0)
        .resizable(false)
        .frame(frame)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;

            if style::nav_item(
                ui,
                st.tab == super::app::Tab::Dashboard,
                style::NavIcon::Home,
                "Главная",
            )
            .clicked()
            {
                st.tab = super::app::Tab::Dashboard;
            }
            if style::nav_item(
                ui,
                st.tab == super::app::Tab::Settings,
                style::NavIcon::Settings,
                "Настройки",
            )
            .clicked()
            {
                st.tab = super::app::Tab::Settings;
            }
            if style::nav_item(
                ui,
                st.tab == super::app::Tab::Tests,
                style::NavIcon::Tests,
                "Тесты и диагностика",
            )
            .clicked()
            {
                st.tab = super::app::Tab::Tests;
            }

            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                // Bottom caption: Ресурсы Flowseal 2.0.0
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new("Ресурсы").size(10.5).color(style::MUTED_DIM));
                    let link = ui.link(RichText::new("Flowseal").size(10.5).color(style::ACCENT));
                    if link
                        .on_hover_text("Открыть репозиторий Flowseal на GitHub")
                        .clicked()
                    {
                        if let Err(err) =
                            service::open_url("https://github.com/Flowseal/zapret-discord-youtube")
                        {
                            st.show_toast(ToastKind::Error, err.to_string());
                        }
                    }
                    ui.label(RichText::new("2.0.0").size(10.5).color(style::MUTED_DIM));
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let elevated = st.status.elevated;
                    style::status_dot(
                        ui,
                        if elevated {
                            "Администратор"
                        } else {
                            "UAC"
                        },
                        if elevated {
                            style::SUCCESS
                        } else {
                            style::WARN
                        },
                    );
                });
                ui.add_space(16.0);
            });
        });
    let rect = response.response.rect;
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(rect.right() - 1.0, rect.top()), rect.max),
            CornerRadius::same(0),
            style::DIVIDER,
        );
    }
}

pub fn render(ui: &mut Ui, st: &mut UiState, paths: &AppPaths, actions: &mut Vec<Action>) {
    title_bar(ui);
    sidebar(ui, st);

    let frame = Frame::new().fill(style::BG).inner_margin(Margin {
        left: style::CONTENT_PAD_X as i8,
        right: style::CONTENT_PAD_X as i8,
        top: 22,
        bottom: 32,
    });
    egui::CentralPanel::default().frame(frame).show(ui, |ui| {
        ScrollArea::vertical()
            .id_salt("main-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                style::content_column(ui, |ui| match st.tab {
                    super::app::Tab::Dashboard => dashboard_view(ui, st, paths, actions),
                    super::app::Tab::Settings => {
                        settings_view(ui, st, paths, actions);
                    }
                    super::app::Tab::Tests => tests_view(ui, st, paths, actions),
                });
            });
    });

    let ctx = ui.ctx().clone();
    if st.details.is_some() {
        details_modal(&ctx, st, paths);
    }
    if st.toast.is_some() {
        toast_overlay(&ctx, st);
    }
}

// ---------------------------------------------------------------------------
// Dashboard
// ---------------------------------------------------------------------------

fn dashboard_view(ui: &mut Ui, st: &mut UiState, paths: &AppPaths, actions: &mut Vec<Action>) {
    style::section_box(ui, |ui| {
        let process_running = st.status.process_running;
        let service_running = st.status.service_running;
        let service_installed = st.status.service_installed;
        let service_text = if service_running {
            "работает"
        } else if service_installed {
            "остановлена"
        } else {
            "не установлена"
        };
        let service_color = if service_running {
            style::SUCCESS
        } else if service_installed {
            style::WARN
        } else {
            style::MUTED_DIM
        };
        let game_mode = st.settings.game_filter;
        let game_text = game_filter_text(game_mode);
        let game_color = if game_mode == GameFilterMode::Disabled {
            style::MUTED_DIM
        } else {
            style::SUCCESS
        };
        let ipset_text = ipset_status_text(paths, st.ipset);
        let ipset_color = if ipset_is_active(paths, st.ipset) {
            style::SUCCESS
        } else {
            style::MUTED_DIM
        };

        // Top-right compact status line: winws2, Windows service, Game Filter, IPSet.
        let top_width = ui.available_width();
        ui.allocate_ui_with_layout(
            Vec2::new(top_width, 18.0),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                style::status_dot(ui, ipset_text, ipset_color);
                style::status_dot(ui, &game_text, game_color);
                style::status_dot(
                    ui,
                    &format!("служба Windows: {service_text}"),
                    service_color,
                );
                style::status_dot(
                    ui,
                    &format!(
                        "winws2: {}",
                        if process_running {
                            "работает"
                        } else {
                            "не работает"
                        }
                    ),
                    if process_running {
                        style::SUCCESS
                    } else {
                        style::MUTED_DIM
                    },
                );
            },
        );

        ui.add_space(12.0);

        // Active strategy picker and service actions right below the status line.
        let selected = st.selected_strategy();
        let has_strategy = selected.is_some();

        // Strategy picker and service actions in a single compact row.
        let selected_id = selected
            .as_ref()
            .map(|strategy| strategy.id.clone())
            .unwrap_or_default();
        let selected_name = selected
            .as_ref()
            .map(|strategy| strategy.name.clone())
            .unwrap_or_else(|| "Нет стратегий".to_string());
        let strategies_snapshot = st.strategies.clone();
        let busy = st.service_busy;
        let has_strategies = !strategies_snapshot.is_empty();
        let mut chosen_id = selected_id.clone();
        let open_label = "Открыть папку";

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
            ui.add_enabled_ui(!busy && has_strategies, |ui| {
                egui::ComboBox::from_id_salt("dashboard-strategy")
                    .width(280.0)
                    .selected_text(selected_name.clone())
                    .show_ui(ui, |ui| {
                        for strategy in &strategies_snapshot {
                            ui.selectable_value(
                                &mut chosen_id,
                                strategy.id.clone(),
                                &strategy.name,
                            );
                        }
                    });
            });

            if !service_installed {
                let install_label = if busy {
                    "Установка…"
                } else {
                    "Установить службу"
                };
                if style::button(
                    ui,
                    install_label,
                    style::ButtonKind::Primary,
                    !busy && has_strategy,
                )
                .clicked()
                {
                    actions.push(Action::InstallService);
                }
            } else {
                let reinstall_label = if busy {
                    "Установка…"
                } else {
                    "Переустановить службу"
                };
                if style::button(
                    ui,
                    reinstall_label,
                    style::ButtonKind::Primary,
                    !busy && has_strategy,
                )
                .clicked()
                {
                    actions.push(Action::InstallService);
                }
                if style::button(ui, "Удалить службу", style::ButtonKind::Danger, !busy).clicked()
                {
                    actions.push(Action::DeleteService);
                }
            }
            if style::button(ui, open_label, style::ButtonKind::Secondary, true).clicked() {
                open_install_folder(paths, st);
            }
        });

        if chosen_id != selected_id {
            let chosen_name = strategies_snapshot
                .iter()
                .find(|strategy| strategy.id == chosen_id)
                .map(|strategy| strategy.name.clone())
                .unwrap_or_else(|| chosen_id.clone());
            st.settings.strategy = Some(chosen_id);
            st.persist(paths);
            st.add_log(format!("Выбрана стратегия: {chosen_name}"));
            st.show_toast(ToastKind::Ok, format!("Стратегия: {chosen_name}"));
        }

        ui.add_space(6.0);
        style::small_hint(
            ui,
            if service_installed {
                "Выбранная стратегия применяется кнопкой «Переустановить службу»."
            } else {
                "Служба Windows будет создана и запущена с выбранной стратегией и текущими настройками."
            },
        );
    });

    ui.add_space(12.0);

    // Lighter open event log section.
    style::section_box(ui, |ui| {
        style::section_label(ui, "Журнал событий");
        ui.add_space(6.0);

        let entries: Vec<String> = st.logs.iter().rev().take(8).cloned().collect();
        ScrollArea::vertical()
            .id_salt("dashboard-logs")
            .max_height(140.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 3.0;
                if entries.is_empty() {
                    style::muted(ui, "Событий пока нет");
                } else {
                    for line in &entries {
                        let width = ui.available_width();
                        ui.allocate_ui_with_layout(
                            Vec2::new(width, 20.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(line)
                                            .font(FontId::monospace(9.8))
                                            .color(style::MUTED),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                    }
                }
            });
    });
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

fn settings_view(ui: &mut Ui, st: &mut UiState, paths: &AppPaths, actions: &mut Vec<Action>) {
    let service_installed = st.status.service_installed;
    let service_busy = st.service_busy;

    if st.settings_dirty {
        let width = ui.available_width();
        ui.allocate_ui_with_layout(
            Vec2::new(width, 28.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                let message = if service_installed {
                    "Настройки изменены — переустановите службу"
                } else {
                    "Настройки сохранены — установите службу на главной"
                };
                style::status_dot(ui, message, style::WARN);
                if service_installed {
                    let remaining = ui.available_width();
                    ui.allocate_ui_with_layout(
                        Vec2::new(remaining, 28.0),
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            let label = if service_busy {
                                "Переустановка…"
                            } else {
                                "Переустановить службу"
                            };
                            if style::small_button(
                                ui,
                                label,
                                style::ButtonKind::Primary,
                                !service_busy,
                            )
                            .clicked()
                            {
                                actions.push(Action::InstallService);
                            }
                        },
                    );
                }
            },
        );
        ui.add_space(10.0);
    }

    // Game Filter and IPSet mode
    style::section_box(ui, |ui| {
        // Game Filter
        let mode = st.settings.game_filter;
        let game_items = [
            ("Выкл", mode == GameFilterMode::Disabled),
            ("TCP + UDP", mode == GameFilterMode::TcpUdp),
            ("TCP", mode == GameFilterMode::Tcp),
            ("UDP", mode == GameFilterMode::Udp),
        ];
        let mut next_game: Option<GameFilterMode> = None;
        setting_row(
            ui,
            "Game Filter",
            Some("Стандартные порты 1024-65535 для фильтров winws2"),
            296.0,
            |ui| {
                if let Some(index) = style::segmented_sized(ui, 280.0, &game_items, true) {
                    next_game = Some(match index {
                        0 => GameFilterMode::Disabled,
                        1 => GameFilterMode::TcpUdp,
                        2 => GameFilterMode::Tcp,
                        _ => GameFilterMode::Udp,
                    });
                }
            },
        );
        if let Some(next) = next_game {
            if st.settings.game_filter != next {
                st.settings.game_filter = next;
                st.persist(paths);
                st.mark_dirty();
                st.add_log(format!("Game Filter: {}", next.label()));
                st.show_toast(ToastKind::Ok, format!("Game Filter: {}", next.label()));
            }
        }

        ui.add_space(14.0);

        // IPSet mode
        let ipset = st.ipset;
        let ipset_items = [
            ("Список", ipset == IpsetMode::Loaded),
            ("Выкл", ipset == IpsetMode::None),
            ("Все IP", ipset == IpsetMode::Any),
        ];
        let mut next_ipset: Option<IpsetMode> = None;
        setting_row(
            ui,
            "Фильтр IPSet",
            Some("Управляет использованием lists/ipset-all.txt"),
            236.0,
            |ui| {
                if let Some(index) = style::segmented_sized(ui, 224.0, &ipset_items, true) {
                    next_ipset = Some(IpsetMode::ALL[index]);
                }
            },
        );
        if let Some(mode) = next_ipset {
            if mode != ipset {
                match assets::apply_ipset(paths, mode) {
                    Ok(()) => {
                        let changed = st.settings.ipset_mode != mode;
                        st.settings.ipset_mode = mode;
                        st.ipset = mode;
                        st.persist(paths);
                        st.add_log(format!("Режим IPSet переключён: {}", mode.label()));
                        st.show_toast(ToastKind::Ok, format!("IPSet: {}", mode.label()));
                        if changed {
                            st.mark_dirty();
                        }
                    }
                    Err(err) => {
                        st.show_toast(ToastKind::Error, format!("IPSet: {err}"));
                    }
                }
            }
        }
    });

    ui.add_space(12.0);

    // YouTube WS and Windows autostart
    style::section_box(ui, |ui| {
        let current_ws = st.settings.youtube_ws;
        let mut chosen_ws = current_ws;
        setting_row(
            ui,
            "YouTube WS",
            Some("Дополнительный профиль для обхода YouTube"),
            240.0,
            |ui| {
                egui::ComboBox::from_id_salt("settings-youtube-ws")
                    .width(220.0)
                    .selected_text(current_ws.label())
                    .show_ui(ui, |ui| {
                        for mode in YoutubeWsMode::ALL {
                            ui.selectable_value(&mut chosen_ws, mode, mode.label());
                        }
                    });
            },
        );
        if chosen_ws != current_ws {
            st.settings.youtube_ws = chosen_ws;
            st.persist(paths);
            st.add_log(format!("YouTube WS: {}", chosen_ws.label()));
            st.mark_dirty();
        }

        ui.add_space(14.0);

        let autostart_enabled = st.autostart_enabled;
        let autostart_busy = st.autostart_busy;
        let autostart_items = [("Выкл", !autostart_enabled), ("Вкл", autostart_enabled)];
        let mut next_autostart: Option<bool> = None;
        setting_row(
            ui,
            "Автозапуск",
            Some("Запускать Zapret 2 GUI при входе в Windows"),
            150.0,
            |ui| {
                if let Some(index) =
                    style::segmented_sized(ui, 138.0, &autostart_items, !autostart_busy)
                {
                    next_autostart = Some(index == 1);
                }
            },
        );
        if let Some(enabled) = next_autostart {
            if enabled != autostart_enabled {
                actions.push(Action::SetAutostart(enabled));
            }
        }
    });

    ui.add_space(12.0);

    // Active fakes
    style::section_box(ui, |ui| {
        section_header_with(ui, "Активные фейки", |ui| {
            if style::small_button(ui, "Обновить", style::ButtonKind::Ghost, true).clicked()
            {
                st.fakes = assets::list_fakes(paths);
                st.discord_fake = assets::current_fake(paths, assets::FakeKind::Discord);
                st.game_fake = assets::current_fake(paths, assets::FakeKind::Game);
                st.show_toast(ToastKind::Ok, "Список фейков обновлён");
            }
        });
        ui.add_space(4.0);
        setting_row(ui, "Фейк Discord UDP", None, 240.0, |ui| {
            fake_selector(ui, st, paths, assets::FakeKind::Discord);
        });
        setting_row(ui, "Фейк игрового UDP", None, 240.0, |ui| {
            fake_selector(ui, st, paths, assets::FakeKind::Game);
        });
    });
}

fn fake_selector(ui: &mut Ui, st: &mut UiState, paths: &AppPaths, kind: assets::FakeKind) {
    let current = match kind {
        assets::FakeKind::Discord => st.discord_fake.clone(),
        assets::FakeKind::Game => st.game_fake.clone(),
    };
    let fakes_snapshot = st.fakes.clone();
    let current_value = current.clone().unwrap_or_default();
    let mut chosen = current_value.clone();
    let selected_text = current
        .clone()
        .unwrap_or_else(|| "Свой / неизвестный".to_string());
    let salt = match kind {
        assets::FakeKind::Discord => "fake-selector-discord",
        assets::FakeKind::Game => "fake-selector-game",
    };
    egui::ComboBox::from_id_salt(salt)
        .width(220.0)
        .selected_text(selected_text)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut chosen, String::new(), "Свой / неизвестный");
            for name in &fakes_snapshot {
                ui.selectable_value(&mut chosen, name.clone(), name);
            }
        });
    if chosen != current_value && !chosen.is_empty() {
        let changed = match kind {
            assets::FakeKind::Discord => {
                st.settings.discord_fake.as_deref() != Some(chosen.as_str())
            }
            assets::FakeKind::Game => st.settings.game_fake.as_deref() != Some(chosen.as_str()),
        };
        match assets::set_fake(paths, kind, &chosen) {
            Ok(()) => {
                match kind {
                    assets::FakeKind::Discord => {
                        st.discord_fake = Some(chosen.clone());
                        st.settings.discord_fake = Some(chosen.clone());
                    }
                    assets::FakeKind::Game => {
                        st.game_fake = Some(chosen.clone());
                        st.settings.game_fake = Some(chosen.clone());
                    }
                }
                st.persist(paths);
                st.add_log(format!("Фейк {} заменён на {chosen}", kind.label()));
                st.show_toast(
                    ToastKind::Ok,
                    match kind {
                        assets::FakeKind::Discord => "Фейк Discord обновлён",
                        assets::FakeKind::Game => "Игровой фейк обновлён",
                    },
                );
                if changed {
                    st.mark_dirty();
                }
            }
            Err(err) => {
                st.show_toast(ToastKind::Error, format!("Фейк {}: {err}", kind.label()));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests & diagnostics
// ---------------------------------------------------------------------------

fn empty_state(ui: &mut Ui, icon: &str, title: &str, hint: &str, compact: bool) {
    let min_height = if compact { 86.0 } else { 112.0 };
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        Vec2::new(width, min_height),
        Layout::top_down(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add_space(if compact { 10.0 } else { 18.0 });
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
            let center = rect.center();
            ui.painter().circle_filled(center, 12.0, style::ACCENT_SOFT);
            let galley = ui.painter().layout_no_wrap(
                icon.to_string(),
                FontId::proportional(11.0),
                style::ACCENT,
            );
            ui.painter().galley(
                pos2(
                    center.x - galley.size().x / 2.0,
                    center.y - galley.size().y / 2.0,
                ),
                galley,
                style::ACCENT,
            );
            ui.add_space(2.0);
            ui.label(RichText::new(title).size(11.5).color(style::MUTED));
            if !hint.is_empty() {
                ui.add(Label::new(RichText::new(hint).size(10.0).color(style::MUTED_DIM)).wrap());
            }
        },
    );
}

fn diag_row(ui: &mut Ui, item: &DiagItem) {
    let (mark, tone) = match item.status {
        CheckStatus::Ok => ("✓", Tone::Success),
        CheckStatus::Warn => ("!", Tone::Warn),
        CheckStatus::Error => ("×", Tone::Danger),
        CheckStatus::Info => ("i", Tone::Accent),
    };
    let fg = tone_color(tone);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }

    let status = item.status.label();
    let status_galley = ui.painter().layout_no_wrap(
        status.to_string(),
        FontId::proportional(9.0),
        style::MUTED_DIM,
    );
    let status_w = status_galley.size().x.max(10.0);

    let mark_center = pos2(rect.left() + 9.0, rect.center().y);
    ui.painter()
        .circle_filled(mark_center, 8.0, tone.colors().1);
    let mark_galley = ui
        .painter()
        .layout_no_wrap(mark.to_string(), FontId::proportional(9.0), fg);
    ui.painter().galley(
        pos2(
            mark_center.x - mark_galley.size().x / 2.0,
            mark_center.y - mark_galley.size().y / 2.0,
        ),
        mark_galley,
        fg,
    );

    let text_left = rect.left() + 22.0;
    let left_w = (rect.width() - 22.0 - status_w - 16.0).max(40.0);
    let content_h = 27.0;
    let left_rect = Rect::from_min_size(
        pos2(text_left, rect.center().y - content_h / 2.0),
        Vec2::new(left_w, content_h),
    );
    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    left_ui.set_width(left_w);
    left_ui.spacing_mut().item_spacing.y = 1.0;
    left_ui.add(
        Label::new(
            RichText::new(&item.name)
                .size(11.5)
                .strong()
                .color(style::TEXT),
        )
        .truncate(),
    );
    left_ui.add(
        Label::new(
            RichText::new(&item.detail)
                .size(9.6)
                .color(style::MUTED_DIM),
        )
        .truncate(),
    );

    ui.painter().galley(
        pos2(
            rect.right() - status_galley.size().x,
            rect.center().y - status_galley.size().y / 2.0,
        ),
        status_galley,
        style::MUTED_DIM,
    );
}

fn report_row(ui: &mut Ui, report: &StrategyReport) -> bool {
    let score = (report.score() * 100.0).round() as u32;
    let has_error = report.error.is_some();
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 52.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if !ui.is_rect_visible(rect) {
        return false;
    }

    if resp.hovered() {
        ui.painter().rect_filled(
            Rect::from_min_max(
                pos2(rect.left(), rect.top()),
                pos2(rect.right(), rect.bottom()),
            ),
            CornerRadius::same(6),
            Color32::from_rgba_unmultiplied(255, 255, 255, 7),
        );
    }

    let inner_left = rect.left() + 10.0;
    let inner_right = rect.right() - 10.0;
    let inner_top = rect.top() + 10.0;
    let inner_bottom = rect.bottom() - 10.0;
    let inner_width = (inner_right - inner_left).max(0.0);
    let score_w = 118.0_f32.min((inner_width - 80.0).max(50.0));
    let gap = 12.0;
    let left_w = (inner_width - score_w - gap).max(60.0);
    let left_right = (inner_left + left_w).min(inner_right);
    let left_rect = Rect::from_min_max(
        pos2(inner_left, inner_top),
        pos2(left_right, inner_top + 18.0),
    );
    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    left_ui.set_width(left_w);
    left_ui.spacing_mut().item_spacing.y = 0.0;
    left_ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.add(
            Label::new(
                RichText::new(&report.strategy_name)
                    .size(11.5)
                    .strong()
                    .color(style::TEXT),
            )
            .truncate(),
        );
        if has_error {
            style::small_tag(
                ui,
                "ошибка запуска",
                style::DANGER,
                style::DANGER_SOFT,
                Color32::from_rgba_unmultiplied(255, 93, 122, 64),
            );
        }
    });
    let mut meta = format!(
        "{}/{} успешно · среднее {} мс",
        report.passed, report.total, report.avg_ping_ms
    );
    if !report.launched {
        meta.push_str(" · не запущена");
    }
    let meta_rect = Rect::from_min_max(
        pos2(inner_left, rect.top() + 30.0),
        pos2(left_right, rect.bottom()),
    );
    let mut meta_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(meta_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    meta_ui.set_width(left_w);
    meta_ui.add(Label::new(RichText::new(meta).size(9.6).color(style::MUTED_DIM)).truncate());

    let right_rect = Rect::from_min_max(
        pos2(inner_right - score_w, inner_top),
        pos2(inner_right, inner_bottom),
    );
    let mut right_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::top_down(Align::Max)),
    );
    right_ui.set_width(score_w);
    right_ui.spacing_mut().item_spacing.y = 5.0;
    right_ui.label(
        RichText::new(format!("{score}%"))
            .size(10.5)
            .strong()
            .color(style::MUTED),
    );
    score_bar(&mut right_ui, score_w, report.score() as f32);

    resp.clicked()
}

fn dpi_report_row(ui: &mut Ui, report: &dpi::DpiReport) -> bool {
    let blocked = report.blocked_targets();
    let failed = report.failed_targets();
    let ok = report.ok_targets();
    let has_error = report.error.is_some();
    let (tag, tone) = if has_error {
        ("ошибка", Tone::Danger)
    } else if blocked > 0 {
        ("LIKELY_BLOCKED", Tone::Danger)
    } else if failed > 0 {
        ("ошибки", Tone::Warn)
    } else {
        ("чисто", Tone::Success)
    };

    let row_height = 52.0 + if has_error { 18.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), row_height),
        egui::Sense::click(),
    );
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if !ui.is_rect_visible(rect) {
        return false;
    }

    if resp.hovered() {
        ui.painter().rect_filled(
            Rect::from_min_max(
                pos2(rect.left(), rect.top()),
                pos2(rect.right(), rect.bottom()),
            ),
            CornerRadius::same(6),
            Color32::from_rgba_unmultiplied(255, 255, 255, 7),
        );
    }

    let inner_left = rect.left() + 10.0;
    let inner_right = rect.right() - 10.0;
    let inner_top = rect.top() + 10.0;
    let inner_width = (inner_right - inner_left).max(0.0);
    let left_rect = Rect::from_min_max(
        pos2(inner_left, inner_top),
        pos2(inner_right, inner_top + 18.0),
    );
    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    left_ui.set_width(inner_width);
    left_ui.spacing_mut().item_spacing.y = 0.0;
    left_ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        ui.add(
            Label::new(
                RichText::new(&report.strategy_name)
                    .size(11.5)
                    .strong()
                    .color(style::TEXT),
            )
            .truncate(),
        );
        let (fg, bg, _) = tone.colors();
        style::small_tag(
            ui,
            tag,
            fg,
            bg,
            Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 70),
        );
    });
    let meta = format!(
        "{} целей · {} OK · {} с зависанием · {} с ошибкой",
        report.targets.len(),
        ok,
        blocked,
        failed
    );
    let meta_rect = Rect::from_min_max(
        pos2(inner_left, rect.top() + 30.0),
        pos2(inner_right, rect.bottom()),
    );
    let mut meta_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(meta_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    meta_ui.set_width(inner_width);
    meta_ui.add(Label::new(RichText::new(meta).size(9.6).color(style::MUTED)).truncate());

    resp.clicked()
}

fn progress_row(ui: &mut Ui, height: f32, left_text: &str, right_text: &str) {
    let width = ui.available_width();
    let right_galley = ui.painter().layout_no_wrap(
        right_text.to_string(),
        FontId::proportional(11.0),
        style::TEXT,
    );
    let right_w = (right_galley.size().x + 4.0).max(10.0);
    let left_w = (width - right_w - 10.0).max(20.0);
    ui.allocate_ui_with_layout(
        Vec2::new(width, height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, height),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_width(left_w);
                    ui.add(
                        Label::new(RichText::new(left_text).size(11.0).color(style::MUTED))
                            .truncate(),
                    );
                },
            );
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, height),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(right_text)
                            .size(11.0)
                            .strong()
                            .color(style::TEXT),
                    );
                },
            );
        },
    );
}

fn tests_view(ui: &mut Ui, st: &mut UiState, paths: &AppPaths, actions: &mut Vec<Action>) {
    let test_state = st.tester.clone();
    let diag_open = st.diag_open;
    let diag_snapshot = if diag_open {
        st.diag.clone()
    } else {
        Vec::new()
    };
    let strategies_len = st.strategies.len();

    // Maintenance section
    style::section_box(ui, |ui| {
        section_header_with(ui, "Обслуживание", |ui| {
            if diag_open && !diag_snapshot.is_empty() {
                style::count_badge(ui, &diag_snapshot.len().to_string());
            }
        });
        ui.add_space(6.0);

        let maintenance_busy = st.update_busy || st.hosts_busy || st.diag_busy || st.conflicts_busy;
        let diag_busy = st.diag_busy || st.conflicts_busy;

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            let lists_label = if st.update_busy {
                "Обновление…"
            } else {
                "Обновить списки"
            };
            let response = style::small_button(
                ui,
                lists_label,
                style::ButtonKind::Secondary,
                !maintenance_busy,
            )
            .on_hover_text(
                "Скачивает официальные ipset-all.txt и list-general.txt Flowseal, сохраняя резервную копию IPSet.",
            );
            if response.clicked() {
                actions.push(Action::UpdateLists);
            }

            let hosts_label = if st.hosts_busy {
                "Обновление…"
            } else {
                "Обновить Hosts"
            };
            let response = style::small_button(
                ui,
                hosts_label,
                style::ButtonKind::Secondary,
                !maintenance_busy,
            )
            .on_hover_text(
                "Обновляет управляемый блок Flowseal в hosts; ваши строки сохраняются, копия пишется в hosts.bak.",
            );
            if response.clicked() {
                actions.push(Action::UpdateHosts);
            }

            let diag_label = if st.diag_busy {
                "Проверка…"
            } else {
                "Диагностика"
            };
            let response = style::small_button(
                ui,
                diag_label,
                style::ButtonKind::Secondary,
                !diag_busy,
            )
            .on_hover_text(
                "Проверяет BFE, метки времени TCP, системный прокси, конфликтующие службы и состояние IPSet.",
            );
            if response.clicked() {
                actions.push(Action::RunDiagnostics);
            }

            let response = style::small_button(
                ui,
                "Метки TCP",
                style::ButtonKind::Secondary,
                !diag_busy,
            )
            .on_hover_text(
                "Включает TCP timestamps через netsh — часто требуется winws2 для корректного обхода DPI.",
            );
            if response.clicked() {
                actions.push(Action::FixTimestamps);
            }

            let response = style::small_button(
                ui,
                "Кэш Discord",
                style::ButtonKind::Secondary,
                !diag_busy,
            )
            .on_hover_text(
                "Закрывает Discord и удаляет папки Cache, Code Cache и GPUCache, чтобы сбросить зависшие загрузки.",
            );
            if response.clicked() {
                actions.push(Action::ClearDiscordCache);
            }

            let conflicts_label = if st.conflicts_busy {
                "Остановка…"
            } else {
                "Остановить конфликты"
            };
            let response = style::small_button(
                ui,
                conflicts_label,
                style::ButtonKind::Danger,
                !diag_busy,
            )
            .on_hover_text(
                "Останавливает конфликтующие службы (GoodbyeDPI, discordfix_zapret, zapret1 и др.).",
            );
            if response.clicked() {
                actions.push(Action::StopConflicts);
            }
        });

        if diag_open {
            if diag_snapshot.is_empty() {
                if st.diag_busy {
                    ui.add_space(4.0);
                    style::muted(ui, "Выполняется диагностика…");
                }
            } else {
                ui.add_space(4.0);
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    for item in &diag_snapshot {
                        diag_row(ui, item);
                    }
                });
            }
        }
    });

    ui.add_space(12.0);

    // Autotest section
    let mut open_details: Option<DetailsModal> = None;
    style::section_box(ui, |ui| {
        let selected_kind = st.test_kind;
        let targets_count = targets::load(&paths.utils.join("targets.txt")).len();
        let tester_subtitle = if selected_kind == TestKind::Dpi {
            "DPI-checkers (TCP 16–20) · POST 64 КБ".to_string()
        } else {
            format!("{targets_count} целей из utils/targets.txt")
        };
        let running = test_state.running;

        let control_label = if running {
            "Отмена"
        } else {
            "Запустить тест"
        };
        let button_width = style::measure_button_width(ui, control_label, true);
        let checkbox_width = style::measure_checkbox_width(ui, "Только выбранная");
        let kind_width = style::test_kind_switch_width();
        let right_width = button_width + checkbox_width + kind_width + 20.0;
        let gap = 12.0;
        let left_width = (ui.available_width() - right_width - gap).max(64.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_width, 38.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_width);
                    ui.set_max_width(left_width);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(
                        Label::new(
                            RichText::new("Автотест стратегий")
                                .size(13.0)
                                .strong()
                                .color(style::TEXT),
                        )
                        .truncate(),
                    );
                    ui.add(
                        Label::new(
                            RichText::new(&tester_subtitle)
                                .size(10.5)
                                .color(style::MUTED_DIM),
                        )
                        .truncate(),
                    );
                },
            );
            let remaining = ui.available_width().max(0.0);
            ui.allocate_ui_with_layout(
                Vec2::new(remaining, 38.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    if running {
                        if style::small_button(ui, "Отмена", style::ButtonKind::Danger, true)
                            .clicked()
                        {
                            st.tester.cancel_requested = true;
                        }
                    } else if style::small_button(
                        ui,
                        control_label,
                        style::ButtonKind::Primary,
                        !st.strategies.is_empty(),
                    )
                    .clicked()
                    {
                        actions.push(Action::StartTest(TestRequest {
                            only_selected: st.test_only_selected,
                            kind: selected_kind,
                        }));
                    }

                    if style::check_box(ui, st.test_only_selected, "Только выбранная", !running)
                        .clicked()
                    {
                        st.test_only_selected = !st.test_only_selected;
                    }

                    let kind_items = [
                        ("HTTP + ping", selected_kind == TestKind::Standard),
                        ("DPI Checker", selected_kind == TestKind::Dpi),
                    ];
                    if let Some(index) = style::segmented_test_kind(ui, &kind_items, !running) {
                        st.test_kind = if index == 0 {
                            TestKind::Standard
                        } else {
                            TestKind::Dpi
                        };
                    }
                },
            );
        });

        ui.add_space(8.0);

        let effective_total = if test_state.total > 0 {
            test_state.total
        } else {
            strategies_len
        };
        let progress_text = format!("{}/{}", test_state.current, effective_total);
        let progress_label = if test_state.running {
            if test_state.current_name.is_empty() {
                "Подготовка…".to_string()
            } else {
                test_state.current_name.clone()
            }
        } else if test_state.reports.is_empty() && test_state.dpi_reports.is_empty() {
            "Готово".to_string()
        } else if test_state.started_at.is_empty() {
            "Последний запуск".to_string()
        } else {
            format!("Последний запуск · {}", test_state.started_at)
        };
        progress_row(ui, 18.0, &progress_label, &progress_text);

        ui.add_space(6.0);

        if test_state.kind == TestKind::Dpi {
            if test_state.dpi_reports.is_empty() {
                if running {
                    empty_state(
                        ui,
                        "◌",
                        "Загрузка suite и запуск первой стратегии…",
                        "Проверка DPI-checkers выполняется для каждой выбранной стратегии",
                        true,
                    );
                } else {
                    empty_state(
                        ui,
                        "⇄",
                        "Результатов DPI-теста пока нет",
                        "Тестер запускает каждую стратегию, проверяет зависание после 16–20 КБ и останавливает winws2",
                        true,
                    );
                }
            } else {
                let reports = test_state.dpi_reports.clone();
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    for report in &reports {
                        if dpi_report_row(ui, report) {
                            open_details = Some(DetailsModal::Dpi(report.clone()));
                        }
                    }
                });
            }
        } else if test_state.reports.is_empty() && !running {
            empty_state(
                ui,
                "▶",
                "Результатов теста пока нет",
                "Тестер запускает каждую стратегию, проверяет все цели и автоматически останавливает winws2",
                true,
            );
        } else if test_state.reports.is_empty() {
            empty_state(
                ui,
                "◌",
                "Запуск первой стратегии…",
                "Пожалуйста, подождите, идёт проверка целей",
                true,
            );
        } else {
            let sorted = tester::sorted_reports(&test_state.reports);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                for report in &sorted {
                    if report_row(ui, report) {
                        open_details = Some(DetailsModal::Standard(report.clone()));
                    }
                }
            });
        }
    });

    if let Some(details) = open_details {
        st.details = Some(details);
    }
}

// ---------------------------------------------------------------------------
// Modals & toast
// ---------------------------------------------------------------------------

fn modal_frame() -> Frame {
    Frame::new()
        .fill(style::CARD)
        .stroke(Stroke::new(1.0, style::BORDER_STRONG))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(18))
}

fn apply_strategy(st: &mut UiState, paths: &AppPaths, strategy_id: &str, fallback_name: &str) {
    let found = st
        .strategies
        .iter()
        .find(|strategy| strategy.id == strategy_id)
        .map(|strategy| (strategy.id.clone(), strategy.name.clone()));
    let Some((id, name)) = found else {
        st.show_toast(
            ToastKind::Error,
            format!("Стратегия не найдена: {fallback_name}"),
        );
        return;
    };
    st.settings.strategy = Some(id);
    st.persist(paths);
    st.add_log(format!("Выбрана стратегия: {name}"));
    st.show_toast(ToastKind::Ok, format!("Применена стратегия: {name}"));
}

fn target_row(ui: &mut Ui, target: &tester::TargetResult) {
    Frame::new()
        .fill(style::CARD_ALT)
        .stroke(Stroke::new(1.0, style::BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                style::chip(
                    ui,
                    if target.ok { "OK" } else { "FAIL" },
                    if target.ok {
                        Tone::Success
                    } else {
                        Tone::Danger
                    },
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new(&target.key)
                            .size(11.0)
                            .strong()
                            .color(style::TEXT),
                    );
                    ui.label(
                        RichText::new(&target.detail)
                            .size(9.6)
                            .color(style::MUTED_DIM),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} мс", target.latency_ms))
                            .size(10.5)
                            .color(style::MUTED),
                    );
                    if target.ping_ok {
                        style::chip_dot(ui, "ping", Tone::Success);
                    } else {
                        style::chip(ui, "ping", Tone::Neutral);
                    }
                });
            });
        });
}

fn dpi_target_row(ui: &mut Ui, target: &dpi::DpiTarget) {
    let (tone, headline) = if target.warned() {
        (Tone::Danger, target.headline())
    } else if target.has_failure() {
        (Tone::Warn, target.headline())
    } else {
        (Tone::Success, target.headline())
    };
    let row_fill = if target.warned() {
        Color32::from_rgba_unmultiplied(255, 93, 122, 10)
    } else if target.has_failure() {
        Color32::from_rgba_unmultiplied(255, 198, 92, 8)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 31)
    };
    let row_border = if target.warned() {
        Color32::from_rgba_unmultiplied(255, 93, 122, 56)
    } else if target.has_failure() {
        Color32::from_rgba_unmultiplied(255, 198, 92, 51)
    } else {
        style::BORDER_SOFT
    };
    Frame::new()
        .fill(row_fill)
        .stroke(Stroke::new(1.0, row_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(7, 6))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                style::chip(ui, &target.country, Tone::Neutral);
                ui.label(
                    RichText::new(&target.id)
                        .size(11.0)
                        .strong()
                        .color(style::TEXT),
                );
                ui.label(
                    RichText::new(format!("{} · {}", target.provider, target.host))
                        .size(9.6)
                        .color(style::MUTED_DIM),
                );
                style::chip(ui, &headline, tone);
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                for check in &target.checks {
                    let check_tone = match check.status.css_class() {
                        "ok" => Tone::Success,
                        "unsup" => Tone::Neutral,
                        "bad" => Tone::Warn,
                        "blocked" => Tone::Danger,
                        _ => Tone::Neutral,
                    };
                    let time = if check.time_secs >= 0.0 {
                        format!("{:.2} с", check.time_secs)
                    } else {
                        "—".to_string()
                    };
                    let text = format!(
                        "{} {} · ↑{:.1} КБ ↓{:.1} КБ · {}",
                        check.label,
                        check.code,
                        check.up_kb(),
                        check.down_kb(),
                        time
                    );
                    style::chip(ui, &text, check_tone);
                }
            });
        });
}

fn details_modal(ctx: &egui::Context, st: &mut UiState, paths: &AppPaths) {
    let Some(details) = st.details.clone() else {
        return;
    };
    let mut apply = false;
    let mut close = false;

    let modal = egui::Modal::new(egui::Id::unique("details-modal"))
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(600.0);
            match &details {
                DetailsModal::Standard(report) => {
                    style::heading(ui, "Проверка стратегии");
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&report.strategy_name)
                            .size(16.0)
                            .strong()
                            .color(style::TEXT),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        let tone =
                            if report.error.is_some() || (report.passed == 0 && report.total > 0) {
                                Tone::Danger
                            } else if report.total > 0 && report.passed == report.total {
                                Tone::Success
                            } else if report.passed > 0 {
                                Tone::Warn
                            } else {
                                Tone::Neutral
                            };
                        style::chip_dot(
                            ui,
                            &format!(
                                "{}/{} успешно · среднее {} мс",
                                report.passed, report.total, report.avg_ping_ms
                            ),
                            tone,
                        );
                        if !report.launched {
                            style::chip(ui, "не запущена", Tone::Warn);
                        }
                    });
                    if let Some(err) = &report.error {
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(style::DANGER_BG)
                            .stroke(Stroke::new(1.0, style::DANGER))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(RichText::new(err).size(11.0).color(style::DANGER));
                            });
                    }
                    ui.add_space(10.0);
                    if report.targets.is_empty() {
                        style::muted(ui, "Подробные данные по целям отсутствуют.");
                    } else {
                        ScrollArea::vertical()
                            .id_salt("details-standard-targets")
                            .max_height(340.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.spacing_mut().item_spacing.y = 6.0;
                                for target in &report.targets {
                                    target_row(ui, target);
                                }
                            });
                    }
                }
                DetailsModal::Dpi(report) => {
                    style::heading(ui, "Проверка DPI");
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&report.strategy_name)
                            .size(16.0)
                            .strong()
                            .color(style::TEXT),
                    );
                    ui.add_space(6.0);
                    let blocked = report.blocked_targets();
                    let failed = report.failed_targets();
                    let ok = report.ok_targets();
                    let tone = if report.error.is_some() || blocked > 0 {
                        Tone::Danger
                    } else if failed > 0 {
                        Tone::Warn
                    } else {
                        Tone::Success
                    };
                    style::chip_dot(
                        ui,
                        &format!(
                            "{} целей · {} OK · {} с зависанием · {} с ошибкой",
                            report.targets.len(),
                            ok,
                            blocked,
                            failed
                        ),
                        tone,
                    );
                    if let Some(err) = &report.error {
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(style::DANGER_BG)
                            .stroke(Stroke::new(1.0, style::DANGER))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(RichText::new(err).size(11.0).color(style::DANGER));
                            });
                    }
                    ui.add_space(10.0);
                    if report.targets.is_empty() {
                        style::muted(ui, "Подробные данные по целям отсутствуют.");
                    } else {
                        ScrollArea::vertical()
                            .id_salt("details-dpi-targets")
                            .max_height(360.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.spacing_mut().item_spacing.y = 5.0;
                                for target in &report.targets {
                                    dpi_target_row(ui, target);
                                }
                            });
                    }
                }
            }
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if style::button(ui, "Применить стратегию", style::ButtonKind::Primary, true)
                    .clicked()
                {
                    apply = true;
                }
                if style::button(ui, "Закрыть", style::ButtonKind::Ghost, true).clicked() {
                    close = true;
                }
            });
        });

    if apply {
        match &details {
            DetailsModal::Standard(report) => {
                apply_strategy(st, paths, &report.strategy_id, &report.strategy_name);
            }
            DetailsModal::Dpi(report) => {
                apply_strategy(st, paths, &report.strategy_id, &report.strategy_name);
            }
        }
        st.details = None;
    } else if close || modal.should_close() {
        st.details = None;
    }
}

fn toast_overlay(ctx: &egui::Context, st: &mut UiState) {
    let Some(toast) = st.toast.clone() else {
        return;
    };
    let (tone, mark) = match toast.kind {
        ToastKind::Ok => (Tone::Success, "✓"),
        ToastKind::Error => (Tone::Danger, "×"),
        ToastKind::Info => (Tone::Accent, "i"),
    };
    let border = tone.colors().2;
    egui::Area::new(egui::Id::unique("toast-overlay"))
        .anchor(egui::Align2::RIGHT_BOTTOM, [-18.0, -18.0])
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            let inner = Frame::new()
                .fill(style::TOAST_BG)
                .stroke(Stroke::new(1.0, border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_max_width(420.0);
                    ui.horizontal(|ui| {
                        style::chip(ui, mark, tone);
                        ui.label(RichText::new(&toast.text).size(12.0).color(style::TEXT));
                    });
                });
            let rect = inner.response.rect;
            let response = ui
                .interact(rect, ui.make_persistent_id("toast-click"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text("Нажмите, чтобы закрыть");
            if response.hovered() {
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(10),
                    Stroke::new(1.0, style::ACCENT),
                    StrokeKind::Inside,
                );
            }
            if response.clicked() {
                st.toast = None;
            }
        });
}
