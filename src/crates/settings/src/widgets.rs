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
    Camera,
    Terminal,
}

/// Crisp painted rounded phone logo badge next to the application title.
pub fn draw_app_logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let accent = ui.visuals().selection.bg_fill;
    let hi = ui.visuals().widgets.hovered.bg_stroke.color;
    p.rect_filled(rect, Rounding::same(size * 0.28), accent);
    // Subtle top sheen
    let top_half = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.center().y));
    p.rect_filled(
        top_half,
        Rounding { nw: size * 0.28, ne: size * 0.28, sw: 0.0, se: 0.0 },
        hi.linear_multiply(0.22),
    );
    let phone = rect.shrink2(Vec2::new(size * 0.27, size * 0.16));
    p.rect_stroke(phone, Rounding::same(3.0), Stroke::new(1.8_f32, Color32::WHITE));
    p.circle_filled(
        Pos2::new(phone.center().x, phone.bottom() - 3.2),
        1.4_f32,
        Color32::WHITE,
    );
    let cx = phone.center().x;
    let cy = phone.center().y - 1.0;
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(cx - 2.6, cy - 3.6),
            Pos2::new(cx + 3.6, cy),
            Pos2::new(cx - 2.6, cy + 3.6),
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
                    Pos2::new(c.x - r * 0.65, c.y - r * 0.88),
                    Pos2::new(c.x + r * 0.92, c.y),
                    Pos2::new(c.x - r * 0.65, c.y + r * 0.88),
                ],
                col,
                Stroke::NONE,
            ));
        }
        IconKind::Save => {
            let box_r = Rect::from_center_size(c, Vec2::splat(r * 1.85));
            p.rect_stroke(box_r, Rounding::same(2.0), s);
            let top = Rect::from_min_max(
                Pos2::new(box_r.left() + 2.5, box_r.top() + 1.0),
                Pos2::new(box_r.right() - 2.5, box_r.top() + 4.5),
            );
            p.rect_filled(top, Rounding::ZERO, col);
        }
        IconKind::Refresh => {
            p.circle_stroke(c, r * 0.82, s);
            p.line_segment(
                [Pos2::new(c.x + r * 0.25, c.y - r * 0.92), Pos2::new(c.x + r * 0.92, c.y - r * 0.25)],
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
            let f = Rect::from_center_size(Pos2::new(c.x, c.y + 1.0), Vec2::new(r * 2.0, r * 1.45));
            p.rect_stroke(f, Rounding::same(2.0), s);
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
            let b1 = Rect::from_center_size(Pos2::new(c.x - 1.5, c.y - 1.5), Vec2::splat(r * 1.35));
            let b2 = Rect::from_center_size(Pos2::new(c.x + 2.0, c.y + 2.0), Vec2::splat(r * 1.35));
            p.rect_stroke(b1, Rounding::same(1.5), s);
            p.rect_stroke(b2, Rounding::same(1.5), s);
        }
        IconKind::Camera => {
            let body = Rect::from_center_size(Pos2::new(c.x, c.y + 0.8), Vec2::new(r * 2.1, r * 1.45));
            p.rect_stroke(body, Rounding::same(2.0), s);
            p.circle_stroke(Pos2::new(c.x, c.y + 0.8), r * 0.44, s);
        }
        IconKind::Terminal => {
            let body = Rect::from_center_size(c, Vec2::new(r * 2.1, r * 1.55));
            p.rect_stroke(body, Rounding::same(2.0), s);
            p.line_segment([Pos2::new(c.x - r * 0.55, c.y - r * 0.25), Pos2::new(c.x - r * 0.15, c.y)], s);
            p.line_segment([Pos2::new(c.x - r * 0.55, c.y + r * 0.25), Pos2::new(c.x - r * 0.15, c.y)], s);
            p.line_segment([Pos2::new(c.x + r * 0.1, c.y + r * 0.25), Pos2::new(c.x + r * 0.6, c.y + r * 0.25)], s);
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

/// Visual row of clickable device icon tiles.
pub fn device_icon_picker(ui: &mut egui::Ui, current: &mut String, lang: Language) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for &(path, tr, en, bg, ac) in DEVICE_ICONS {
            let selected = current == path;
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
            let tip = match lang {
                Language::Tr => tr,
                Language::En => en,
            };
            let p = ui.painter();
            if selected {
                p.rect(
                    rect,
                    Rounding::same(9.0),
                    ac.linear_multiply(0.24),
                    Stroke::new(1.8_f32, ac),
                );
            } else if resp.hovered() {
                p.rect_filled(rect, Rounding::same(9.0), bg.linear_multiply(0.85));
            }
            draw_device_icon(p, rect.shrink(3.5), path);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
                *current = path.to_string();
                changed = true;
            }
        }
    });
    changed
}

