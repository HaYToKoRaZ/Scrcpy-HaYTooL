use crate::app::SettingsApp;
use crate::theme::{card_frame, muted_color};
use eframe::egui;
use haytool_scrcpy_core::i18n::Texts;

pub fn render_monitor_tab(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let mut refresh = false;
    let mut stop_pkg: Option<String> = None;

    egui::CentralPanel::default().show(ctx, |ui| {
        card_frame(ui).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(txt.pick("Cihaz Bilgisi ve Görev Yöneticisi", "Device Info & Task Manager")).strong());
                if !app.selected_device.is_empty() {
                    ui.label(
                        egui::RichText::new(format!("({})", app.selected_device))
                            .monospace()
                            .color(muted_color(ui)),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(!app.busy && !app.selected_device.is_empty(), egui::Button::new(txt.pick("↻ Yenile", "↻ Refresh")))
                        .on_hover_text(txt.pick("Seçili cihazdan RAM, pil, ön plan uygulaması ve çalışan süreçleri okur.", "Reads RAM, battery, foreground app, and running processes from the selected device."))
                        .clicked()
                    {
                        refresh = true;
                    }
                });
            });
        });

        ui.add_space(6.0);

        if app.selected_device.is_empty() {
            let err = ui.visuals().error_fg_color;
            card_frame(ui).show(ui, |ui| {
                ui.label(
                    egui::RichText::new(txt.pick(
                        "Seçili profile bağlı aktif ADB cihazı yok. Sol listeden bağlı bir cihaz seçin.",
                        "No active ADB device matches the selected profile. Select a connected device from the sidebar.",
                    ))
                    .color(err),
                );
            });
            return;
        }

        let Some(snap) = app.device_snapshot.clone() else {
            card_frame(ui).show(ui, |ui| {
                ui.label(egui::RichText::new(txt.pick("Veri almak için 'Yenile' butonuna tıklayın.", "Click 'Refresh' to read device stats.")).color(muted_color(ui)));
            });
            return;
        };

        ui.columns(2, |cols| {
            card_frame(&cols[0]).show(&mut cols[0], |ui| {
                ui.label(egui::RichText::new(txt.pick("Cihaz Özellikleri", "Device Specs")).strong());
                ui.add_space(4.0);
                egui::Grid::new("mon_specs").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                    ui.label("Model:");
                    ui.label(format!("{} {}", snap.brand, snap.model));
                    ui.end_row();
                    ui.label("Android:");
                    ui.label(format!("{} (API {})", snap.android_version, snap.sdk));
                    ui.end_row();
                    ui.label("CPU ABI:");
                    ui.label(&snap.cpu_abi);
                    ui.end_row();
                    ui.label(txt.pick("Pil / Sıcaklık:", "Battery / Temp:"));
                    ui.label(format!("{}  |  {}", snap.battery_level, snap.battery_temp));
                    ui.end_row();
                    ui.label("GPU:");
                    ui.label(egui::RichText::new(&snap.gpu_info).color(muted_color(ui)));
                    ui.end_row();
                });
            });

            card_frame(&cols[1]).show(&mut cols[1], |ui| {
                ui.label(egui::RichText::new(txt.pick("RAM ve Ön Plan Uygulaması", "RAM & Foreground App")).strong());
                ui.add_space(4.0);
                let used = snap.ram_total_mb.saturating_sub(snap.ram_avail_mb);
                let frac = if snap.ram_total_mb > 0 {
                    used as f32 / snap.ram_total_mb as f32
                } else {
                    0.0
                };
                ui.add(
                    egui::ProgressBar::new(frac)
                        .text(format!("{} / {} MB ({:.0}%)", used, snap.ram_total_mb, frac * 100.0)),
                );
                ui.add_space(6.0);
                ui.label(egui::RichText::new(txt.pick("Açık / Ön Plan:", "Active / Foreground:")).strong());
                ui.label(egui::RichText::new(&snap.foreground_app).monospace().size(11.5).color(muted_color(ui)));
            });
        });

        ui.add_space(6.0);

        card_frame(ui).show(ui, |ui| {
            ui.label(egui::RichText::new(txt.pick("Çalışan Süreçler (top)", "Running Processes (top)")).strong());
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .max_height((ui.available_height() - 10.0).max(180.0))
                .show(ui, |ui| {
                    egui::Grid::new("mon_procs")
                        .num_columns(5)
                        .striped(true)
                        .spacing([14.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("PID").strong());
                            ui.label(egui::RichText::new("CPU%").strong());
                            ui.label(egui::RichText::new("MEM%").strong());
                            ui.label(egui::RichText::new(txt.pick("Uygulama / Süreç", "App / Process")).strong());
                            ui.label("");
                            ui.end_row();

                            for proc_e in &snap.processes {
                                ui.label(egui::RichText::new(&proc_e.pid).monospace().size(11.5));
                                ui.label(egui::RichText::new(&proc_e.cpu).monospace().size(11.5));
                                ui.label(egui::RichText::new(&proc_e.mem).monospace().size(11.5));
                                ui.label(egui::RichText::new(&proc_e.name).monospace().size(11.5));
                                if proc_e.name.contains('.') && !proc_e.name.contains(' ') {
                                    if ui
                                        .add_enabled(!app.busy, egui::Button::new(txt.adb_force_stop()))
                                        .on_hover_text("adb shell am force-stop")
                                        .clicked()
                                    {
                                        stop_pkg = Some(proc_e.name.clone());
                                    }
                                } else {
                                    ui.label("");
                                }
                                ui.end_row();
                            }
                        });
                });
        });
    });

    if refresh {
        app.refresh_device_snapshot(ctx);
    }
    if let Some(pkg) = stop_pkg {
        app.run_adb_pkg_action(ctx, pkg, "stop");
    }
}
