use crate::theme::muted_color;
use eframe::egui::{self, Color32, Pos2, Rect, Response, Rounding, Sense, Stroke, Vec2};
use haytool_scrcpy_core::config::{Language, ProfileKind};

#[derive(Clone, Copy)]
pub enum IconKind {
    Save,
    Play,
    Refresh,
    Download,
    Folder,
    Plus,
    Copy,
}

/// Crisp painted rounded phone logo badge next to the application title.
pub fn draw_app_logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let accent = ui.visuals().selection.bg_fill;
    p.rect_filled(rect, Rounding::same(size * 0.24), accent);
    let phone = rect.shrink2(Vec2::new(size * 0.28, size * 0.16));
    p.rect_stroke(phone, Rounding::same(2.5), Stroke::new(1.8_f32, Color32::WHITE));
    p.circle_filled(
        Pos2::new(phone.center().x, phone.bottom() - 3.2),
        1.4_f32,
        Color32::WHITE,
    );
    // Tiny play triangle inside screen
    let cx = phone.center().x;
    let cy = phone.center().y - 1.0;
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(cx - 2.5, cy - 3.5),
            Pos2::new(cx + 3.5, cy),
            Pos2::new(cx - 2.5, cy + 3.5),
        ],
        Color32::WHITE,
        Stroke::NONE,
    ));
}

fn paint_icon(p: &egui::Painter, rect: Rect, kind: IconKind, col: Color32) {
    let s = Stroke::new(1.6_f32, col);
    let c = rect.center();
    let r = rect.height() * 0.36;
    match kind {
        IconKind::Play => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - r * 0.7, c.y - r * 0.9),
                    Pos2::new(c.x + r * 0.9, c.y),
                    Pos2::new(c.x - r * 0.7, c.y + r * 0.9),
                ],
                col,
                Stroke::NONE,
            ));
        }
        IconKind::Save => {
            let box_r = Rect::from_center_size(c, Vec2::splat(r * 1.9));
            p.rect_stroke(box_r, Rounding::same(1.5), s);
            let top = Rect::from_min_max(
                Pos2::new(box_r.left() + 2.5, box_r.top() + 1.0),
                Pos2::new(box_r.right() - 2.5, box_r.top() + 4.5),
            );
            p.rect_filled(top, Rounding::ZERO, col);
        }
        IconKind::Refresh => {
            p.circle_stroke(c, r * 0.85, s);
            p.line_segment(
                [Pos2::new(c.x + r * 0.3, c.y - r * 0.95), Pos2::new(c.x + r * 0.95, c.y - r * 0.3)],
                s,
            );
        }
        IconKind::Download => {
            p.line_segment([Pos2::new(c.x, c.y - r), Pos2::new(c.x, c.y + r * 0.5)], s);
            p.line_segment([Pos2::new(c.x - r * 0.6, c.y), Pos2::new(c.x, c.y + r * 0.6)], s);
            p.line_segment([Pos2::new(c.x + r * 0.6, c.y), Pos2::new(c.x, c.y + r * 0.6)], s);
            p.line_segment([Pos2::new(c.x - r * 0.85, c.y + r), Pos2::new(c.x + r * 0.85, c.y + r)], s);
        }
        IconKind::Folder => {
            let f = Rect::from_center_size(Pos2::new(c.x, c.y + 1.0), Vec2::new(r * 2.1, r * 1.5));
            p.rect_stroke(f, Rounding::same(1.5), s);
            p.line_segment(
                [Pos2::new(f.left(), f.top()), Pos2::new(f.left() + r * 0.8, f.top() - 2.2)],
                s,
            );
        }
        IconKind::Plus => {
            p.line_segment([Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)], s);
            p.line_segment([Pos2::new(c.x, c.y - r), Pos2::new(c.x, c.y + r)], s);
        }
        IconKind::Copy => {
            let b1 = Rect::from_center_size(Pos2::new(c.x - 1.5, c.y - 1.5), Vec2::splat(r * 1.4));
            let b2 = Rect::from_center_size(Pos2::new(c.x + 2.0, c.y + 2.0), Vec2::splat(r * 1.4));
            p.rect_stroke(b1, Rounding::same(1.0), s);
            p.rect_stroke(b2, Rounding::same(1.0), s);
        }
    }
}

