//! Native egui theme, fonts and reusable painted widgets.

use std::path::PathBuf;

use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily,
    FontId, Frame, Margin, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};

pub const BG: Color32 = Color32::from_rgb(11, 13, 18);
pub const CARD: Color32 = Color32::from_rgb(17, 20, 27);
pub const CARD_ALT: Color32 = Color32::from_rgb(14, 17, 23);
pub const SIDEBAR_BG: Color32 = BG;
pub const INPUT_BG: Color32 = Color32::from_rgb(17, 20, 27);
pub const SURFACE: Color32 = Color32::from_rgb(23, 27, 36);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(30, 35, 46);
pub const DIVIDER: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 15);
pub const BORDER: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 20);
pub const BORDER_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 10);
pub const BORDER_STRONG: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 32);
pub const TEXT: Color32 = Color32::from_rgb(236, 239, 245);
pub const MUTED: Color32 = Color32::from_rgb(146, 154, 171);
pub const MUTED_DIM: Color32 = Color32::from_rgb(101, 110, 128);
pub const ACCENT: Color32 = Color32::from_rgb(109, 140, 255);
pub const ACCENT_2: Color32 = Color32::from_rgb(156, 123, 255);
pub const ACCENT_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(109, 140, 255, 36);
pub const SUCCESS: Color32 = Color32::from_rgb(61, 220, 145);
pub const SUCCESS_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(61, 220, 145, 31);
pub const WARN: Color32 = Color32::from_rgb(255, 198, 92);
pub const WARN_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(255, 198, 92, 31);
pub const DANGER: Color32 = Color32::from_rgb(255, 93, 122);
pub const DANGER_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(255, 93, 122, 31);
pub const DANGER_BG: Color32 = Color32::from_rgba_unmultiplied_const(255, 93, 122, 20);
pub const TOAST_BG: Color32 = Color32::from_rgb(20, 23, 31);

/// Horizontal gutter around the working area.
pub const CONTENT_PAD_X: f32 = 28.0;

/// Maximum width of the working column and content sections.
pub const CONTENT_MAX_WIDTH: f32 = 760.0;

