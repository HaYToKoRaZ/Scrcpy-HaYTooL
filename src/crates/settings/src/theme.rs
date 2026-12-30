use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Rounding, Stroke, TextStyle, Theme};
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
    win: Color32,
    panel: Color32,
    card: Color32,
    input: Color32,
    border: Color32,
    text: Color32,
    accent: Color32,
    accent_hover: Color32,
    err: Color32,
    warn: Color32,
    btn_hover: Color32,
    btn_inactive: Color32,
    accent_fg: Color32,
}

fn build_visuals(p: Palette) -> egui::Visuals {
    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    v.panel_fill = p.panel;
    v.window_fill = p.win;
    v.extreme_bg_color = p.input;
    v.code_bg_color = p.input;
    v.faint_bg_color = p.card;
    v.window_rounding = Rounding::same(8.0);
    v.menu_rounding = Rounding::same(6.0);
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.override_text_color = Some(p.text);
    v.error_fg_color = p.err;
    v.warn_fg_color = p.warn;
    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent_fg);
    v.widgets.noninteractive.bg_fill = p.panel;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.inactive.bg_fill = p.btn_inactive;
    v.widgets.inactive.weak_bg_fill = p.btn_inactive;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.hovered.bg_fill = p.btn_hover;
    v.widgets.hovered.weak_bg_fill = p.btn_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_hover);
    v.widgets.active.bg_fill = p.accent;
    v.widgets.active.weak_bg_fill = p.accent;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent_fg);
    v
}

fn dark_palette() -> Palette {
    Palette {
        dark: true,
        win: Color32::from_rgb(16, 19, 25),
        panel: Color32::from_rgb(20, 24, 31),
        card: Color32::from_rgb(26, 32, 41),
        input: Color32::from_rgb(13, 16, 22),
        border: Color32::from_rgb(48, 58, 74),
        text: Color32::from_rgb(235, 240, 246),
        accent: Color32::from_rgb(31, 122, 112),
        accent_hover: Color32::from_rgb(46, 166, 152),
        err: Color32::from_rgb(244, 112, 120),
        warn: Color32::from_rgb(235, 185, 82),
        btn_hover: Color32::from_rgb(38, 47, 60),
        btn_inactive: Color32::from_rgb(30, 37, 48),
        accent_fg: Color32::WHITE,
    }
}

fn light_palette() -> Palette {
    Palette {
        dark: false,
        win: Color32::from_rgb(240, 243, 247),
        panel: Color32::from_rgb(246, 248, 251),
        card: Color32::from_rgb(255, 255, 255),
        input: Color32::from_rgb(255, 255, 255),
        border: Color32::from_rgb(202, 210, 222),
        text: Color32::from_rgb(24, 30, 42),
        accent: Color32::from_rgb(17, 112, 102),
        accent_hover: Color32::from_rgb(26, 142, 128),
        err: Color32::from_rgb(190, 42, 52),
        warn: Color32::from_rgb(172, 108, 0),
        btn_hover: Color32::from_rgb(220, 232, 238),
        btn_inactive: Color32::from_rgb(232, 238, 244),
        accent_fg: Color32::WHITE,
    }
}

fn youtube_palette() -> Palette {
    Palette {
        dark: true,
        win: Color32::from_rgb(24, 24, 24),
        panel: Color32::from_rgb(33, 33, 33),
        card: Color32::from_rgb(42, 42, 42),
        input: Color32::from_rgb(18, 18, 18),
        border: Color32::from_rgb(72, 72, 72),
        text: Color32::from_rgb(244, 244, 244),
        accent: Color32::from_rgb(220, 0, 44),
        accent_hover: Color32::from_rgb(255, 42, 76),
        err: Color32::from_rgb(255, 92, 108),
        warn: Color32::from_rgb(255, 196, 61),
        btn_hover: Color32::from_rgb(58, 58, 58),
        btn_inactive: Color32::from_rgb(46, 46, 46),
        accent_fg: Color32::WHITE,
    }
}

fn discord_palette() -> Palette {
    Palette {
        dark: true,
        win: Color32::from_rgb(30, 31, 34),
        panel: Color32::from_rgb(43, 45, 49),
        card: Color32::from_rgb(49, 51, 56),
        input: Color32::from_rgb(24, 25, 28),
        border: Color32::from_rgb(70, 74, 84),
        text: Color32::from_rgb(242, 243, 245),
        accent: Color32::from_rgb(88, 101, 242),
        accent_hover: Color32::from_rgb(114, 126, 248),
        err: Color32::from_rgb(242, 63, 67),
        warn: Color32::from_rgb(240, 178, 50),
        btn_hover: Color32::from_rgb(64, 68, 76),
        btn_inactive: Color32::from_rgb(56, 58, 64),
        accent_fg: Color32::WHITE,
    }
}

fn matrix_palette() -> Palette {
    Palette {
        dark: true,
        win: Color32::from_rgb(4, 11, 6),
        panel: Color32::from_rgb(7, 20, 11),
        card: Color32::from_rgb(12, 31, 18),
        input: Color32::from_rgb(3, 8, 4),
        border: Color32::from_rgb(28, 110, 48),
        text: Color32::from_rgb(168, 255, 190),
        accent: Color32::from_rgb(18, 148, 58),
        accent_hover: Color32::from_rgb(0, 230, 74),
        err: Color32::from_rgb(255, 92, 92),
        warn: Color32::from_rgb(212, 255, 66),
        btn_hover: Color32::from_rgb(20, 52, 28),
        btn_inactive: Color32::from_rgb(14, 38, 20),
        accent_fg: Color32::from_rgb(235, 255, 240),
    }
}

pub fn init_themes(ctx: &egui::Context, mode: ThemeMode) {
    init_fonts(ctx);
    ctx.set_visuals_of(Theme::Dark, build_visuals(dark_palette()));
    ctx.set_visuals_of(Theme::Light, build_visuals(light_palette()));

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(7.0, 5.0);
        style.spacing.button_padding = egui::vec2(9.0, 4.5);
        style.spacing.window_margin = egui::Margin::same(10.0);
        style.animation_time = 0.12;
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

pub fn card_frame(ui: &egui::Ui) -> egui::Frame {
    let v = ui.visuals();
    egui::Frame::none()
        .fill(v.faint_bg_color)
        .stroke(Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
}

pub fn muted_color(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(162, 174, 192)
    } else {
        Color32::from_rgb(86, 98, 118)
    }
}

pub fn ok_color(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(104, 224, 148)
    } else {
        Color32::from_rgb(20, 128, 66)
    }
}