/// Built-in device icons matching `main/icons/*.ico`.
pub const DEVICE_ICONS: &[(&str, &str, &str, Color32, Color32)] = &[
    ("icons/phone.ico",   "Telefon",  "Phone",   Color32::from_rgb(22, 38, 58),  Color32::from_rgb(56, 189, 248)),
    ("icons/tablet.ico",  "Tablet",   "Tablet",  Color32::from_rgb(24, 43, 54),  Color32::from_rgb(45, 212, 191)),
    ("icons/usb.ico",     "USB",      "USB",     Color32::from_rgb(20, 38, 56),  Color32::from_rgb(79, 195, 247)),
    ("icons/wifi.ico",    "Wi-Fi",    "Wi-Fi",   Color32::from_rgb(19, 42, 36),  Color32::from_rgb(63, 224, 176)),
    ("icons/audio.ico",   "Ses/Mic",  "Audio",   Color32::from_rgb(43, 30, 56),  Color32::from_rgb(199, 146, 234)),
    ("icons/camera.ico",  "Kamera",   "Camera",  Color32::from_rgb(42, 30, 46),  Color32::from_rgb(244, 114, 182)),
    ("icons/tv.ico",      "TV/Ekran", "TV",      Color32::from_rgb(30, 36, 56),  Color32::from_rgb(129, 140, 248)),
    ("icons/gamepad.ico", "Gamepad",  "Gamepad", Color32::from_rgb(38, 30, 52),  Color32::from_rgb(167, 139, 250)),
    ("icons/watch.ico",   "Saat",     "Watch",   Color32::from_rgb(38, 34, 22),  Color32::from_rgb(251, 191, 36)),
];