pub fn configure(ctx: &egui::Context) {
    configure_fonts(ctx);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        let mut visuals = egui::Visuals::dark();
        visuals.override_text_color = None;
        visuals.panel_fill = BG;
        visuals.window_fill = CARD;
        visuals.window_stroke = Stroke::new(1.0, BORDER_STRONG);
        visuals.window_corner_radius = CornerRadius::same(12);
        visuals.menu_corner_radius = CornerRadius::same(9);
        visuals.faint_bg_color = CARD_ALT;
        visuals.extreme_bg_color = INPUT_BG;
        visuals.text_edit_bg_color = Some(INPUT_BG);
        visuals.hyperlink_color = ACCENT;
        visuals.warn_fg_color = WARN;
        visuals.error_fg_color = DANGER;
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.interact_cursor = Some(CursorIcon::PointingHand);
        visuals.disabled_alpha = 0.45;

        let widgets = &mut visuals.widgets;
        widgets.noninteractive.bg_fill = CARD;
        widgets.noninteractive.weak_bg_fill = CARD;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, DIVIDER);
        widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        widgets.noninteractive.corner_radius = CornerRadius::same(8);

        widgets.inactive.bg_fill = INPUT_BG;
        widgets.inactive.weak_bg_fill = SURFACE;
        widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        widgets.inactive.corner_radius = CornerRadius::same(8);

        widgets.hovered.bg_fill = SURFACE_HOVER;
        widgets.hovered.weak_bg_fill = SURFACE_HOVER;
        widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
        widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
        widgets.hovered.corner_radius = CornerRadius::same(8);

        widgets.active.bg_fill = ACCENT_SOFT;
        widgets.active.weak_bg_fill = ACCENT_SOFT;
        widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
        widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
        widgets.active.corner_radius = CornerRadius::same(8);

        widgets.open.bg_fill = SURFACE;
        widgets.open.weak_bg_fill = SURFACE;
        widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
        widgets.open.fg_stroke = Stroke::new(1.0, TEXT);
        widgets.open.corner_radius = CornerRadius::same(8);

        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.interact_size = Vec2::new(36.0, 30.0);
        style.spacing.window_margin = Margin::same(12);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.icon_width = 14.0;
        style.spacing.icon_width_inner = 8.0;
        style.spacing.icon_spacing = 6.0;
        style.text_styles.insert(
            egui::TextStyle::Small,
            FontId::new(10.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            FontId::new(11.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            FontId::new(20.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            FontId::new(10.0, FontFamily::Monospace),
        );
    });
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let font_dir = windows_fonts_dir();

    let sans_candidates = [
        ("zapret-sans", font_dir.join("segoeui.ttf")),
        ("zapret-sans", font_dir.join("arial.ttf")),
        ("zapret-sans", font_dir.join("tahoma.ttf")),
        ("zapret-sans", font_dir.join("verdana.ttf")),
    ];
    let mono_candidates = [
        ("zapret-mono", font_dir.join("consola.ttf")),
        ("zapret-mono", font_dir.join("cour.ttf")),
        ("zapret-mono", font_dir.join("lucon.ttf")),
    ];
    let symbol_candidates = [
        ("zapret-symbols", font_dir.join("seguisym.ttf")),
        ("zapret-symbols-emoji", font_dir.join("seguiemj.ttf")),
    ];

    let mut loaded_paths: Vec<PathBuf> = Vec::new();
    if let Some((name, path)) = first_existing(&sans_candidates) {
        if let Ok(data) = std::fs::read(&path) {
            fonts
                .font_data
                .insert(name.to_string(), FontData::from_owned(data).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, name.to_string());
            loaded_paths.push(path);
        }
    }
    if let Some((name, path)) = first_existing(&mono_candidates) {
        if let Ok(data) = std::fs::read(&path) {
            fonts
                .font_data
                .insert(name.to_string(), FontData::from_owned(data).into());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, name.to_string());
            loaded_paths.push(path);
        }
    }
    for (name, path) in &symbol_candidates {
        if !path.is_file() || loaded_paths.iter().any(|loaded| loaded == path) {
            continue;
        }
        let Ok(data) = std::fs::read(path) else {
            continue;
        };
        fonts
            .font_data
            .insert((*name).to_string(), FontData::from_owned(data).into());
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push((*name).to_string());
        }
        loaded_paths.push(path.clone());
    }

    ctx.set_fonts(fonts);
}

fn windows_fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .or_else(|| std::env::var_os("SystemRoot"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("Fonts")
}

fn first_existing(candidates: &[(&'static str, PathBuf)]) -> Option<(&'static str, PathBuf)> {
    candidates
        .iter()
        .find(|(_, path)| path.is_file())
        .map(|(name, path)| (*name, path.clone()))
}

/// Lay out the working area in a compact, centred column (max `760` px wide).
///
/// The gutter comes from the central panel frame (`CONTENT_PAD_X`); on wide
/// windows the content stays readable instead of stretching rows to full width.
pub fn content_column(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let available = ui.available_width();
    let width = available.min(CONTENT_MAX_WIDTH).max(0.0);
    let origin = ui.cursor().min;
    let left = origin.x + ((available - width) * 0.5).max(0.0);
    let max_height = (ui.max_rect().bottom() - origin.y).max(0.0);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_size(
                egui::pos2(left, origin.y),
                Vec2::new(width, max_height),
            ))
            .layout(egui::Layout::top_down(Align::Min)),
    );
    child.set_width(width);
    child.set_max_width(width);
    add_contents(&mut child);
    let height = child.min_size().y;
    let outer = egui::Rect::from_min_size(origin, Vec2::new(available, height));
    ui.advance_cursor_after_rect(outer);
}

/// Subtle section caption that replaces heavy card headers.
pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.0).strong().color(MUTED));
}

