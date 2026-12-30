use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Rounding, Stroke, TextStyle,
    Theme,
};
use haytool_scrcpy_core::config::ThemeMode;
use std::fs;

/// Load native Windows Segoe UI & Consolas fonts so text renders razor-sharp
/// instead of egui's thin default Ubuntu-Light font.
pub fn init_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let candidates: &[(&str, &str, FontFamily, bool)] = &[
        ("segoe_ui", r"C:\Windows\Fonts\segoeui.ttf", FontFamily::Proportional, true),
        ("segoe_ui_sb", r"C:\Windows\Fonts\seguisb.ttf", FontFamily::Proportional, false),
        ("consolas", r"C:\Windows\Fonts\consola.ttf", FontFamily::Monospace, true),
    ];

    for (name, path, family, insert_first) in candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts.font_data.insert(name.to_string(), FontData::from_owned(bytes));
            if let Some(list) = fonts.families.get_mut(family) {
                if *insert_first {
                    list.insert(0, name.to_string());
                } else {
                    list.push(name.to_string());
                }
            }
        }
    }

    ctx.set_fonts(fonts);
}

struct Palette {
    dark: bool,
    canvas: Color32,
    sidebar: Color32,
    card: Color32,
    input: Color32,
    border: Color32,
    text: Color32,
    accent: Color32,
    accent_hover: Color32,
    err: Color32,
    warn: Color32,
    btn_inactive: Color32,
    btn_hover: Color32,
    accent_fg: Color32,
}

fn build_visuals(p: Palette) -> egui::Visuals {
    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    // Layered modern surfaces: canvas < sidebar < elevated card
    v.window_fill = p.canvas;
    v.panel_fill = p.canvas;
    v.faint_bg_color = p.card;
    v.extreme_bg_color = p.input;
    v.code_bg_color = p.input;

    // Smooth modern radii on windows, menus, and EVERY widget state
    let ctrl_r = Rounding::same(8.0);
    v.window_rounding = Rounding::same(12.0);
    v.menu_rounding = Rounding::same(10.0);
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 22.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if p.dark { 120 } else { 32 }),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 4.0),
        blur: 14.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if p.dark { 105 } else { 28 }),
    };

    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent_hover;
    v.error_fg_color = p.err;
    v.warn_fg_color = p.warn;
    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent_fg);

    // Noninteractive (labels, separators, frames)
    v.widgets.noninteractive.bg_fill = p.sidebar;
    v.widgets.noninteractive.weak_bg_fill = p.sidebar;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.rounding = ctrl_r;

    // Inactive buttons, combos, checkboxes
    v.widgets.inactive.bg_fill = p.btn_inactive;
    v.widgets.inactive.weak_bg_fill = p.btn_inactive;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.inactive.rounding = ctrl_r;
    v.widgets.inactive.expansion = 0.0;

    // Hovered controls — crisp accent border, no Win98 size jump
    v.widgets.hovered.bg_fill = p.btn_hover;
    v.widgets.hovered.weak_bg_fill = p.btn_hover;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_hover);
    v.widgets.hovered.rounding = ctrl_r;
    v.widgets.hovered.expansion = 0.0;

    // Active / pressed controls
    v.widgets.active.bg_fill = p.accent;
    v.widgets.active.weak_bg_fill = p.accent;
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.accent_fg);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent_hover);
    v.widgets.active.rounding = ctrl_r;
    v.widgets.active.expansion = 0.0;

    // Open combos / menus
    v.widgets.open.bg_fill = p.btn_hover;
    v.widgets.open.weak_bg_fill = p.btn_hover;
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.open.rounding = ctrl_r;
    v.widgets.open.expansion = 0.0;

    v.striped = true;
    v
}

fn dark_palette() -> Palette {
    Palette {
        dark: true,
        canvas: Color32::from_rgb(11, 14, 20),
        sidebar: Color32::from_rgb(15, 19, 27),
        card: Color32::from_rgb(20, 26, 36),
        input: Color32::from_rgb(12, 16, 23),
        border: Color32::from_rgb(38, 47, 62),
        text: Color32::from_rgb(236, 241, 249),
        accent: Color32::from_rgb(16, 152, 138),
        accent_hover: Color32::from_rgb(45, 212, 191),
        err: Color32::from_rgb(248, 113, 113),
        warn: Color32::from_rgb(251, 191, 36),
        btn_inactive: Color32::from_rgb(28, 35, 48),
        btn_hover: Color32::from_rgb(38, 48, 65),
        accent_fg: Color32::WHITE,
    }
}

fn light_palette() -> Palette {
    Palette {
        dark: false,
        canvas: Color32::from_rgb(243, 245, 249),
        sidebar: Color32::from_rgb(236, 240, 246),
        card: Color32::from_rgb(255, 255, 255),
        input: Color32::from_rgb(248, 250, 252),
        border: Color32::from_rgb(214, 221, 232),
        text: Color32::from_rgb(18, 24, 38),
        accent: Color32::from_rgb(13, 128, 116),
        accent_hover: Color32::from_rgb(20, 156, 142),
        err: Color32::from_rgb(210, 44, 56),
        warn: Color32::from_rgb(180, 108, 0),
        btn_inactive: Color32::from_rgb(236, 241, 248),
        btn_hover: Color32::from_rgb(223, 232, 243),
        accent_fg: Color32::WHITE,
    }
}

