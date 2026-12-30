use crate::app::{ActiveTab, SettingsApp};
use crate::theme::{divider_color, muted_color, pill_track_frame, sidebar_fill};
use crate::widgets::{draw_app_logo, flag_lang_button, icon_button, segmented_tab, IconKind};
use eframe::egui;
use haytool_scrcpy_core::config::{Language, ThemeMode};
use haytool_scrcpy_core::i18n::Texts;
use haytool_scrcpy_core::runner::{launch_profile_bg, run_adb_reset, stop_scrcpy};

pub fn render_top_bar(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let v = ctx.style().visuals.clone();

    egui::TopBottomPanel::top("top_bar")
        .show_separator_line(false)
        .frame(
            egui::Frame::none()
                .fill(v.widgets.noninteractive.bg_fill)
                .inner_margin(egui::Margin::symmetric(14.0, 10.0)),
        )
        .show(ctx, |ui| {
            let panel_rect = ui.max_rect();
            let compact = ui.available_width() < 1260.0;
            ui.horizontal(|ui| {
                // Brand block (clickable -> project website)
                let url = "https://haytokoraz.github.io/Scrcpy-HaYTooL/";
                let tip = txt.pick(
                    "Web sitesini aç: https://haytokoraz.github.io/Scrcpy-HaYTooL/",
                    "Open website: https://haytokoraz.github.io/Scrcpy-HaYTooL/",
                );
                let mut open_site = false;
                let logo_r = ui
                    .horizontal(|ui| {
                        draw_app_logo(ui, 30.0);
                    })
                    .response
                    .interact(egui::Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(tip);
                if logo_r.clicked() {
                    open_site = true;
                }
                if ui
                    .add(
                        egui::Label::new(
                            egui::RichText::new("Scrcpy HaYTooL")
                                .size(17.5)
                                .strong()
                                .color(v.text_color()),
                        )
                        .sense(egui::Sense::click()),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(tip)
                    .clicked()
                {
                    open_site = true;
                }
                if open_site {
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                }

                ui.add_space(10.0);

                // Segmented main navigation pills right in the header
                pill_track_frame(ui).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        if segmented_tab(
                            ui,
                            app.tab == ActiveTab::Profile,
                            txt.pick("Cihaz Profilleri", "Device Profiles"),
                            txt.pick("Cihaz profilleri ve scrcpy başlatma seçeneklerini düzenler.", "Edit device profiles and scrcpy launch options."),
                        )
                        .clicked()
                        {
                            app.tab = ActiveTab::Profile;
                        }
                        if segmented_tab(
                            ui,
                            app.tab == ActiveTab::Apps,
                            txt.pick("APK ve Sistem (ADB)", "APK & System (ADB)"),
                            txt.pick("Cihaz bilgisi, RAM/GPU/Pil, çalışan süreçler, APK yükleme ve uygulama yönetimi.", "Device info, RAM/GPU/Battery, running processes, APK install, and app manager."),
                        )
                        .clicked()
                        {
                            app.tab = ActiveTab::Apps;
                            app.refresh_adb_devices(ctx);
                        }
                    });
                });

                if !compact {
                    ui.add_space(8.0);
                }

                if !compact {
                // Core actions
                let save_label = if app.dirty {
                    txt.pick("Kaydet ●", "Save ●")
                } else {
                    txt.pick("Kaydet", "Save")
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
                        match launch_profile_bg(&app.cfg, &p, &app.base_dir) {
                            Ok(_) => app.set_ok(txt.status_launched(&p.name)),
                            Err(e) => app.set_err(e),
                        }
                    }
                }

                if ui
                    .button(egui::RichText::new(txt.pick("■ Durdur", "■ Stop")).size(12.5).color(v.error_fg_color))
                    .on_hover_text(txt.pick(
                        "Çalışan scrcpy penceresini/oturumunu kapatır.",
                        "Closes the running scrcpy window/session.",
                    ))
                    .clicked()
                {
                    match stop_scrcpy() {
                        Ok(m) => app.set_ok(m),
                        Err(e) => app.set_err(e),
                    }
                }

                if ui
                    .button(egui::RichText::new(txt.pick("ADB Kapat", "Kill ADB")).size(12.5))
                    .on_hover_text(txt.pick(
                        "Tüm ADB bağlantılarını keser ve adb.exe sunucusunu tamamen kapatır (adb disconnect + kill-server).",
                        "Disconnects all ADB devices and kills the adb.exe server completely.",
                    ))
                    .clicked()
                {
                    match run_adb_reset(&app.cfg, &app.base_dir) {
                        Ok(m) => app.set_ok(m),
                        Err(e) => app.set_err(e),
                    }
                }

                if icon_button(
                    ui,
                    IconKind::Camera,
                    txt.pick("Görüntü Al", "Shot"),
                    txt.pick("Seçili profilden PNG ekran görüntüsü alır ve açar (main\\screenshots).", "Captures a PNG screenshot from the selected profile and opens it."),
                    false,
                    !app.busy && !app.cfg.profiles.is_empty(),
                )
                .clicked()
                {
                    if let Some(p) = app.cfg.profiles.get(app.selected).cloned() {
                        app.take_profile_screenshot(ctx, p, true);
                    }
                }

                // Secondary utilities tucked into a clean dropdown menu so header stays uncluttered
                ui.menu_button(
                    egui::RichText::new(txt.pick("Araçlar...", "Tools...")).size(13.0),
                    |ui| {
                        ui.set_min_width(190.0);
                        if ui
                            .button(txt.btn_adb_reset())
                            .on_hover_text(txt.tip_adb_reset())
                            .clicked()
                        {
                            match run_adb_reset(&app.cfg, &app.base_dir) {
                                Ok(m) => app.set_ok(m),
                                Err(e) => app.set_err(e),
                            }
                            ui.close_menu();
                        }
                        if ui
                            .add_enabled(!app.busy, egui::Button::new(txt.btn_update()))
                            .on_hover_text(txt.tip_update())
                            .clicked()
                        {
                            app.start_scrcpy_update(ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui
                            .button(txt.pick("Ekran Görüntüleri Klasörü", "Screenshots Folder"))
                            .on_hover_text(txt.pick("main\\screenshots klasörünü açar.", "Opens main\\screenshots folder."))
                            .clicked()
                        {
                            app.open_screenshots_folder();
                            ui.close_menu();
                        }
                        if ui
                            .button(txt.btn_folder())
                            .on_hover_text(txt.tip_folder())
                            .clicked()
                        {
                            app.open_folder();
                            ui.close_menu();
                        }
                    },
                );

                if app.busy {
                    ui.add(egui::Spinner::new().size(16.0));
                }
                }

                // Right-aligned preferences: Language pills + Theme selector
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_track_frame(ui).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if flag_lang_button(ui, Language::Tr, app.cfg.language == Language::Tr, txt.tip_lang_tr()).clicked() {
                                app.set_language(Language::Tr);
                            }
                            if flag_lang_button(ui, Language::En, app.cfg.language == Language::En, txt.tip_lang_en()).clicked() {
                                app.set_language(Language::En);
                            }
                        });
                    });

                    let mut theme = app.cfg.theme;
                    egui::ComboBox::from_id_salt("theme_combo")
                        .width(96.0)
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
                    ui.label(egui::RichText::new(txt.pick("Tema", "Theme")).size(12.0).color(muted_color(ui)));
                });
            });

            if compact {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let save_label = if app.dirty {
                        txt.pick("Kaydet ●", "Save ●")
                    } else {
                        txt.pick("Kaydet", "Save")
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
                            match launch_profile_bg(&app.cfg, &p, &app.base_dir) {
                                Ok(_) => app.set_ok(txt.status_launched(&p.name)),
                                Err(e) => app.set_err(e),
                            }
                        }
                    }
                    if ui
                        .button(egui::RichText::new(txt.pick("■ Durdur", "■ Stop")).size(12.5).color(v.error_fg_color))
                        .on_hover_text(txt.pick(
                            "Çalışan scrcpy penceresini/oturumunu kapatır.",
                            "Closes the running scrcpy window/session.",
                        ))
                        .clicked()
                    {
                        match stop_scrcpy() {
                            Ok(m) => app.set_ok(m),
                            Err(e) => app.set_err(e),
                        }
                    }
                    if ui
                        .button(egui::RichText::new(txt.pick("ADB Kapat", "Kill ADB")).size(12.5))
                        .on_hover_text(txt.pick(
                            "Tüm ADB bağlantılarını keser ve adb.exe sunucusunu tamamen kapatır.",
                            "Disconnects all ADB devices and kills the adb.exe server completely.",
                        ))
                        .clicked()
                    {
                        match run_adb_reset(&app.cfg, &app.base_dir) {
                            Ok(m) => app.set_ok(m),
                            Err(e) => app.set_err(e),
                        }
                    }
                    if icon_button(
                        ui,
                        IconKind::Camera,
                        txt.pick("Görüntü Al", "Shot"),
                        txt.pick("Seçili profilden PNG ekran görüntüsü alır ve açar (main\\screenshots).", "Captures a PNG screenshot from the selected profile and opens it."),
                        false,
                        !app.busy && !app.cfg.profiles.is_empty(),
                    )
                    .clicked()
                    {
                        if let Some(p) = app.cfg.profiles.get(app.selected).cloned() {
                            app.take_profile_screenshot(ctx, p, true);
                        }
                    }
                    ui.menu_button(
                        egui::RichText::new(txt.pick("Araçlar...", "Tools...")).size(13.0),
                        |ui| {
                            ui.set_min_width(190.0);
                            if ui.button(txt.btn_adb_reset()).on_hover_text(txt.tip_adb_reset()).clicked() {
                                match run_adb_reset(&app.cfg, &app.base_dir) {
                                    Ok(m) => app.set_ok(m),
                                    Err(e) => app.set_err(e),
                                }
                                ui.close_menu();
                            }
                            if ui.add_enabled(!app.busy, egui::Button::new(txt.btn_update())).on_hover_text(txt.tip_update()).clicked() {
                                app.start_scrcpy_update(ctx);
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(txt.pick("Ekran Görüntüleri Klasörü", "Screenshots Folder")).clicked() {
                                app.open_screenshots_folder();
                                ui.close_menu();
                            }
                            if ui.button(txt.btn_folder()).clicked() {
                                app.open_folder();
                                ui.close_menu();
                            }
                        },
                    );
                    if app.busy {
                        ui.add(egui::Spinner::new().size(16.0));
                    }
                });
            }

            // Single crisp bottom hairline divider (no 4-sided Win98 box)
            let _ = sidebar_fill(ui);
            let y = panel_rect.bottom() + 9.5;
            ui.painter().line_segment(
                [egui::pos2(panel_rect.left() - 14.0, y), egui::pos2(panel_rect.right() + 14.0, y)],
                egui::Stroke::new(1.0_f32, divider_color(ui)),
            );
        });
}