/// Very soft translucent section backing that separates groups without
/// returning to bright heavy card borders.
pub fn section_frame() -> Frame {
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 6))
        .stroke(Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 15),
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 12))
}

/// Render `add_contents` inside a full-width soft section backing.
pub fn section_box<R>(
    ui: &mut Ui,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    section_frame().show(ui, |ui| {
        let width = ui.available_width().min(CONTENT_MAX_WIDTH);
        ui.set_min_width(width);
        ui.set_max_width(width);
        add_contents(ui)
    })
}

/// Colored dot followed by plain status text (`• winws2: работает`).
pub fn status_dot(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), FontId::proportional(11.5), MUTED);
    let size = Vec2::new(galley.size().x + 15.0, 18.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .circle_filled(egui::pos2(rect.left() + 4.0, rect.center().y), 3.0, color);
        ui.painter().galley(
            egui::pos2(rect.left() + 13.0, rect.center().y - galley.size().y / 2.0),
            galley,
            MUTED,
        );
    }
    response
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(13.0).strong().color(TEXT));
}

pub fn muted(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.0).color(MUTED));
}

pub fn small_hint(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(9.5).color(MUTED_DIM)).wrap());
}

/// Compact tooltip used by the maintenance action buttons.
pub fn hint_tooltip(response: Response, text: &str) -> Response {
    let mut tooltip = egui::Tooltip::for_enabled(&response);
    let popup = tooltip.popup.frame(
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER_STRONG))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(8, 6)),
    );
    tooltip.popup = popup.width(260.0);
    tooltip.show(|ui| {
        ui.set_max_width(260.0);
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
        ui.add(egui::Label::new(RichText::new(text).size(11.5).color(TEXT)).wrap());
    });
    response
}

/// Round status marker used inside toast notifications (16 px diameter).
pub fn toast_status_icon(ui: &mut Ui, mark: &str, tone: Tone) {
    let (fg, bg, border) = tone.colors();
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let center = rect.center();
        ui.painter().circle_filled(center, 8.0, bg);
        ui.painter()
            .circle_stroke(center, 8.0, Stroke::new(1.0, border));
        let galley = ui
            .painter()
            .layout_no_wrap(mark.to_string(), FontId::proportional(9.5), fg);
        ui.painter()
            .galley(center - galley.size() * 0.5, galley, fg);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warn,
    Danger,
}

impl Tone {
    pub fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            Self::Neutral => (
                MUTED,
                Color32::from_rgba_unmultiplied(255, 255, 255, 6),
                BORDER,
            ),
            Self::Accent => (
                ACCENT,
                ACCENT_SOFT,
                Color32::from_rgba_unmultiplied(109, 140, 255, 77),
            ),
            Self::Success => (
                SUCCESS,
                SUCCESS_SOFT,
                Color32::from_rgba_unmultiplied(61, 220, 145, 77),
            ),
            Self::Warn => (
                WARN,
                WARN_SOFT,
                Color32::from_rgba_unmultiplied(255, 198, 92, 77),
            ),
            Self::Danger => (
                DANGER,
                DANGER_SOFT,
                Color32::from_rgba_unmultiplied(255, 93, 122, 77),
            ),
        }
    }
}

pub fn chip(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    chip_inner(ui, text, tone, false)
}

pub fn chip_dot(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    chip_inner(ui, text, tone, true)
}