/// Modern segmented pill tab (replaces raw Win98 selectable_value tabs).
pub fn segmented_tab(ui: &mut egui::Ui, selected: bool, label: &str, tooltip: &str) -> Response {
    let font = egui::FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let size = Vec2::new(galley.size().x + 24.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tooltip);

    let v = ui.visuals();
    let (bg, fg) = if selected {
        (v.selection.bg_fill, v.selection.stroke.color)
    } else if resp.hovered() {
        (v.widgets.hovered.bg_fill, v.text_color())
    } else {
        (Color32::TRANSPARENT, muted_color(ui))
    };

    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(7.5), bg);
    p.text(rect.center(), egui::Align2::CENTER_CENTER, label, font, fg);
    resp
}

/// Modern interactive toggle pill chip (replaces dense walls of raw checkboxes).
pub fn toggle_chip(ui: &mut egui::Ui, checked: &mut bool, label: &str, tooltip: &str) -> bool {
    let font = egui::FontId::proportional(12.2);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let size = Vec2::new(galley.size().x + 28.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tooltip);
    let clicked = resp.clicked();
    if clicked {
        *checked = !*checked;
    }

    let v = ui.visuals();
    let ac = v.selection.bg_fill;
    let (bg, stroke, dot_col, fg) = if *checked {
        (
            ac.linear_multiply(if v.dark_mode { 0.24 } else { 0.16 }),
            Stroke::new(1.2_f32, ac),
            if v.dark_mode { v.widgets.hovered.bg_stroke.color } else { ac },
            v.text_color(),
        )
    } else if resp.hovered() {
        (
            v.widgets.hovered.bg_fill,
            Stroke::new(1.0_f32, v.widgets.hovered.bg_stroke.color),
            muted_color(ui),
            v.text_color(),
        )
    } else {
        (
            v.extreme_bg_color,
            Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color),
            muted_color(ui).linear_multiply(0.55),
            muted_color(ui),
        )
    };

    let p = ui.painter();
    p.rect(rect, Rounding::same(99.0), bg, stroke);
    let dot_c = Pos2::new(rect.left() + 11.0, rect.center().y);
    if *checked {
        p.circle_filled(dot_c, 3.6, dot_col);
    } else {
        p.circle_stroke(dot_c, 3.4, Stroke::new(1.2_f32, dot_col));
    }
    p.text(
        Pos2::new(rect.left() + 20.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );
    clicked
}

/// Modern KPI metric tile for the ADB Hardware Monitor (fills column width evenly).
pub fn stat_tile(
    ui: &mut egui::Ui,
    title: &str,
    value: &str,
    sub: &str,
    progress: Option<f32>,
    tooltip: Option<&str>,
) {
    let v = ui.visuals().clone();
    let full_tip = match tooltip {
        Some(t) => format!("{}\n{}\n\n{}", value, sub, t),
        None => {
            if sub.is_empty() {
                value.to_string()
            } else {
                format!("{}\n{}", value, sub)
            }
        }
    };
    let frame_resp = egui::Frame::none()
        .fill(v.extreme_bg_color)
        .stroke(Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(11.0, 9.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(74.0);
            ui.label(egui::RichText::new(title).size(10.8).strong().color(muted_color(ui)));
            ui.add_space(2.0);
            ui.add(egui::Label::new(egui::RichText::new(value).size(14.0).strong()).truncate());
            if let Some(frac) = progress {
                ui.add_space(2.0);
                let f = frac.clamp(0.0, 1.0);
                let (bar_rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width().max(60.0), 5.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(bar_rect, Rounding::same(99.0), v.widgets.inactive.bg_fill);
                let fill_col = if f > 0.85 {
                    v.error_fg_color
                } else if f > 0.65 {
                    v.warn_fg_color
                } else {
                    v.selection.bg_fill
                };
                let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(bar_rect.width() * f, bar_rect.height()));
                p.rect_filled(fill_rect, Rounding::same(99.0), fill_col);
            }
            if !sub.is_empty() {
                ui.add_space(1.0);
                ui.add(
                    egui::Label::new(egui::RichText::new(sub).size(11.0).color(muted_color(ui))).truncate(),
                );
            }
        })
        .response;
    frame_resp.on_hover_text(full_tip);
}

