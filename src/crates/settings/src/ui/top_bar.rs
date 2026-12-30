use crate::app::{ActiveTab, SettingsApp};
use crate::widgets::{draw_app_logo, flag_lang_button, icon_button, IconKind};
use eframe::egui;
use haytool_scrcpy_core::config::{Language, ThemeMode};
use haytool_scrcpy_core::i18n::Texts;
use haytool_scrcpy_core::runner::{launch_profile, run_adb_reset};

pub fn render_top_bar(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let v = ctx.style().visuals.clone();

    egui::TopBottomPanel::top("top_bar")
        .frame(
            egui::Frame::none()
                .fill(v.window_fill)
                .stroke(egui::Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color))
                .inner_margin(egui::Margin::symmetric(12.0, 7.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let brand_resp = ui
                    .horizontal(|ui| {
                        draw_app_logo(ui, 26.0);
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new("Scrcpy HaYTooL")
                                .size(18.0)
                                .strong()
                                .color(v.selection.bg_fill),
                        );
                        ui.label(
                            egui::RichText::new(txt.pick("Ayarlar", "Settings"))
                                .size(15.0)
                                .color(crate::theme::muted_color(ui)),
                        );
                    })
                    .response
                    .interact(egui::Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(txt.pick(
                        "Web sitesini aç: https://haytokoraz.github.io/Scrcpy-HaYTooL/",
                        "Open website: https://haytokoraz.github.io/Scrcpy-HaYTooL/",
                    ));
                if brand_resp.clicked() {
                    ctx.open_url(egui::OpenUrl::new_tab(
                        "https://haytokoraz.github.io/Scrcpy-HaYTooL/",
                    ));
                }
                ui.separator();

                let save_label = if app.dirty {
                    txt.btn_save_dirty()
                } else {
                    txt.btn_save()
                };
                if icon_button(ui, IconKind::Save, save_label, txt.tip_save(), true, true).clicked() {
                    app.save_and_refresh();
                }

                if icon_button(
                    ui,
                    IconKind::Play,
                    txt.pick("Başlat", "Launch"),
                    txt.tip_test_launch(),
                    false,
                    !app.cfg.profiles.is_empty(),
                )
                .clicked()
                {
                    if let Some(p) = app.cfg.profiles.get(app.selected).cloned() {
                        match launch_profile(&app.cfg, &p, &app.base_dir) {
                            Ok(_) => app.set_ok(txt.status_launched(&p.name)),
                            Err(e) => app.set_err(e),
                        }
                    }
                }

                if icon_button(
                    ui,
                    IconKind::Refresh,
                    txt.btn_adb_reset(),
                    txt.tip_adb_reset(),
                    false,
                    true,
                )
                .clicked()
                {
                    match run_adb_reset(&app.cfg, &app.base_dir) {
                        Ok(m) => app.set_ok(m),
                        Err(e) => app.set_err(e),
                    }
                }

                if icon_button(
                    ui,
                    IconKind::Download,
                    txt.btn_update(),
                    txt.tip_update(),
                    false,
                    !app.busy,
                )
                .clicked()
                {
                    app.start_scrcpy_update(ctx);
                }

                if icon_button(
                    ui,
                    IconKind::Folder,
                    txt.btn_folder(),
                    txt.tip_folder(),
                    false,
                    true,
                )
                .clicked()
                {
                    app.open_folder();
                }

                if ui
                    .add_enabled(!app.busy && !app.cfg.profiles.is_empty(), egui::Button::new(txt.pick("Ekran Görüntüsü", "Screenshot")))
                    .on_hover_text(txt.pick("Seçili profilden PNG ekran görüntüsü alır ve açar (main\\screenshots).", "Captures a PNG screenshot from the selected profile and opens it."))
                    .clicked()
                {
                    if let Some(p) = app.cfg.profiles.get(app.selected).cloned() {
                        app.take_profile_screenshot(ctx, p, true);
                    }
                }

                if ui
                    .button(txt.pick("Görüntüler", "Captures"))
                    .on_hover_text(txt.pick("main\\screenshots klasörünü açar.", "Opens main\\screenshots folder."))
                    .clicked()
                {
                    app.open_screenshots_folder();
                }

                if app.busy {
                    ui.add(egui::Spinner::new().size(15.0));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if flag_lang_button(ui, Language::En, app.cfg.language == Language::En, txt.tip_lang_en()).clicked() {
                        app.set_language(Language::En);
                    }
                    if flag_lang_button(ui, Language::Tr, app.cfg.language == Language::Tr, txt.tip_lang_tr()).clicked() {
                        app.set_language(Language::Tr);
                    }

                    ui.separator();

                    let mut theme = app.cfg.theme;
                    egui::ComboBox::from_id_salt("theme_combo")
                        .width(88.0)
                        .selected_text(theme.label(app.cfg.language))
                        .show_ui(ui, |ui| {
                            for m in ThemeMode::ALL {
                                ui.selectable_value(&mut theme, m, m.label(app.cfg.language));
                            }
                        })
                        .response
                        .on_hover_text(txt.tip_theme());
                    if theme != app.cfg.theme {
                        app.set_theme(ctx, theme);
                    }
                    ui.label(egui::RichText::new(txt.pick("Tema:", "Theme:")).color(crate::theme::muted_color(ui)));
                });
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut app.tab, ActiveTab::Profile, txt.tab_profile())
                    .on_hover_text(txt.pick("Cihaz profilleri ve scrcpy başlatma seçeneklerini düzenler.", "Edit device profiles and scrcpy launch options."));
                if ui
                    .selectable_value(&mut app.tab, ActiveTab::Apps, txt.tab_apps())
                    .on_hover_text(txt.pick("ADB ile APK yükleme, kaldırma ve uygulama kontrolü.", "Install, uninstall, and manage apps via ADB."))
                    .clicked()
                {
                    app.refresh_adb_devices(ctx);
                }
                if ui
                    .selectable_value(&mut app.tab, ActiveTab::Monitor, txt.pick("📊 Sistem İzleme", "📊 Device Monitor"))
                    .on_hover_text(txt.pick("Cihaz özellikleri, RAM, pil, GPU, ön plan uygulaması ve çalışan süreçler.", "Device specs, RAM, battery, GPU, foreground app, and running processes."))
                    .clicked()
                {
                    if app.selected_device.is_empty() {
                        app.refresh_adb_devices(ctx);
                    } else {
                        app.refresh_device_snapshot(ctx);
                    }
                }
            });
        });
}