fn chip_inner(ui: &mut Ui, text: &str, tone: Tone, dot: bool) -> Response {
    let (fg, bg, border) = tone.colors();
    let font = FontId::proportional(10.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let dot_extra = if dot { 11.0 } else { 0.0 };
    let size = Vec2::new(galley.size().x + 18.0 + dot_extra, 23.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::same(12);
        ui.painter().rect_filled(rect, radius, bg);
        ui.painter()
            .rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
        let mut text_x = rect.left() + 9.0;
        if dot {
            ui.painter()
                .circle_filled(egui::pos2(rect.left() + 10.0, rect.center().y), 3.0, fg);
            text_x += 11.0;
        }
        let pos = egui::pos2(text_x, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, fg);
    }
    response
}

/// Small rounded counter badge used in card headers (`24`, `TCP + UDP`, ...).
pub fn count_badge(ui: &mut Ui, text: &str) -> Response {
    let font = FontId::proportional(10.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, MUTED);
    let size = Vec2::new((galley.size().x + 14.0).max(22.0), 22.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::same(7);
        ui.painter().rect_filled(
            rect,
            radius,
            Color32::from_rgba_unmultiplied(255, 255, 255, 8),
        );
        ui.painter()
            .rect_stroke(rect, radius, Stroke::new(1.0, BORDER), StrokeKind::Inside);
        let pos = egui::pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley, MUTED);
    }
    response
}

/// Small inline pill used for report tags and failure chips.
pub fn small_tag(ui: &mut Ui, text: &str, fg: Color32, bg: Color32, border: Color32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), FontId::proportional(8.8), fg);
    let size = Vec2::new(galley.size().x + 10.0, (galley.size().y + 4.0).max(12.0));
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::same(4);
        ui.painter().rect_filled(rect, radius, bg);
        ui.painter()
            .rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
        let pos = egui::pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley, fg);
    }
    response
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Segment,
    SegmentActive,
}

fn button_colors(kind: ButtonKind, hovered: bool) -> (Color32, Color32, Color32) {
    match kind {
        ButtonKind::Primary => (
            if hovered {
                Color32::from_rgb(127, 155, 255)
            } else {
                Color32::from_rgb(104, 128, 246)
            },
            Color32::from_rgba_unmultiplied(109, 140, 255, 102),
            Color32::WHITE,
        ),
        ButtonKind::Secondary => (
            if hovered {
                Color32::from_rgba_unmultiplied(255, 255, 255, 18)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 9)
            },
            if hovered { BORDER_STRONG } else { BORDER },
            TEXT,
        ),
        ButtonKind::Ghost => (
            if hovered {
                Color32::from_rgba_unmultiplied(255, 255, 255, 10)
            } else {
                Color32::TRANSPARENT
            },
            Color32::TRANSPARENT,
            if hovered { TEXT } else { MUTED },
        ),
        ButtonKind::Danger => (
            if hovered {
                Color32::from_rgba_unmultiplied(255, 93, 122, 38)
            } else {
                Color32::from_rgba_unmultiplied(255, 93, 122, 20)
            },
            Color32::from_rgba_unmultiplied(255, 93, 122, 71),
            Color32::from_rgb(255, 159, 178),
        ),
        ButtonKind::Segment => (
            if hovered {
                Color32::from_rgba_unmultiplied(255, 255, 255, 10)
            } else {
                Color32::TRANSPARENT
            },
            Color32::TRANSPARENT,
            if hovered { TEXT } else { MUTED },
        ),
        ButtonKind::SegmentActive => (
            Color32::from_rgba_unmultiplied(109, 140, 255, 45),
            Color32::from_rgba_unmultiplied(109, 140, 255, 77),
            TEXT,
        ),
    }
}

fn button_layout(height: f32) -> (f32, f32) {
    if height < 30.0 {
        (height, 9.0)
    } else if height < 32.5 {
        (height, 8.0)
    } else {
        (height, 12.0)
    }
}

fn button_font_size(height: f32) -> f32 {
    if height < 30.0 {
        10.5
    } else {
        11.0
    }
}

pub fn button(ui: &mut Ui, text: &str, kind: ButtonKind, enabled: bool) -> Response {
    button_inner(ui, text, kind, enabled, 33.0, 12.0)
}

