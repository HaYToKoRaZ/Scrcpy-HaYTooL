use crate::app::SettingsApp;
use crate::theme::{card_frame, muted_color, pill_track_frame};
use crate::widgets::{icon_button, segmented_tab, stat_tile, IconKind};
use eframe::egui;
use haytool_scrcpy_core::i18n::Texts;

pub fn render_apps_tab(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let v = ctx.style().visuals.clone();
    let mut trigger_refresh = false;
    let mut trigger_load_pkgs = false;
    let mut trigger_install = false;
    let mut trigger_snapshot = false;
    let mut trigger_push_file = false;
    let mut trigger_logcat = false;
    let mut toggle_cmd: Option<&'static str> = None;
    let mut boot_cmd: Option<(&'static str, String)> = None;
    let mut set_start_app_pkg: Option<String> = None;
    let mut pull_pkg: Option<String> = None;
    let mut pending_action: Option<(String, &'static str)> = None;

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(v.window_fill)
                .inner_margin(egui::Margin::symmetric(16.0, 14.0)),
        )
        .show(ctx, |ui| {
            // Top device & filter bar (clean horizontal alignment, no awkward wrap)
            card_frame(ui).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    if icon_button(
                        ui,
                        IconKind::Refresh,
                        txt.pick("Cihazları Yenile", "Refresh Devices"),
                        "adb devices -l",
                        false,
                        !app.busy,
                    )
                    .clicked()
                    {
                        trigger_refresh = true;
                    }

                    egui::ComboBox::from_id_salt("adb_dev_combo")
                        .width(235.0)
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

                    pill_track_frame(ui).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for s in haytool_scrcpy_core::adb::PackageSource::ALL {
                                let tip = s
                                    .flag()
                                    .map(|f| format!("adb shell pm list packages {}", f))
                                    .unwrap_or_else(|| "adb shell pm list packages".to_string());
                                if segmented_tab(ui, app.adb_pkg_source == s, s.label(app.cfg.language), &tip).clicked() {
                                    app.adb_pkg_source = s;
                                    trigger_load_pkgs = true;
                                }
                            }
                        });
                    });

                    pill_track_frame(ui).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for st in haytool_scrcpy_core::adb::PackageState::ALL {
                                let tip = st
                                    .flag()
                                    .map(|f| format!("adb shell pm list packages {}", f))
                                    .unwrap_or_else(|| "adb shell pm list packages".to_string());
                                if segmented_tab(ui, app.adb_pkg_state == st, st.label(app.cfg.language), &tip).clicked() {
                                    app.adb_pkg_state = st;
                                    trigger_load_pkgs = true;
                                }
                            }
                        });
                    });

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

            ui.add_space(8.0);

            let unauth: Vec<String> = app
                .adb_devices
                .iter()
                .filter(|d| d.state == "unauthorized")
                .map(|d| d.serial.clone())
                .collect();
            if !unauth.is_empty() {
                let warn = ui.visuals().warn_fg_color;
                egui::Frame::none()
                    .fill(warn.linear_multiply(0.14))
                    .stroke(egui::Stroke::new(1.2_f32, warn))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(14.0, 9.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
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
                ui.add_space(8.0);
            }

            if app.adb_devices.is_empty() {
                card_frame(ui).show(ui, |ui| {
                    ui.set_width(ui.available_width());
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
                    .stroke(egui::Stroke::new(1.2_f32, err))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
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

            // Equal-width 5-column KPI Hardware Dashboard + Quick Controls
            card_frame(ui).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some(ref snap) = app.device_snapshot {
                    let used = snap.ram_total_mb.saturating_sub(snap.ram_avail_mb);
                    let ram_frac = if snap.ram_total_mb > 0 {
                        Some(used as f32 / snap.ram_total_mb as f32)
                    } else {
                        None
                    };
                    let fg_short = snap
                        .foreground_app
                        .split_whitespace()
                        .find(|tok| tok.contains('/') && tok.contains('.'))
                        .and_then(|tok| tok.split('/').next())
                        .unwrap_or_else(|| snap.foreground_app.split('/').next().unwrap_or(&snap.foreground_app));

                    if ui.available_width() >= 960.0 {
                        ui.columns(5, |cols| {
                            stat_tile(&mut cols[0], txt.pick("CİHAZ", "DEVICE"), &format!("{} {}", snap.brand, snap.model), &format!("Android {} · API {}", snap.android_version, snap.sdk), None, None);
                            stat_tile(&mut cols[1], "RAM", &format!("{} / {} MB", used, snap.ram_total_mb), &format!("{} MB {}", snap.ram_avail_mb, txt.pick("boş", "free")), ram_frac, None);
                            stat_tile(&mut cols[2], txt.pick("PİL & ÇALIŞMA", "BATTERY & UPTIME"), &format!("{} · {}", snap.battery_level, snap.battery_temp), &snap.uptime_info, None, None);
                            stat_tile(&mut cols[3], "GPU", &snap.gpu_info, fg_short, None, Some(txt.pick("Adreno GPU anlık saat hızına oranla yüzde verir.", "Adreno GPU usage is relative to current clock frequency.")));
                            stat_tile(&mut cols[4], txt.pick("DEPOLAMA & EKRAN", "STORAGE & DISPLAY"), &snap.storage_info, &snap.display_info, None, None);
                        });
                    } else {
                        ui.columns(3, |cols| {
                            stat_tile(&mut cols[0], txt.pick("CİHAZ", "DEVICE"), &format!("{} {}", snap.brand, snap.model), &format!("Android {} · API {}", snap.android_version, snap.sdk), None, None);
                            stat_tile(&mut cols[1], "RAM", &format!("{} / {} MB", used, snap.ram_total_mb), &format!("{} MB {}", snap.ram_avail_mb, txt.pick("boş", "free")), ram_frac, None);
                            stat_tile(&mut cols[2], txt.pick("PİL & ÇALIŞMA", "BATTERY & UPTIME"), &format!("{} · {}", snap.battery_level, snap.battery_temp), &snap.uptime_info, None, None);
                        });
                        ui.add_space(6.0);
                        ui.columns(2, |cols| {
                            stat_tile(&mut cols[0], "GPU", &snap.gpu_info, fg_short, None, Some(txt.pick("Adreno GPU anlık saat hızına oranla yüzde verir.", "Adreno GPU usage is relative to current clock frequency.")));
                            stat_tile(&mut cols[1], txt.pick("DEPOLAMA & EKRAN", "STORAGE & DISPLAY"), &snap.storage_info, &snap.display_info, None, None);
                        });
                    }
                } else {
                    ui.label(
                        egui::RichText::new(txt.pick("Cihaz donanım verileri yükleniyor veya yenilemeye hazır...", "Device stats loading or ready to refresh..."))
                            .color(muted_color(ui)),
                    );
                }

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let en = !app.busy;
                    if icon_button(
                        ui,
                        IconKind::Refresh,
                        txt.pick("Donanım Yenile", "Refresh Stats"),
                        "getprop / meminfo / battery / kgsl GPU / top",
                        false,
                        en,
                    )
                    .clicked()
                    {
                        trigger_snapshot = true;
                    }
                    if icon_button(
                        ui,
                        IconKind::Folder,
                        txt.pick("Dosya Gönder", "Push File"),
                        "adb push -> /sdcard/Download/",
                        false,
                        en,
                    )
                    .clicked()
                    {
                        trigger_push_file = true;
                    }
                    if icon_button(
                        ui,
                        IconKind::Terminal,
                        "Logcat",
                        "adb logcat -d -t 150",
                        false,
                        en,
                    )
                    .clicked()
                    {
                        trigger_logcat = true;
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);

                    pill_track_frame(ui).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(egui::RichText::new("Wi-Fi").size(11.5).color(muted_color(ui)));
                            if ui.add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Aç", "On")).size(11.5))).on_hover_text("svc wifi enable").clicked() {
                                toggle_cmd = Some("wifi_on");
                            }
                            if ui.add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Kapat", "Off")).size(11.5))).on_hover_text("svc wifi disable").clicked() {
                                toggle_cmd = Some("wifi_off");
                            }
                        });
                    });
                    pill_track_frame(ui).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(egui::RichText::new("BT").size(11.5).color(muted_color(ui)));
                            if ui.add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Aç", "On")).size(11.5))).on_hover_text("svc bluetooth enable").clicked() {
                                toggle_cmd = Some("bt_on");
                            }
                            if ui.add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Kapat", "Off")).size(11.5))).on_hover_text("svc bluetooth disable").clicked() {
                                toggle_cmd = Some("bt_off");
                            }
                        });
                    });
                    pill_track_frame(ui).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(egui::RichText::new(txt.pick("Uçak", "Plane")).size(11.5).color(muted_color(ui)));
                            if ui.add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Aç", "On")).size(11.5))).on_hover_text("airplane-mode enable").clicked() {
                                toggle_cmd = Some("airplane_on");
                            }
                            if ui.add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Kapat", "Off")).size(11.5))).on_hover_text("airplane-mode disable").clicked() {
                                toggle_cmd = Some("airplane_off");
                            }
                        });
                    });
                    ui.separator();
                    pill_track_frame(ui).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(egui::RichText::new(txt.pick("Kalıcı Wi-Fi ADB", "Persist Wi-Fi ADB")).size(11.5).color(muted_color(ui)))
                                .on_hover_text(txt.pick(
                                    "Android yeniden başlayınca Wi-Fi ADB'yi kapatır. Root'lu cihazda /data/adb/service.d/ betiğiyle seçili portu kalıcı yapar.",
                                    "Android disables Wi-Fi ADB on reboot. Installs a /data/adb/service.d/ script (root) to keep this port active.",
                                ));
                            let mut bp = app.boot_wifi_port as u32;
                            if ui.add(egui::DragValue::new(&mut bp).range(1024..=65535)).on_hover_text("Port (örn. 5555 veya 8899)").changed() {
                                app.boot_wifi_port = bp as u16;
                            }
                            if ui
                                .add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Kur", "Install")).size(11.5)))
                                .on_hover_text(txt.pick("/data/adb/service.d/adb_wifi_<port>_BOOT.sh oluşturur (root gerekir).", "Creates /data/adb/service.d/adb_wifi_<port>_BOOT.sh (requires root)."))
                                .clicked()
                            {
                                boot_cmd = Some(("wifi_install", String::new()));
                            }
                            if ui
                                .add_enabled(en, egui::Button::new(egui::RichText::new(txt.pick("Kaldır", "Remove")).size(11.5)))
                                .on_hover_text(txt.pick("Kalıcı Wi-Fi ADB başlangıç betiğini siler (root gerekir).", "Removes the persistent Wi-Fi ADB boot script (requires root)."))
                                .clicked()
                            {
                                boot_cmd = Some(("wifi_remove", String::new()));
                            }
                        });
                    });
                });
            });

            ui.add_space(10.0);

            ui.columns(2, |cols| {
                // LEFT: Installed Apps / APK Manager (right-pinned buttons + left-truncated package name)
                card_frame(&cols[0]).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    let filter = app.adb_filter.trim().to_lowercase();
                    let pkgs: Vec<String> = app
                        .adb_packages
                        .iter()
                        .filter(|p| filter.is_empty() || p.to_lowercase().contains(&filter))
                        .cloned()
                        .collect();

                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(txt.pick("Uygulamalar (APK)", "Installed Apps (APK)")).size(14.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            egui::Frame::none()
                                .fill(v.extreme_bg_color)
                                .rounding(egui::Rounding::same(99.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 2.0))
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new(format!("{}", pkgs.len())).size(11.0).color(muted_color(ui)));
                                });
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut app.adb_filter)
                            .hint_text(txt.adb_filter_hint())
                            .margin(egui::Margin::symmetric(9.0, 5.0))
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);

                    egui::ScrollArea::vertical()
                        .id_salt("apps_pkg_scroll")
                        .max_height((ui.available_height() - 6.0).max(200.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            for (row_idx, pkg) in pkgs.into_iter().enumerate() {
                                let row_bg = if row_idx % 2 == 1 {
                                    v.extreme_bg_color.linear_multiply(0.55)
                                } else {
                                    egui::Color32::TRANSPARENT
                                };
                                egui::Frame::none()
                                    .fill(row_bg)
                                    .rounding(egui::Rounding::same(7.0))
                                    .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                                    .show(ui, |ui| {
                                        let row_w = ui.available_width();
                                        // Fixed 26px row height prevents right_to_left from expanding to full ScrollArea height!
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(row_w, 26.0),
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            if ui
                                                .add_enabled(
                                                    !app.busy,
                                                    egui::Button::new(
                                                        egui::RichText::new(txt.adb_uninstall())
                                                            .color(v.error_fg_color)
                                                            .size(11.0),
                                                    ),
                                                )
                                                .on_hover_text("adb uninstall")
                                                .clicked()
                                            {
                                                app.confirm_uninstall = Some(pkg.clone());
                                            }
                                            if ui
                                                .add_enabled(!app.busy, egui::Button::new(egui::RichText::new(txt.pick("Çöz", "Unfreeze")).size(11.0)))
                                                .on_hover_text("adb shell pm enable --user 0 <pkg>")
                                                .clicked()
                                            {
                                                pending_action = Some((pkg.clone(), "unfreeze"));
                                            }
                                            if ui
                                                .add_enabled(!app.busy, egui::Button::new(egui::RichText::new(txt.pick("Dondur", "Freeze")).size(11.0)))
                                                .on_hover_text("adb shell pm disable-user --user 0 <pkg>")
                                                .clicked()
                                            {
                                                pending_action = Some((pkg.clone(), "freeze"));
                                            }
                                            if ui
                                                .add_enabled(!app.busy, egui::Button::new(egui::RichText::new(txt.adb_launch()).size(11.0)))
                                                .on_hover_text("am start / monkey")
                                                .clicked()
                                            {
                                                pending_action = Some((pkg.clone(), "launch"));
                                            }

                                            // Remaining left space -> cleanly truncated package name
                                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                let pkg_resp = ui
                                                    .add(
                                                        egui::Label::new(
                                                            egui::RichText::new(&pkg)
                                                                .monospace()
                                                                .size(11.8),
                                                        )
                                                        .truncate()
                                                        .sense(egui::Sense::click()),
                                                    )
                                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                    .on_hover_text(format!(
                                                        "{}\n{}",
                                                        pkg,
                                                        txt.pick("Sağ tık: Google araması, Play Store, APK yedekle veya işlem menüsü.", "Right-click: Google search, Play Store, Backup APK, or actions.")
                                                    ));
                                                pkg_resp.context_menu(|ui| {
                                                    ui.label(egui::RichText::new(&pkg).strong().monospace());
                                                    ui.separator();
                                                    if ui.button(txt.pick("🔍 Google'da Ara", "🔍 Search on Google")).clicked() {
                                                        ctx.open_url(egui::OpenUrl::new_tab(format!("https://www.google.com/search?q={}", pkg)));
                                                        ui.close_menu();
                                                    }
                                                    if ui.button(txt.pick("▶ Google Play'de Aç", "▶ Open in Google Play")).clicked() {
                                                        ctx.open_url(egui::OpenUrl::new_tab(format!("https://play.google.com/store/apps/details?id={}", pkg)));
                                                        ui.close_menu();
                                                    }
                                                    if ui.button(txt.pick("📋 Paket Adını Kopyala", "📋 Copy Package Name")).clicked() {
                                                        ctx.copy_text(pkg.clone());
                                                        ui.close_menu();
                                                    }
                                                    if ui.button(txt.pick("💾 APK Yedekle...", "💾 Backup APK...")).clicked() {
                                                        pull_pkg = Some(pkg.clone());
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
                                                    ui.separator();
                                                    if ui
                                                        .button(txt.pick("▶ scrcpy Açılış Uygulaması Yap (--start-app)", "▶ Set as scrcpy Start App (--start-app)"))
                                                        .on_hover_text(txt.pick(
                                                            "Bu paketi seçili profilin 'Başlangıç Uyg.' alanına yazar; scrcpy bağlandığında otomatik açılır.",
                                                            "Sets this package as the selected profile's Start App (--start-app) when scrcpy connects.",
                                                        ))
                                                        .clicked()
                                                    {
                                                        set_start_app_pkg = Some(pkg.clone());
                                                        ui.close_menu();
                                                    }
                                                    if ui
                                                        .button(txt.pick("⚡ Açılışta Başlat (Root)", "⚡ Start on Boot (Root)"))
                                                        .on_hover_text(txt.pick(
                                                            "Root'lu cihazlarda (Magisk/KernelSU service.d) telefon/TV açılışında başlatır.\nEkran kilidi varsa kilidi açtığınız an çalışır.\nRoot'suz cihazda: TV için tvQuickActions, telefon için MacroDroid kullanın.",
                                                            "Rooted devices (Magisk/KernelSU service.d): launches on boot (after first unlock if locked).\nNon-root: use tvQuickActions on TV or MacroDroid on phones.",
                                                        ))
                                                        .clicked()
                                                    {
                                                        boot_cmd = Some(("app_install", pkg.clone()));
                                                        ui.close_menu();
                                                    }
                                                    if ui
                                                        .button(txt.pick("✖ Açılıştan Kaldır (Root)", "✖ Remove Boot Start (Root)"))
                                                        .on_hover_text(txt.pick(
                                                            "Bu uygulamanın /data/adb/service.d/ açılış betiğini siler (root gerekir).",
                                                            "Removes the /data/adb/service.d/ boot script for this app (requires root).",
                                                        ))
                                                        .clicked()
                                                    {
                                                        boot_cmd = Some(("app_remove", pkg.clone()));
                                                        ui.close_menu();
                                                    }
                                                    ui.separator();
                                                    if ui.button(egui::RichText::new(txt.adb_uninstall()).color(ui.visuals().error_fg_color)).clicked() {
                                                        app.confirm_uninstall = Some(pkg.clone());
                                                        ui.close_menu();
                                                    }
                                                });
                                            });
                                        });
                                    });
                            }
                        });
                });

                // RIGHT: Running Processes / Task Manager (`top`) with fixed column alignment
                card_frame(&cols[1]).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(txt.pick("Görev Yöneticisi — Çalışan Süreçler", "Task Manager — Running Processes"))
                            .size(14.0)
                            .strong(),
                    );
                    ui.add_space(6.0);
                    if let Some(ref snap) = app.device_snapshot {
                        // Fixed header row
                        egui::Frame::none()
                            .inner_margin(egui::Margin::symmetric(8.0, 3.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.add_sized([52.0, 16.0], egui::Label::new(egui::RichText::new("PID").strong().size(11.5).color(muted_color(ui))));
                                    ui.add_sized([48.0, 16.0], egui::Label::new(egui::RichText::new("CPU%").strong().size(11.5).color(muted_color(ui))));
                                    ui.add_sized([48.0, 16.0], egui::Label::new(egui::RichText::new("MEM%").strong().size(11.5).color(muted_color(ui))));
                                    ui.label(egui::RichText::new(txt.pick("Uygulama / Süreç", "Process")).strong().size(11.5).color(muted_color(ui)));
                                });
                            });
                        ui.add_space(2.0);

                        egui::ScrollArea::vertical()
                            .id_salt("apps_proc_scroll")
                            .max_height((ui.available_height() - 6.0).max(200.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                for (row_idx, pe) in snap.processes.iter().enumerate() {
                                    let row_bg = if row_idx % 2 == 1 {
                                        v.extreme_bg_color.linear_multiply(0.55)
                                    } else {
                                        egui::Color32::TRANSPARENT
                                    };
                                    egui::Frame::none()
                                        .fill(row_bg)
                                        .rounding(egui::Rounding::same(7.0))
                                        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                                        .show(ui, |ui| {
                                            let row_w = ui.available_width();
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(row_w, 26.0),
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                if pe.name.contains('.') && !pe.name.contains(' ') {
                                                    if ui
                                                        .add_enabled(!app.busy, egui::Button::new(egui::RichText::new(txt.adb_force_stop()).size(11.0)))
                                                        .on_hover_text("adb shell am force-stop")
                                                        .clicked()
                                                    {
                                                        pending_action = Some((pe.name.clone(), "stop"));
                                                    }
                                                } else {
                                                    ui.add_space(54.0);
                                                }

                                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                    ui.add_sized([52.0, 18.0], egui::Label::new(egui::RichText::new(&pe.pid).monospace().size(11.3).color(muted_color(ui))));
                                                    ui.add_sized([48.0, 18.0], egui::Label::new(egui::RichText::new(&pe.cpu).monospace().size(11.3)));
                                                    ui.add_sized([48.0, 18.0], egui::Label::new(egui::RichText::new(&pe.mem).monospace().size(11.3)));
                                                    ui.add(egui::Label::new(egui::RichText::new(&pe.name).monospace().size(11.3)).truncate())
                                                        .on_hover_text(&pe.name);
                                                });
                                            });
                                        });
                                }
                            });
                    } else {
                        ui.label(
                            egui::RichText::new(txt.pick("Çalışan süreçleri görmek için 'Donanım Yenile'ye basın.", "Click 'Refresh Stats' to load running processes."))
                                .color(muted_color(ui)),
                        );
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
    if trigger_push_file {
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            app.push_adb_file(ctx, path);
        }
    }
    if trigger_logcat {
        app.open_logcat_snapshot(ctx);
    }
    if let Some(cmd) = toggle_cmd {
        app.run_device_toggle_action(ctx, cmd);
    }
    if let Some((act, pkg)) = boot_cmd {
        app.run_boot_script_action(ctx, act, pkg, app.boot_wifi_port);
    }
    if let Some(pkg) = set_start_app_pkg {
        if let Some(p) = app.cfg.profiles.get_mut(app.selected) {
            let pname = p.name.clone();
            p.start_app = pkg.clone();
            app.dirty = true;
            app.tab = crate::app::ActiveTab::Profile;
            app.editor_tab = crate::app::EditorSubTab::General;
            app.set_ok(format!(
                "{} -> '{}' ({})",
                pkg,
                pname,
                txt.pick("Başlangıç Uyg. ayarlandı — Kaydet'e basın", "Start App set — click Save")
            ));
        }
    }
    if let Some(pkg) = pull_pkg {
        if let Some(dest) = rfd::FileDialog::new()
            .set_file_name(format!("{}.apk", pkg))
            .add_filter("Android APK", &["apk"])
            .save_file()
        {
            app.pull_adb_apk(ctx, pkg, dest);
        }
    }
    if let Some((pkg, act)) = pending_action {
        app.run_adb_pkg_action(ctx, pkg, act);
    }

    if let Some(log_txt) = app.logcat_text.clone() {
        let mut open = true;
        egui::Window::new("Logcat (son 150 satır)")
            .id(egui::Id::new("logcat_viewer_window"))
            .open(&mut open)
            .default_size([760.0, 420.0])
            .show(ctx, |ui| {
                if ui.button(txt.btn_copy_cmd()).clicked() {
                    ctx.copy_text(log_txt.clone());
                }
                ui.add_space(6.0);
                egui::ScrollArea::both().show(ui, |ui| {
                    let mut m = log_txt;
                    ui.add(
                        egui::TextEdit::multiline(&mut m)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY)
                            .interactive(false),
                    );
                });
            });
        if !open {
            app.logcat_text = None;
        }
    }

    if let Some(pkg) = app.confirm_uninstall.clone() {
        egui::Window::new(txt.adb_uninstall())
            .id(egui::Id::new("confirm_uninstall_window"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(format!("{}?", pkg));
                ui.add_space(10.0);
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