pub fn draw_device_icon(p: &egui::Painter, rect: Rect, icon_path: &str) {
    let key = icon_path.to_lowercase();
    let (bg, ac, kind) = if key.contains("tablet") {
        (Color32::from_rgb(24, 43, 54), Color32::from_rgb(45, 212, 191), "tablet")
    } else if key.contains("wifi") {
        (Color32::from_rgb(19, 42, 36), Color32::from_rgb(63, 224, 176), "wifi")
    } else if key.contains("audio") {
        (Color32::from_rgb(43, 30, 56), Color32::from_rgb(199, 146, 234), "audio")
    } else if key.contains("camera") {
        (Color32::from_rgb(42, 30, 46), Color32::from_rgb(244, 114, 182), "camera")
    } else if key.contains("tv") {
        (Color32::from_rgb(30, 36, 56), Color32::from_rgb(129, 140, 248), "tv")
    } else if key.contains("gamepad") {
        (Color32::from_rgb(38, 30, 52), Color32::from_rgb(167, 139, 250), "gamepad")
    } else if key.contains("watch") {
        (Color32::from_rgb(38, 34, 22), Color32::from_rgb(251, 191, 36), "watch")
    } else if key.contains("usb") {
        (Color32::from_rgb(20, 38, 56), Color32::from_rgb(79, 195, 247), "usb")
    } else {
        (Color32::from_rgb(22, 38, 58), Color32::from_rgb(56, 189, 248), "phone")
    };

    let c = rect.center();
    let r = rect.height() * 0.46;
    p.circle_filled(c, r, bg);
    let sw = (r * 0.14).max(1.2);
    let pw = Stroke::new(sw, Color32::WHITE);
    let pa = Stroke::new(sw, ac);

    match kind {
        "tablet" => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(r * 1.25, r * 0.9)), Rounding::same(2.0), pw);
            p.rect_filled(Rect::from_center_size(c, Vec2::new(r * 0.85, r * 0.6)), Rounding::ZERO, ac);
        }
        "wifi" => {
            p.circle_stroke(Pos2::new(c.x, c.y + r * 0.25), r * 0.62, pa);
            p.circle_stroke(Pos2::new(c.x, c.y + r * 0.25), r * 0.35, pa);
            p.circle_filled(Pos2::new(c.x, c.y + r * 0.25), r * 0.14, Color32::WHITE);
        }
        "audio" => {
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y - r * 0.15), Vec2::new(r * 0.42, r * 0.72)), Rounding::same(3.0), ac);
            p.line_segment([Pos2::new(c.x, c.y + r * 0.22), Pos2::new(c.x, c.y + r * 0.56)], pw);
            p.line_segment([Pos2::new(c.x - r * 0.32, c.y + r * 0.56), Pos2::new(c.x + r * 0.32, c.y + r * 0.56)], pw);
        }
        "camera" => {
            p.rect_stroke(Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.05), Vec2::new(r * 1.2, r * 0.8)), Rounding::same(2.0), pw);
            p.circle_stroke(Pos2::new(c.x, c.y + r * 0.05), r * 0.28, pa);
        }
        "tv" => {
            p.rect_stroke(Rect::from_center_size(Pos2::new(c.x, c.y - r * 0.08), Vec2::new(r * 1.25, r * 0.8)), Rounding::same(1.5), pw);
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y - r * 0.08), Vec2::new(r * 0.9, r * 0.48)), Rounding::ZERO, ac);
            p.line_segment([Pos2::new(c.x - r * 0.35, c.y + r * 0.52), Pos2::new(c.x + r * 0.35, c.y + r * 0.52)], pw);
        }
        "gamepad" => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(r * 1.22, r * 0.68)), Rounding::same(3.0), pw);
            p.line_segment([Pos2::new(c.x - r * 0.36, c.y), Pos2::new(c.x - r * 0.12, c.y)], pa);
            p.line_segment([Pos2::new(c.x - r * 0.24, c.y - r * 0.12), Pos2::new(c.x - r * 0.24, c.y + r * 0.12)], pa);
            p.circle_filled(Pos2::new(c.x + r * 0.26, c.y - r * 0.08), r * 0.1, ac);
            p.circle_filled(Pos2::new(c.x + r * 0.36, c.y + r * 0.1), r * 0.1, Color32::WHITE);
        }
        "watch" => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(r * 0.5, r * 1.35)), Rounding::same(1.0), pw);
            p.circle_filled(c, r * 0.48, ac);
            p.circle_stroke(c, r * 0.48, pw);
        }
        "usb" => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(r * 0.72, r * 1.15)), Rounding::same(2.0), pw);
            p.circle_filled(Pos2::new(c.x, c.y + r * 0.36), r * 0.12, ac);
        }
        _ => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(r * 0.72, r * 1.15)), Rounding::same(2.0), pw);
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y - r * 0.08), Vec2::new(r * 0.46, r * 0.66)), Rounding::ZERO, ac);
        }
    }
}

/// Visual row of clickable device icon badges (shows the icons directly, no text clutter).
pub fn device_icon_picker(ui: &mut egui::Ui, current: &mut String, lang: Language) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        for &(path, tr, en, bg, ac) in DEVICE_ICONS {
            let selected = current == path;
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
            let tip = match lang {
                Language::Tr => tr,
                Language::En => en,
            };
            let p = ui.painter();
            if selected {
                p.rect(
                    rect,
                    Rounding::same(6.0),
                    ac.linear_multiply(0.22),
                    Stroke::new(1.5_f32, ac),
                );
            } else if resp.hovered() {
                p.rect_filled(rect, Rounding::same(6.0), bg.linear_multiply(0.8));
            }
            draw_device_icon(p, rect.shrink(3.0), path);
            if resp.on_hover_text(tip).clicked() {
                *current = path.to_string();
                changed = true;
            }
        }
    });
    changed
}