pub fn small_button(ui: &mut Ui, text: &str, kind: ButtonKind, enabled: bool) -> Response {
    button_inner(ui, text, kind, enabled, 28.0, 9.0)
}

pub fn measure_button_width(ui: &Ui, text: &str, small: bool) -> f32 {
    let height = if small { 28.0 } else { 33.0 };
    let font = FontId::proportional(button_font_size(height));
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, TEXT);
    let pad_x = if small { 9.0 } else { 12.0 };
    (galley.size().x + pad_x * 2.0).max(36.0)
}

fn button_inner(
    ui: &mut Ui,
    text: &str,
    kind: ButtonKind,
    enabled: bool,
    height: f32,
    pad_x: f32,
) -> Response {
    let _ = button_layout(height);
    let (_, _, fg_normal) = button_colors(kind, false);
    let fg = if enabled { fg_normal } else { MUTED_DIM };
    let font = FontId::proportional(button_font_size(height));
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let desired = Vec2::new((galley.size().x + pad_x * 2.0).max(36.0), height);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    let hovered = enabled && response.hovered();
    if ui.is_rect_visible(rect) {
        let (mut fill, mut border, mut fg) = button_colors(kind, hovered);
        if !enabled {
            fill = match kind {
                ButtonKind::Primary => Color32::from_rgba_unmultiplied(104, 128, 246, 110),
                ButtonKind::Danger => Color32::from_rgba_unmultiplied(255, 93, 122, 12),
                ButtonKind::Secondary => Color32::from_rgba_unmultiplied(255, 255, 255, 6),
                _ => Color32::TRANSPARENT,
            };
            border = if kind == ButtonKind::Ghost || kind == ButtonKind::Segment {
                Color32::TRANSPARENT
            } else {
                BORDER
            };
            fg = MUTED_DIM;
        }
        if enabled && response.is_pointer_button_down_on() {
            fill = fill.gamma_multiply(0.86);
        }
        let radius = CornerRadius::same(if height < 30.0 { 8 } else { 9 });
        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, radius, fill);
        }
        if border != Color32::TRANSPARENT {
            ui.painter()
                .rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
        }
        let pos = egui::pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley, fg);
    }
    if enabled && response.hovered() {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

fn paint_segment(
    ui: &Ui,
    rect: egui::Rect,
    label: &str,
    active: bool,
    enabled: bool,
    hovered: bool,
) {
    let (fill, border, fg) = if active {
        button_colors(ButtonKind::SegmentActive, false)
    } else {
        button_colors(ButtonKind::Segment, hovered)
    };
    let radius = CornerRadius::same(7);
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, radius, fill);
    }
    if border != Color32::TRANSPARENT {
        ui.painter()
            .rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
    }
    let fg = if enabled { fg } else { MUTED_DIM };
    let font_size = if rect.height() < 27.0 { 10.0 } else { 11.0 };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(font_size),
        fg,
    );
}

pub fn segmented_sized(
    ui: &mut Ui,
    width: f32,
    items: &[(&str, bool)],
    enabled: bool,
) -> Option<usize> {
    let columns = items.len().max(1);
    segmented_grid_sized(ui, width, items, enabled, columns, 29.0)
}

const TEST_KIND_WIDTH: f32 = 220.0;

pub fn test_kind_switch_width() -> f32 {
    TEST_KIND_WIDTH
}

