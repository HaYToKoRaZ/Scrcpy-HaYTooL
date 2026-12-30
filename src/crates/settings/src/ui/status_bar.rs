use crate::app::SettingsApp;
use crate::theme::{muted_color, ok_color};
use eframe::egui;
use haytool_scrcpy_core::i18n::Texts;

pub fn render_status_bar(app: &SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let v = ctx.style().visuals.clone();

    egui::TopBottomPanel::bottom("status_bar")
        .frame(
            egui::Frame::none()
                .fill(v.window_fill)
                .stroke(egui::Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color))
                .inner_margin(egui::Margin::symmetric(12.0, 4.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (icon, color) = if app.status_is_err {
                    ("✖", ui.visuals().error_fg_color)
                } else {
                    ("●", ok_color(ui))
                };
                ui.label(egui::RichText::new(icon).color(color));
                ui.colored_label(color, &app.status_msg);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(info) = &app.update_banner {
                        if info.has_update {
                            let badge_col = ui.visuals().selection.bg_fill;
                            let btn = egui::Button::new(
                                egui::RichText::new(format!("↑ v{}", info.latest))
                                    .size(11.5)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(badge_col)
                            .rounding(egui::Rounding::same(10.0));
                            if ui
                                .add(btn)
                                .on_hover_text(txt.pick(
                                    "Yeni sürüm hazır! İndirmek için tıklayın.",
                                    "New version available! Click to open release page.",
                                ))
                                .clicked()
                            {
                                let url = if info.url.is_empty() {
                                    "https://github.com/HaYToKoRaZ/Scrcpy-HaYTooL/releases/latest"
                                } else {
                                    info.url.as_str()
                                };
                                ctx.open_url(egui::OpenUrl::new_tab(url));
                            }
                        }
                    }

                    let vis = app.cfg.visible_jumplist_count();
                    let total = app.cfg.profiles.len();
                    ui.label(
                        egui::RichText::new(format!(
                            "v{} | HaYTooL-Scrcpy.json | {}{}",
                            haytool_scrcpy_core::updater::APP_VERSION,
                            txt.status_profile_count(vis, total),
                            app.scrcpy_version
                        ))
                        .size(11.5)
                        .color(muted_color(ui)),
                    );
                    if ui
                        .add(
                            egui::Label::new(
                                egui::RichText::new("HaYTooL Portal")
                                    .size(11.5)
                                    .color(ui.visuals().selection.bg_fill),
                            )
                            .sense(egui::Sense::click()),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(txt.pick(
                            "Diğer HaYTooL uygulamaları: https://haytokoraz.github.io/",
                            "More HaYTooL apps: https://haytokoraz.github.io/",
                        ))
                        .clicked()
                    {
                        ctx.open_url(egui::OpenUrl::new_tab("https://haytokoraz.github.io/"));
                    }
                });
            });
        });
}