/// Crisp vector-icon + text button with accent option for primary actions.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: IconKind,
    label: &str,
    tooltip: &str,
    primary: bool,
    enabled: bool,
) -> Response {
    let font = egui::FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let width = galley.size().x + 34.0;
    let height = 27.0;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(width, height),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let resp = resp.on_hover_text(tooltip);

    let v = ui.visuals();
    let (bg, border, fg) = if !enabled {
        (v.widgets.inactive.bg_fill, v.widgets.noninteractive.bg_stroke.color, muted_color(ui))
    } else if primary {
        let base = v.selection.bg_fill;
        let fill = if resp.hovered() {
            v.widgets.hovered.bg_stroke.color
        } else {
            base
        };
        (fill, base, v.selection.stroke.color)
    } else if resp.hovered() {
        (v.widgets.hovered.bg_fill, v.widgets.hovered.bg_stroke.color, v.text_color())
    } else {
        (v.widgets.inactive.bg_fill, v.widgets.noninteractive.bg_stroke.color, v.text_color())
    };

    let p = ui.painter();
    p.rect(rect, Rounding::same(6.0), bg, Stroke::new(1.0_f32, border));
    let icon_rect = Rect::from_min_size(Pos2::new(rect.left() + 7.0, rect.top() + 5.0), Vec2::splat(17.0));
    paint_icon(p, icon_rect, icon, fg);
    p.text(
        Pos2::new(rect.left() + 27.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );
    resp
}

pub fn draw_flag(painter: &egui::Painter, rect: Rect, lang: Language) {
    let r = Rounding::same(2.0);
    match lang {
        Language::Tr => {
            painter.rect_filled(rect, r, Color32::from_rgb(227, 10, 23));
            let h = rect.height();
            let c = Pos2::new(rect.left() + rect.width() * 0.40, rect.center().y);
            painter.circle_filled(c, h * 0.30, Color32::WHITE);
            painter.circle_filled(
                Pos2::new(c.x + h * 0.08, c.y),
                h * 0.24,
                Color32::from_rgb(227, 10, 23),
            );
            let star_c = Pos2::new(rect.left() + rect.width() * 0.63, rect.center().y);
            painter.circle_filled(star_c, h * 0.11, Color32::WHITE);
        }
        Language::En => {
            let navy = Color32::from_rgb(1, 33, 105);
            let red = Color32::from_rgb(200, 16, 46);
            painter.rect_filled(rect, r, navy);
            painter.line_segment([rect.left_top(), rect.right_bottom()], Stroke::new(2.2_f32, Color32::WHITE));
            painter.line_segment([rect.right_top(), rect.left_bottom()], Stroke::new(2.2_f32, Color32::WHITE));
            painter.line_segment([rect.left_top(), rect.right_bottom()], Stroke::new(1.0_f32, red));
            painter.line_segment([rect.right_top(), rect.left_bottom()], Stroke::new(1.0_f32, red));
            let cx = rect.center().x;
            let cy = rect.center().y;
            painter.line_segment([Pos2::new(rect.left(), cy), Pos2::new(rect.right(), cy)], Stroke::new(3.4_f32, Color32::WHITE));
            painter.line_segment([Pos2::new(cx, rect.top()), Pos2::new(cx, rect.bottom())], Stroke::new(3.4_f32, Color32::WHITE));
            painter.line_segment([Pos2::new(rect.left(), cy), Pos2::new(rect.right(), cy)], Stroke::new(1.8_f32, red));
            painter.line_segment([Pos2::new(cx, rect.top()), Pos2::new(cx, rect.bottom())], Stroke::new(1.8_f32, red));
        }
    }
    painter.rect_stroke(rect, r, Stroke::new(0.8_f32, Color32::from_black_alpha(120)));
}

pub fn flag_lang_button(ui: &mut egui::Ui, lang: Language, selected: bool, tooltip: &str) -> Response {
    let size = Vec2::new(49.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_text(tooltip);

    let v = ui.visuals();
    let bg = if selected {
        v.selection.bg_fill
    } else if resp.hovered() {
        v.widgets.hovered.bg_fill
    } else {
        v.widgets.inactive.bg_fill
    };
    let border = if selected {
        v.selection.bg_fill
    } else {
        v.widgets.noninteractive.bg_stroke.color
    };
    let text_col = if selected { Color32::WHITE } else { muted_color(ui) };

    let painter = ui.painter();
    painter.rect(rect, Rounding::same(6.0), bg, Stroke::new(1.0_f32, border));
    let flag_rect = Rect::from_min_size(Pos2::new(rect.left() + 6.0, rect.center().y - 5.5), Vec2::new(16.0, 11.0));
    draw_flag(painter, flag_rect, lang);
    painter.text(
        Pos2::new(rect.left() + 26.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        lang.code(),
        egui::FontId::proportional(11.5),
        text_col,
    );
    resp
}

pub fn kind_badge(ui: &mut egui::Ui, kind: &ProfileKind) {
    let dark = ui.visuals().dark_mode;
    let (bg, fg) = match (kind, dark) {
        (ProfileKind::Usb, true) => (Color32::from_rgb(25, 82, 112), Color32::from_rgb(160, 224, 255)),
        (ProfileKind::Usb, false) => (Color32::from_rgb(214, 236, 250), Color32::from_rgb(14, 78, 120)),
        (ProfileKind::TcpIp, true) => (Color32::from_rgb(28, 92, 74), Color32::from_rgb(164, 240, 208)),
        (ProfileKind::TcpIp, false) => (Color32::from_rgb(212, 242, 230), Color32::from_rgb(14, 96, 68)),
        (ProfileKind::Serial, true) => (Color32::from_rgb(92, 68, 30), Color32::from_rgb(255, 220, 150)),
        (ProfileKind::Serial, false) => (Color32::from_rgb(250, 236, 204), Color32::from_rgb(122, 78, 8)),
        (ProfileKind::CustomCommand, true) => (Color32::from_rgb(76, 52, 102), Color32::from_rgb(220, 196, 255)),
        (ProfileKind::CustomCommand, false) => (Color32::from_rgb(234, 222, 248), Color32::from_rgb(82, 42, 126)),
        (_, true) => (Color32::from_rgb(56, 62, 72), Color32::LIGHT_GRAY),
        (_, false) => (Color32::from_rgb(226, 230, 236), Color32::DARK_GRAY),
    };
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(4.0))
        .inner_margin(egui::Margin::symmetric(4.5, 1.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(kind.badge()).size(9.5).color(fg).strong());
        });
}

pub fn combo_row(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    val: &mut String,
    options: &[&str],
    default_label: &str,
    tip: &str,
) -> bool {
    ui.label(label).on_hover_text(tip);
    let mut ch = false;
    let display = if val.is_empty() { default_label } else { val.as_str() };
    egui::ComboBox::from_id_salt(id)
        .width(ui.available_width().max(110.0))
        .selected_text(display)
        .show_ui(ui, |ui| {
            if ui.selectable_label(val.is_empty(), default_label).clicked() {
                val.clear();
                ch = true;
            }
            for &opt in options {
                if ui.selectable_label(val == opt, opt).clicked() {
                    *val = opt.to_string();
                    ch = true;
                }
            }
        })
        .response
        .on_hover_text(tip);
    ui.end_row();
    ch
}

/// Editable text field + quick-select preset dropdown (for Bitrate, FPS, etc.).
pub fn preset_text_row(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    val: &mut String,
    presets: &[&str],
    default_label: &str,
    tip: &str,
) -> bool {
    ui.label(label).on_hover_text(tip);
    let mut ch = false;
    ui.horizontal(|ui| {
        let text_w = (ui.available_width() - 92.0).max(70.0);
        ch |= ui
            .add(egui::TextEdit::singleline(val).desired_width(text_w))
            .on_hover_text(tip)
            .changed();
        egui::ComboBox::from_id_salt(id)
            .width(84.0)
            .selected_text(if val.is_empty() { default_label } else { "▾" })
            .show_ui(ui, |ui| {
                if ui.selectable_label(val.is_empty(), default_label).clicked() {
                    val.clear();
                    ch = true;
                }
                for &opt in presets {
                    if ui.selectable_label(val == opt, opt).clicked() {
                        *val = opt.to_string();
                        ch = true;
                    }
                }
            })
            .response
            .on_hover_text(tip);
    });
    ui.end_row();
    ch
}