/// Fixed-size test-kind segmented switch (`HTTP + ping` | `DPI Checker`).
///
/// The whole control is exactly 220×28 px: two equal 110 px segments with no gap,
/// each label painted strictly in the centre of its segment.
pub fn segmented_test_kind(ui: &mut Ui, items: &[(&str, bool)], enabled: bool) -> Option<usize> {
    const WIDTH: f32 = TEST_KIND_WIDTH;
    const HEIGHT: f32 = 28.0;
    let columns = items.len().max(1);
    let cell_width = WIDTH / columns as f32;
    let mut clicked = None;
    let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(WIDTH, HEIGHT), Sense::hover());
    if ui.is_rect_visible(outer_rect) {
        ui.painter().rect_filled(
            outer_rect,
            CornerRadius::same(8),
            Color32::from_rgba_unmultiplied(255, 255, 255, 5),
        );
        ui.painter().rect_stroke(
            outer_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, DIVIDER),
            StrokeKind::Inside,
        );
    }
    for (index, (label, active)) in items.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(
                outer_rect.left() + cell_width * index as f32 + 2.0,
                outer_rect.top() + 2.0,
            ),
            Vec2::new((cell_width - 4.0).max(4.0), HEIGHT - 4.0),
        );
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(
            rect,
            ui.scope_id().with(("segmented_test_kind", index)),
            sense,
        );
        let hovered = enabled && response.hovered();
        if ui.is_rect_visible(rect) {
            paint_segment(ui, rect, label, *active, enabled, hovered);
        }
        if enabled && response.clicked() {
            clicked = Some(index);
        }
        if enabled && response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }
    clicked
}

fn segmented_grid_sized(
    ui: &mut Ui,
    width: f32,
    items: &[(&str, bool)],
    enabled: bool,
    columns: usize,
    height: f32,
) -> Option<usize> {
    let mut clicked = None;
    let columns = columns.max(1);
    let width = width.max(60.0);
    let pad = 4.0;
    let gap = 5.0;
    let inner_width = (width - pad * 2.0).max(0.0);
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 5))
        .stroke(Stroke::new(1.0, DIVIDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.scope_builder(
                egui::UiBuilder::new().layout(egui::Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_min_width(inner_width);
                    ui.set_max_width(inner_width);
                    let cell_width =
                        ((inner_width - gap * (columns as f32 - 1.0)) / columns as f32).max(24.0);
                    let rows = items.len().div_ceil(columns);
                    for row in 0..rows {
                        if row > 0 {
                            ui.add_space(gap);
                        }
                        ui.allocate_ui_with_layout(
                            Vec2::new(inner_width, height),
                            egui::Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                ui.spacing_mut().item_spacing.y = 0.0;
                                for col in 0..columns {
                                    let index = row * columns + col;
                                    let Some((label, active)) = items.get(index) else {
                                        break;
                                    };
                                    let sense = if enabled {
                                        Sense::click()
                                    } else {
                                        Sense::hover()
                                    };
                                    let (rect, response) = ui
                                        .allocate_exact_size(Vec2::new(cell_width, height), sense);
                                    let hovered = enabled && response.hovered();
                                    if ui.is_rect_visible(rect) {
                                        paint_segment(ui, rect, label, *active, enabled, hovered);
                                    }
                                    if enabled && response.clicked() {
                                        clicked = Some(index);
                                    }
                                    if enabled && response.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    }
                                }
                            },
                        );
                    }
                },
            );
        });
    clicked
}

pub fn measure_checkbox_width(ui: &Ui, label: &str) -> f32 {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(10.5), TEXT);
    14.0 + 6.0 + galley.size().x
}