/// Crisp vector-icon + text button with modern rounded corners and hover states.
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
    let width = galley.size().x + 36.0;
    let height = 30.0;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(width, height),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
    .on_hover_text(tooltip);

    let v = ui.visuals();
    let (bg, border, fg) = if !enabled {
        (v.widgets.inactive.bg_fill.linear_multiply(0.65), v.widgets.noninteractive.bg_stroke.color, muted_color(ui))
    } else if primary {
        let base = v.selection.bg_fill;
        let fill = if resp.hovered() {
            v.widgets.hovered.bg_stroke.color
        } else {
            base
        };
        (fill, fill, v.selection.stroke.color)
    } else if resp.hovered() {
        (v.widgets.hovered.bg_fill, v.widgets.hovered.bg_stroke.color, v.text_color())
    } else {
        (v.widgets.inactive.bg_fill, v.widgets.noninteractive.bg_stroke.color, v.text_color())
    };

    let p = ui.painter();
    p.rect(rect, Rounding::same(8.0), bg, Stroke::new(1.0_f32, border));
    let icon_rect = Rect::from_min_size(Pos2::new(rect.left() + 8.0, rect.center().y - 8.5), Vec2::splat(17.0));
    paint_icon(p, icon_rect, icon, fg);
    p.text(
        Pos2::new(rect.left() + 28.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );
    resp
}

pub fn draw_flag(painter: &egui::Painter, rect: Rect, lang: Language) {
    let r = Rounding::same(2.5);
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
    let size = Vec2::new(50.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tooltip);

    let v = ui.visuals();
    let bg = if selected {
        v.selection.bg_fill
    } else if resp.hovered() {
        v.widgets.hovered.bg_fill
    } else {
        Color32::TRANSPARENT
    };
    let text_col = if selected { Color32::WHITE } else { muted_color(ui) };

    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(7.0), bg);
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
        (ProfileKind::Usb, true) => (Color32::from_rgb(20, 62, 88), Color32::from_rgb(125, 211, 252)),
        (ProfileKind::Usb, false) => (Color32::from_rgb(224, 242, 254), Color32::from_rgb(3, 105, 161)),
        (ProfileKind::TcpIp, true) => (Color32::from_rgb(17, 68, 56), Color32::from_rgb(110, 231, 183)),
        (ProfileKind::TcpIp, false) => (Color32::from_rgb(209, 250, 229), Color32::from_rgb(4, 120, 87)),
        (ProfileKind::Serial, true) => (Color32::from_rgb(78, 56, 22), Color32::from_rgb(253, 224, 71)),
        (ProfileKind::Serial, false) => (Color32::from_rgb(254, 243, 199), Color32::from_rgb(146, 64, 14)),
        (ProfileKind::CustomCommand, true) => (Color32::from_rgb(64, 42, 92), Color32::from_rgb(216, 180, 254)),
        (ProfileKind::CustomCommand, false) => (Color32::from_rgb(243, 232, 255), Color32::from_rgb(107, 33, 168)),
        (_, true) => (Color32::from_rgb(48, 54, 64), Color32::LIGHT_GRAY),
        (_, false) => (Color32::from_rgb(226, 232, 240), Color32::DARK_GRAY),
    };
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(99.0))
        .inner_margin(egui::Margin::symmetric(6.5, 1.5))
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
    ui.label(egui::RichText::new(label).color(muted_color(ui))).on_hover_text(tip);
    let mut ch = false;
    let display = if val.is_empty() { default_label } else { val.as_str() };
    let w = ui.available_width().clamp(90.0, 480.0);
    egui::ComboBox::from_id_salt(id)
        .width(w)
        .truncate()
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

/// Editable text field + compact preset dropdown (shows default_label as hint_text so it never overflows grid columns).
pub fn preset_text_row(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    val: &mut String,
    presets: &[&str],
    default_label: &str,
    tip: &str,
) -> bool {
    ui.label(egui::RichText::new(label).color(muted_color(ui))).on_hover_text(tip);
    let mut ch = false;
    let combo_w = 34.0;
    let gap = ui.spacing().item_spacing.x;
    let text_w = (ui.available_width() - combo_w - gap - 4.0).clamp(60.0, 480.0);
    ui.horizontal(|ui| {
        ch |= ui
            .add(
                egui::TextEdit::singleline(val)
                    .hint_text(default_label)
                    .margin(egui::Margin::symmetric(8.0, 5.0))
                    .desired_width(text_w),
            )
            .on_hover_text(tip)
            .changed();
        egui::ComboBox::from_id_salt(id)
            .width(combo_w)
            .selected_text("▾")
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
