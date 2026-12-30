use crate::app::SettingsApp;
use crate::theme::{divider_color, muted_color, ok_color};
use eframe::egui;
use haytool_scrcpy_core::i18n::Texts;

pub fn render_status_bar(app: &SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let v = ctx.style().visuals.clone();

    egui::TopBottomPanel::bottom("status_bar")
        .show_separator_line(false)
        .frame(
            egui::Frame::none()
                .fill(v.widgets.noninteractive.bg_fill)
                .inner_margin(egui::Margin::symmetric(14.0, 6.0)),
        )
        .show(ctx, |ui| {
            let panel_rect = ui.max_rect();
            let y = panel_rect.top() - 5.5;
            ui.painter().line_segment(
                [egui::pos2(panel_rect.left() - 14.0, y), egui::pos2(panel_rect.right() + 14.0, y)],
                egui::Stroke::new(1.0_f32, divider_color(ui)),
            );

            ui.horizontal(|ui| {
                let color = if app.status_is_err {
                    ui.visuals().error_fg_color
                } else {
                    ok_color(ui)
                };
                // Right-aligned metadata rendered FIRST so the status message truncates cleanly
                // and never overlaps version / HaYTooL Portal on narrow windows.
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
                            .rounding(egui::Rounding::same(99.0));
                            if ui
                                .add(btn)
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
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
                            "v{} · {}{}",
                            haytool_scrcpy_core::updater::APP_VERSION,
                            txt.status_profile_count(vis, total),
                            app.scrcpy_version
                        ))
                        .size(11.5)
                        .color(muted_color(ui)),
                    );

                    ui.label(egui::RichText::new("·").size(11.5).color(muted_color(ui)));

                    if ui
                        .add(
                            egui::Label::new(
                                egui::RichText::new("HaYTooL Portal")
                                    .size(11.5)
                                    .strong()
                                    .color(ui.visuals().hyperlink_color),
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

                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let (dot_r, _) =
                            ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 3.6, color);
                        ui.add(
                            egui::Label::new(egui::RichText::new(&app.status_msg).size(12.0).color(
                                if app.status_is_err {
                                    color
                                } else {
                                    v.text_color()
                                },
                            ))
                            .truncate(),
                        )
                        .on_hover_text(&app.status_msg);
                    });
                });
            });
        });
}