pub fn check_box(ui: &mut Ui, checked: bool, label: &str, enabled: bool) -> Response {
    let text_color = if !enabled {
        MUTED_DIM
    } else if checked {
        TEXT
    } else {
        MUTED
    };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(10.5), text_color);
    let desired = Vec2::new(14.0 + 6.0 + galley.size().x, 20.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    if ui.is_rect_visible(rect) {
        let box_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left(), rect.center().y - 7.0),
            Vec2::splat(14.0),
        );
        let fill = if checked { ACCENT } else { INPUT_BG };
        let border = if checked {
            ACCENT
        } else if enabled && response.hovered() {
            ACCENT
        } else {
            Color32::from_rgb(65, 74, 96)
        };
        ui.painter()
            .rect_filled(box_rect, CornerRadius::same(3), fill);
        ui.painter().rect_stroke(
            box_rect,
            CornerRadius::same(3),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        if checked {
            let mark = ui.painter().layout_no_wrap(
                "✓".to_string(),
                FontId::proportional(9.5),
                Color32::WHITE,
            );
            let pos = egui::pos2(
                box_rect.center().x - mark.size().x / 2.0,
                box_rect.center().y - mark.size().y / 2.0,
            );
            ui.painter().galley(pos, mark, Color32::WHITE);
        }
        ui.painter().galley(
            egui::pos2(rect.left() + 20.0, rect.center().y - galley.size().y / 2.0),
            galley,
            text_color,
        );
    }
    if enabled && response.hovered() {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

fn paint_vertical_bar(ui: &Ui, rect: egui::Rect) {
    let glow = rect.expand2(Vec2::new(2.0, 2.0));
    ui.painter().rect_filled(
        glow,
        CornerRadius::same(3),
        Color32::from_rgba_unmultiplied(109, 140, 255, 28),
    );
    let mut mesh = egui::Mesh::default();
    let index = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), ACCENT);
    mesh.colored_vertex(rect.right_top(), ACCENT);
    mesh.colored_vertex(rect.right_bottom(), ACCENT_2);
    mesh.colored_vertex(rect.left_bottom(), ACCENT_2);
    mesh.add_triangle(index, index + 1, index + 2);
    mesh.add_triangle(index, index + 2, index + 3);
    ui.painter().add(mesh);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavIcon {
    Home,
    Settings,
    Tests,
}

fn icon_sub_rect(origin: Pos2, x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(
        egui::pos2(origin.x + x, origin.y + y),
        Vec2::new(width, height),
    )
}

fn paint_home_icon(painter: &egui::Painter, origin: Pos2) {
    let roof = Color32::from_rgb(0xd9, 0x53, 0x2f);
    let facade = Color32::from_rgb(0xee, 0xf2, 0xf7);
    let door = Color32::from_rgb(0xe0, 0x7b, 0x39);
    let door_knob = Color32::from_rgb(0xb8, 0x5c, 0x24);
    let window_frame = Color32::from_rgb(0xcf, 0xd9, 0xe6);
    let window = Color32::from_rgb(0x25, 0x89, 0xbd);

    // Terracotta roof.
    let roof_points = vec![
        egui::pos2(origin.x + 8.0, origin.y + 1.4),
        egui::pos2(origin.x + 14.9, origin.y + 7.9),
        egui::pos2(origin.x + 1.1, origin.y + 7.9),
    ];
    painter.add(Shape::convex_polygon(roof_points, roof, Stroke::NONE));

    // Light facade.
    painter.rect_filled(
        icon_sub_rect(origin, 3.0, 7.6, 10.0, 6.8),
        CornerRadius::same(1),
        facade,
    );

    // Orange door on the left.
    painter.rect_filled(
        icon_sub_rect(origin, 4.5, 9.5, 2.7, 4.9),
        CornerRadius::same(1),
        door,
    );
    painter.circle_filled(
        egui::pos2(origin.x + 6.55, origin.y + 12.25),
        0.42,
        door_knob,
    );

    // Blue window on the right with a soft frame.
    painter.rect_filled(
        icon_sub_rect(origin, 8.4, 9.2, 4.1, 3.5),
        CornerRadius::same(1),
        window_frame,
    );
    painter.rect_filled(
        icon_sub_rect(origin, 8.85, 9.65, 3.2, 2.6),
        CornerRadius::same(1),
        window,
    );
}

