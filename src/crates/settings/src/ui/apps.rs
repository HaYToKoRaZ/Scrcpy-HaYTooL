use crate::app::SettingsApp;
use crate::theme::{card_frame, muted_color};
use crate::widgets::{icon_button, IconKind};
use eframe::egui;
use haytool_scrcpy_core::i18n::Texts;

pub fn render_apps_tab(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let mut trigger_refresh = false;
    let mut trigger_load_pkgs = false;
    let mut trigger_install = false;
    let mut trigger_snapshot = false;
    let mut pending_action: Option<(String, &'static str)> = None;

    egui::CentralPanel::default().show(ctx, |ui| {
        card_frame(ui).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!app.busy, egui::Button::new(txt.adb_refresh_devices()))
                    .on_hover_text("adb devices -l")
                    .clicked()
                {
                    trigger_refresh = true;
                }

                egui::ComboBox::from_id_salt("adb_dev_combo")
                    .width(260.0)
                    .selected_text(if app.selected_device.is_empty() {
                        "—".to_string()
                    } else {
                        app.selected_device.clone()
                    })
                    .show_ui(ui, |ui| {
                        for d in &app.adb_devices {
                            let lbl = if d.model.is_empty() {
                                format!("{} ({})", d.serial, d.state)
                            } else {
                                format!("{} — {} ({})", d.serial, d.model, d.state)
                            };
                            if ui
                                .selectable_value(&mut app.selected_device, d.serial.clone(), lbl)
                                .changed()
                            {
                                trigger_load_pkgs = true;
                            }
                        }
                    });

                let has_dev = !app.selected_device.is_empty() && !app.busy;
                if ui
                    .add_enabled(has_dev, egui::Button::new(txt.adb_load_pkgs()))
                    .on_hover_text("adb shell pm list packages")
                    .clicked()
                {
                    trigger_load_pkgs = true;
                }

                ui.separator();
                for s in haytool_scrcpy_core::adb::PackageSource::ALL {
                    let tip = s.flag().map(|f| format!("adb shell pm list packages {}", f)).unwrap_or_else(|| "adb shell pm list packages".to_string());
                    if ui
                        .selectable_value(&mut app.adb_pkg_source, s, s.label(app.cfg.language))
                        .on_hover_text(tip)
                        .clicked()
                    {
                        trigger_load_pkgs = true;
                    }
                }
                ui.separator();
                for st in haytool_scrcpy_core::adb::PackageState::ALL {
                    let tip = st.flag().map(|f| format!("adb shell pm list packages {}", f)).unwrap_or_else(|| "adb shell pm list packages".to_string());
                    if ui
                        .selectable_value(&mut app.adb_pkg_state, st, st.label(app.cfg.language))
                        .on_hover_text(tip)
                        .clicked()
                    {
                        trigger_load_pkgs = true;
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if has_dev
                        && icon_button(
                            ui,
                            IconKind::Download,
                            txt.adb_install_apk(),
                            "adb install -r <file.apk>",
                            true,
                            true,
                        )
                        .clicked()
                    {
                        trigger_install = true;
                    }
                });
            });
        });

        ui.add_space(6.0);

        let unauth: Vec<String> = app
            .adb_devices
            .iter()
            .filter(|d| d.state == "unauthorized")
            .map(|d| d.serial.clone())
            .collect();
        if !unauth.is_empty() {
            let warn = ui.visuals().warn_fg_color;
            egui::Frame::none()
                .fill(warn.linear_multiply(0.16))
                .stroke(egui::Stroke::new(1.5_f32, warn))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "⚠ {} ({})",
                            txt.pick(
                                "Yetki bekleniyor: Cihaz ekranındaki 'USB hata ayıklamaya izin ver' uyarısını onaylayın ve tekrar yenileyin.",
                                "Authorization required: Accept the 'Allow USB debugging' prompt on your device screen, then refresh.",
                            ),
                            unauth.join(", ")
                        ))
                        .strong()
                        .color(warn),
                    );
                });
            ui.add_space(6.0);
        }

        if app.adb_devices.is_empty() {
            card_frame(ui).show(ui, |ui| {
                ui.label(egui::RichText::new(txt.adb_no_device()).color(muted_color(ui)));
            });
            return;
        }

        if app.selected_device.is_empty() {
            let err = ui.visuals().error_fg_color;
            let pname = app
                .cfg
                .profiles
                .get(app.selected)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            egui::Frame::none()
                .fill(err.linear_multiply(0.14))
                .stroke(egui::Stroke::new(1.5_f32, err))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "⚠ '{}' {}",
                            pname,
                            txt.pick(
                                "şu an bağlı ADB cihazları arasında bulunamadı. Yanlış cihazda işlem yapmamak için uygulama listesi kilitlendi.",
                                "is not connected via ADB. The app list is locked to prevent modifying the wrong device.",
                            )
                        ))
                        .strong()
                        .color(err),
                    );
                });
            return;
        }

        // Compact Device Monitor strip (RAM, Battery, GPU, Foreground App)
        card_frame(ui).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(ref snap) = app.device_snapshot {
                    let used = snap.ram_total_mb.saturating_sub(snap.ram_avail_mb);
                    ui.label(egui::RichText::new(format!("{} {}", snap.brand, snap.model)).strong());
                    ui.separator();
                    ui.label(format!("Android {} (API {})", snap.android_version, snap.sdk));
                    ui.separator();
                    ui.label(format!("RAM: {}/{} MB", used, snap.ram_total_mb));
                    ui.separator();
                    ui.label(format!("{} {}", snap.battery_level, snap.battery_temp));
                    ui.separator();
                    ui.label(format!("GPU: {}", snap.gpu_info))
                        .on_hover_text(txt.pick(
                            "Adreno GPU anlık saat hızına oranla yüzde verir (düşük saat hızında oran yüksek görünebilir; video kod çözme ise VPU'da çalışır).",
                            "Adreno GPU usage is relative to current clock frequency (idle clocks look higher; video decoding runs on the VPU).",
                        ));
                } else {
                    ui.label(egui::RichText::new(txt.pick("Cihaz bilgisi için yenileyin.", "Refresh to load device stats.")).color(muted_color(ui)));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(!app.busy, egui::Button::new(txt.pick("📊 Donanım Yenile", "📊 Refresh Stats")))
                        .on_hover_text("getprop / meminfo / battery / kgsl GPU / top")
                        .clicked()
                    {
                        trigger_snapshot = true;
                    }
                });
            });
            if let Some(ref snap) = app.device_snapshot {
                ui.label(
                    egui::RichText::new(format!("{} {}", txt.pick("Açık Uygulama:", "Foreground:"), snap.foreground_app))
                        .size(11.0)
                        .color(muted_color(ui)),
                );
            }
        });
        ui.add_space(6.0);

        card_frame(ui).show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.adb_filter)
                    .hint_text(txt.adb_filter_hint())
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);

            let filter = app.adb_filter.trim().to_lowercase();
            let pkgs: Vec<String> = app
                .adb_packages
                .iter()
                .filter(|p| filter.is_empty() || p.to_lowercase().contains(&filter))
                .cloned()
                .collect();

            egui::ScrollArea::vertical()
                .max_height((ui.available_height() - 10.0).max(200.0))
                .show(ui, |ui| {
                    for pkg in pkgs {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("▣").color(muted_color(ui)))
                                .on_hover_text(txt.pick("Sağ tık: Google'da Ara / Play Store'da Aç / Kopyala", "Right-click: Search Google / Open Play Store / Copy"));
                            let pkg_resp = ui
                                .add(egui::Label::new(egui::RichText::new(&pkg).monospace().size(12.0)).sense(egui::Sense::click()))
                                .on_hover_text(txt.pick("Sağ tık: Google araması, Play Store veya işlem menüsü.", "Right-click: Google search, Play Store, or action menu."));
                            pkg_resp.context_menu(|ui| {
                                ui.label(egui::RichText::new(&pkg).strong().monospace());
                                ui.separator();
                                if ui.button(txt.pick("🔍 Google'da Ara", "🔍 Search on Google")).clicked() {
                                    ctx.open_url(egui::OpenUrl::new_tab(format!(
                                        "https://www.google.com/search?q={}",
                                        pkg
                                    )));
                                    ui.close_menu();
                                }
                                if ui.button(txt.pick("▶ Google Play'de Aç", "▶ Open in Google Play")).clicked() {
                                    ctx.open_url(egui::OpenUrl::new_tab(format!(
                                        "https://play.google.com/store/apps/details?id={}",
                                        pkg
                                    )));
                                    ui.close_menu();
                                }
                                if ui.button(txt.pick("📋 Paket Adını Kopyala", "📋 Copy Package Name")).clicked() {
                                    ctx.copy_text(pkg.clone());
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button(txt.adb_launch()).clicked() {
                                    pending_action = Some((pkg.clone(), "launch"));
                                    ui.close_menu();
                                }
                                if ui.button(txt.adb_force_stop()).clicked() {
                                    pending_action = Some((pkg.clone(), "stop"));
                                    ui.close_menu();
                                }
                                if ui.button(txt.pick("Dondur", "Freeze")).clicked() {
                                    pending_action = Some((pkg.clone(), "freeze"));
                                    ui.close_menu();
                                }
                                if ui.button(txt.pick("Çöz", "Unfreeze")).clicked() {
                                    pending_action = Some((pkg.clone(), "unfreeze"));
                                    ui.close_menu();
                                }
                                if ui.button(txt.adb_clear_data()).clicked() {
                                    pending_action = Some((pkg.clone(), "clear"));
                                    ui.close_menu();
                                }
                                if ui.button(egui::RichText::new(txt.adb_uninstall()).color(ui.visuals().error_fg_color)).clicked() {
                                    app.confirm_uninstall = Some(pkg.clone());
                                    ui.close_menu();
                                }
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add_enabled(!app.busy, egui::Button::new(egui::RichText::new(txt.adb_uninstall()).color(ui.visuals().error_fg_color)))
                                    .on_hover_text("adb uninstall")
                                    .clicked()
                                {
                                    app.confirm_uninstall = Some(pkg.clone());
                                }
                                if ui
                                    .add_enabled(!app.busy, egui::Button::new(txt.pick("Çöz", "Unfreeze")))
                                    .on_hover_text("adb shell pm enable <pkg>")
                                    .clicked()
                                {
                                    pending_action = Some((pkg.clone(), "unfreeze"));
                                }
                                if ui
                                    .add_enabled(!app.busy, egui::Button::new(txt.pick("Dondur", "Freeze")))
                                    .on_hover_text("adb shell pm disable-user --user 0 <pkg>")
                                    .clicked()
                                {
                                    pending_action = Some((pkg.clone(), "freeze"));
                                }
                                if ui
                                    .add_enabled(!app.busy, egui::Button::new(txt.adb_clear_data()))
                                    .on_hover_text("adb shell pm clear")
                                    .clicked()
                                {
                                    pending_action = Some((pkg.clone(), "clear"));
                                }
                                if ui
                                    .add_enabled(!app.busy, egui::Button::new(txt.adb_force_stop()))
                                    .on_hover_text("adb shell am force-stop")
                                    .clicked()
                                {
                                    pending_action = Some((pkg.clone(), "stop"));
                                }
                                if ui
                                    .add_enabled(!app.busy, egui::Button::new(txt.adb_launch()))
                                    .on_hover_text("adb shell monkey -p <pkg>")
                                    .clicked()
                                {
                                    pending_action = Some((pkg.clone(), "launch"));
                                }
                            });
                        });
                        ui.separator();
                    }
                });
        });
    });

    if trigger_refresh {
        app.refresh_adb_devices(ctx);
    }
    if trigger_snapshot {
        app.refresh_device_snapshot(ctx);
    }
    if trigger_load_pkgs {
        app.load_adb_packages(ctx);
    }
    if trigger_install {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Android APK", &["apk"])
            .pick_file()
        {
            app.run_adb_install_apk(ctx, path);
        }
    }
    if let Some((pkg, act)) = pending_action {
        app.run_adb_pkg_action(ctx, pkg, act);
    }

    if let Some(pkg) = app.confirm_uninstall.clone() {
        egui::Window::new(txt.adb_uninstall())
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(format!("{}?", pkg));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(txt.adb_uninstall())
                                .color(ui.visuals().error_fg_color)
                                .strong(),
                        )
                        .clicked()
                    {
                        app.run_adb_pkg_action(ctx, pkg, "uninstall");
                        app.confirm_uninstall = None;
                    }
                    if ui.button(txt.cancel_btn()).clicked() {
                        app.confirm_uninstall = None;
                    }
                });
            });
    }
}