fn youtube_palette() -> Palette {
    Palette {
        dark: true,
        canvas: Color32::from_rgb(15, 15, 15),
        sidebar: Color32::from_rgb(22, 22, 22),
        card: Color32::from_rgb(30, 30, 30),
        input: Color32::from_rgb(18, 18, 18),
        border: Color32::from_rgb(52, 52, 52),
        text: Color32::from_rgb(244, 244, 244),
        accent: Color32::from_rgb(220, 16, 48),
        accent_hover: Color32::from_rgb(255, 62, 88),
        err: Color32::from_rgb(255, 96, 110),
        warn: Color32::from_rgb(255, 198, 64),
        btn_inactive: Color32::from_rgb(39, 39, 39),
        btn_hover: Color32::from_rgb(54, 54, 54),
        accent_fg: Color32::WHITE,
    }
}

fn discord_palette() -> Palette {
    Palette {
        dark: true,
        canvas: Color32::from_rgb(30, 31, 34),
        sidebar: Color32::from_rgb(38, 40, 45),
        card: Color32::from_rgb(46, 49, 55),
        input: Color32::from_rgb(25, 26, 29),
        border: Color32::from_rgb(63, 67, 76),
        text: Color32::from_rgb(242, 243, 245),
        accent: Color32::from_rgb(88, 101, 242),
        accent_hover: Color32::from_rgb(121, 132, 247),
        err: Color32::from_rgb(242, 63, 67),
        warn: Color32::from_rgb(240, 178, 50),
        btn_inactive: Color32::from_rgb(55, 58, 66),
        btn_hover: Color32::from_rgb(68, 72, 82),
        accent_fg: Color32::WHITE,
    }
}

fn matrix_palette() -> Palette {
    Palette {
        dark: true,
        canvas: Color32::from_rgb(4, 10, 6),
        sidebar: Color32::from_rgb(7, 17, 10),
        card: Color32::from_rgb(11, 26, 16),
        input: Color32::from_rgb(4, 11, 6),
        border: Color32::from_rgb(22, 86, 38),
        text: Color32::from_rgb(176, 255, 196),
        accent: Color32::from_rgb(18, 152, 60),
        accent_hover: Color32::from_rgb(38, 224, 96),
        err: Color32::from_rgb(255, 96, 96),
        warn: Color32::from_rgb(212, 255, 72),
        btn_inactive: Color32::from_rgb(15, 38, 22),
        btn_hover: Color32::from_rgb(22, 56, 32),
        accent_fg: Color32::from_rgb(238, 255, 242),
    }
}

pub fn init_themes(ctx: &egui::Context, mode: ThemeMode) {
    init_fonts(ctx);
    ctx.set_visuals_of(Theme::Dark, build_visuals(dark_palette()));
    ctx.set_visuals_of(Theme::Light, build_visuals(light_palette()));

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(9.0, 7.0);
        style.spacing.button_padding = egui::vec2(11.0, 5.5);
        style.spacing.window_margin = egui::Margin::same(14.0);
        style.spacing.interact_size = egui::vec2(38.0, 26.0);
        style.spacing.scroll = egui::style::ScrollStyle::floating();
        style.animation_time = 0.14;
        style.text_styles = [
            (TextStyle::Heading, FontId::new(17.5, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(12.2, FontFamily::Monospace)),
            (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
        ]
        .into();
    });

    apply_mode(ctx, mode);
}

pub fn apply_mode(ctx: &egui::Context, mode: ThemeMode) {
    match mode {
        ThemeMode::System => {
            ctx.set_visuals_of(Theme::Dark, build_visuals(dark_palette()));
            ctx.set_visuals_of(Theme::Light, build_visuals(light_palette()));
            ctx.set_theme(egui::ThemePreference::System);
        }
        ThemeMode::Dark => {
            let v = build_visuals(dark_palette());
            ctx.set_visuals_of(Theme::Dark, v.clone());
            ctx.set_theme(egui::ThemePreference::Dark);
            ctx.set_visuals(v);
        }
        ThemeMode::Light => {
            let v = build_visuals(light_palette());
            ctx.set_visuals_of(Theme::Light, v.clone());
            ctx.set_theme(egui::ThemePreference::Light);
            ctx.set_visuals(v);
        }
        ThemeMode::Youtube => {
            let v = build_visuals(youtube_palette());
            ctx.set_visuals_of(Theme::Dark, v.clone());
            ctx.set_theme(egui::ThemePreference::Dark);
            ctx.set_visuals(v);
        }
        ThemeMode::Discord => {
            let v = build_visuals(discord_palette());
            ctx.set_visuals_of(Theme::Dark, v.clone());
            ctx.set_theme(egui::ThemePreference::Dark);
            ctx.set_visuals(v);
        }
        ThemeMode::Matrix => {
            let v = build_visuals(matrix_palette());
            ctx.set_visuals_of(Theme::Dark, v.clone());
            ctx.set_theme(egui::ThemePreference::Dark);
            ctx.set_visuals(v);
        }
    }
    ctx.request_repaint();
}

/// Elevated modern surface card with subtle hairline border and generous padding.
pub fn card_frame(ui: &egui::Ui) -> egui::Frame {
    let v = ui.visuals();
    egui::Frame::none()
        .fill(v.faint_bg_color)
        .stroke(Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
}

/// Recessed pill track for segmented tab bars and filter bars.
pub fn pill_track_frame(ui: &egui::Ui) -> egui::Frame {
    let v = ui.visuals();
    egui::Frame::none()
        .fill(v.extreme_bg_color)
        .stroke(Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::same(3.0))
}

/// Subtle hairline border color from current theme.
pub fn divider_color(ui: &egui::Ui) -> Color32 {
    ui.visuals().widgets.noninteractive.bg_stroke.color
}

pub fn sidebar_fill(ui: &egui::Ui) -> Color32 {
    ui.visuals().widgets.noninteractive.bg_fill
}

pub fn muted_color(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(148, 163, 184)
    } else {
        Color32::from_rgb(92, 105, 126)
    }
}

pub fn ok_color(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(74, 222, 128)
    } else {
        Color32::from_rgb(21, 128, 61)
    }
}