fn paint_gear_icon(painter: &egui::Painter, origin: Pos2) {
    let body = Color32::from_rgb(0x84, 0x92, 0xa6);
    let ring = Color32::from_rgb(0xf1, 0xf5, 0xf9);
    let center_color = Color32::from_rgb(0x1d, 0x63, 0xb8);
    let center = egui::pos2(origin.x + 8.0, origin.y + 8.0);

    painter.circle_filled(center, 5.35, body);
    for tooth in 0..8 {
        let angle = tooth as f32 * std::f32::consts::TAU / 8.0;
        let (sin, cos) = angle.sin_cos();
        let radial = Vec2::new(cos, sin);
        let tangent = Vec2::new(-sin, cos);
        let base = center + radial * 4.6;
        let tip = center + radial * 7.45;
        let inner_half = 0.95;
        let outer_half = 0.68;
        let points = vec![
            base - tangent * inner_half,
            tip - tangent * outer_half,
            tip + tangent * outer_half,
            base + tangent * inner_half,
        ];
        painter.add(Shape::convex_polygon(points, body, Stroke::NONE));
    }
    painter.circle_filled(center, 3.85, ring);
    painter.circle_filled(center, 2.05, center_color);
}

fn paint_monitor_icon(painter: &egui::Painter, origin: Pos2) {
    let frame = Color32::from_rgb(0x64, 0x74, 0x8b);
    let screen = Color32::from_rgb(0xfe, 0xca, 0xca);
    let alert = Color32::from_rgb(0xdc, 0x26, 0x26);

    // Monitor frame and pink screen.
    painter.rect_filled(
        icon_sub_rect(origin, 1.2, 1.8, 13.6, 10.0),
        CornerRadius::same(1),
        frame,
    );
    painter.rect_filled(
        icon_sub_rect(origin, 2.7, 3.3, 10.6, 7.0),
        CornerRadius::same(1),
        screen,
    );

    // Stand neck and base.
    painter.rect_filled(
        icon_sub_rect(origin, 6.8, 11.4, 2.4, 1.9),
        CornerRadius::same(1),
        frame,
    );
    painter.rect_filled(
        icon_sub_rect(origin, 4.4, 12.9, 7.2, 1.5),
        CornerRadius::same(1),
        frame,
    );

    // Centered red exclamation mark.
    painter.rect_filled(
        icon_sub_rect(origin, 7.15, 4.7, 1.7, 3.5),
        CornerRadius::same(1),
        alert,
    );
    painter.circle_filled(egui::pos2(origin.x + 8.0, origin.y + 9.3), 0.9, alert);
}

pub fn nav_item(ui: &mut Ui, active: bool, icon: NavIcon, label: &str) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
    let hovered = response.hovered();
    if ui.is_rect_visible(rect) {
        let fill = if active {
            Color32::from_rgba_unmultiplied(109, 140, 255, 24)
        } else if hovered {
            Color32::from_rgba_unmultiplied(255, 255, 255, 7)
        } else {
            Color32::TRANSPARENT
        };
        let radius = CornerRadius::same(9);
        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, radius, fill);
        }
        if active {
            let bar = egui::Rect::from_min_size(
                egui::pos2(rect.left() - 14.0, rect.top() + 10.0),
                Vec2::new(2.5, rect.height() - 20.0),
            );
            paint_vertical_bar(ui, bar);
        }
        let icon_origin = egui::pos2(rect.left() + 11.0, rect.center().y - 8.0);
        match icon {
            NavIcon::Home => paint_home_icon(ui.painter(), icon_origin),
            NavIcon::Settings => paint_gear_icon(ui.painter(), icon_origin),
            NavIcon::Tests => paint_monitor_icon(ui.painter(), icon_origin),
        }
        let label_color = if active || hovered { TEXT } else { MUTED };
        let label_galley =
            ui.painter()
                .layout_no_wrap(label.to_string(), FontId::proportional(12.5), label_color);
        ui.painter().galley(
            egui::pos2(
                rect.left() + 37.0,
                rect.center().y - label_galley.size().y / 2.0,
            ),
            label_galley,
            label_color,
        );
    }
    if response.hovered() {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}
