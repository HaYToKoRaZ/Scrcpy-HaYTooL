use crate::app::SettingsApp;
use crate::theme::muted_color;
use crate::widgets::kind_badge;
use eframe::egui;
use haytool_scrcpy_core::i18n::Texts;
use haytool_scrcpy_core::runner::launch_profile;

pub fn render_sidebar(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let v = ctx.style().visuals.clone();

    egui::SidePanel::left("profiles_panel")
        .resizable(true)
        .default_width(290.0)
        .min_width(235.0)
        .max_width(420.0)
        .frame(
            egui::Frame::none()
                .fill(v.panel_fill)
                .stroke(egui::Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color))
                .inner_margin(egui::Margin::symmetric(9.0, 9.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(txt.sidebar_heading()).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let vis = app.cfg.visible_jumplist_count();
                    let total = app.cfg.profiles.len();
                    ui.label(
                        egui::RichText::new(format!("{}/{}", vis, total))
                            .size(11.0)
                            .color(muted_color(ui)),
                    )
                    .on_hover_text(txt.tip_sidebar_visibility());
                });
            });

            ui.add_space(3.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.search_query)
                    .hint_text(txt.search_hint())
                    .desired_width(f32::INFINITY),
            )
            .on_hover_text(txt.tip_search());

            ui.add_space(3.0);
            ui.horizontal(|ui| {
                if ui.button(txt.btn_add()).on_hover_text(txt.tip_add()).clicked() {
                    app.add_profile();
                }
                if ui
                    .add_enabled(!app.cfg.profiles.is_empty(), egui::Button::new(txt.btn_duplicate()))
                    .on_hover_text(txt.tip_duplicate())
                    .clicked()
                {
                    app.duplicate_selected();
                }
                if ui
                    .add_enabled(!app.cfg.profiles.is_empty(), egui::Button::new(txt.btn_delete()))
                    .on_hover_text(txt.tip_delete())
                    .clicked()
                {
                    app.confirm_delete = true;
                }
            });

            ui.horizontal(|ui| {
                let can_up = app.selected > 0 && !app.cfg.profiles.is_empty();
                let can_down = app.selected + 1 < app.cfg.profiles.len();
                if ui
                    .add_enabled(can_up, egui::Button::new(txt.btn_move_up()))
                    .on_hover_text(txt.tip_move_up())
                    .clicked()
                {
                    app.move_selected_up();
                }
                if ui
                    .add_enabled(can_down, egui::Button::new(txt.btn_move_down()))
                    .on_hover_text(txt.tip_move_down())
                    .clicked()
                {
                    app.move_selected_down();
                }
            });

            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui
                    .checkbox(&mut app.cfg.jumplist_show_settings, txt.pick("Ayarlar", "Settings"))
                    .on_hover_text(txt.pick("Sağ tık menüsünde Ayarlar (settings.exe) göster.", "Show Settings (settings.exe) in Jump List."))
                    .changed()
                {
                    app.dirty = true;
                }
                if ui
                    .checkbox(&mut app.cfg.jumplist_show_adb_reset, "ADB")
                    .on_hover_text(txt.pick("Sağ tık menüsünde ADB Yeniden Başlat göster.", "Show Restart ADB in Jump List."))
                    .changed()
                {
                    app.dirty = true;
                }
                if ui
                    .checkbox(&mut app.cfg.jumplist_tasks_on_top, txt.pick("Üstte", "Top"))
                    .on_hover_text(txt.pick("İşaretliyse Ayarlar ve ADB sağ tık menüsünün EN ÜSTÜNDE yer alır.", "When checked, Settings and Restart ADB appear at the TOP of the Jump List."))
                    .changed()
                {
                    app.dirty = true;
                }
            });
            ui.label(
                egui::RichText::new(txt.sidebar_pin_hint())
                    .size(10.8)
                    .color(muted_color(ui)),
            );
            ui.add_space(3.0);

            let q = app.search_query.trim().to_lowercase();
            let mut toggled_dirty = false;
            let mut launch_idx: Option<usize> = None;
            let mut power_action: Option<(usize, &'static str)> = None;
            let mut dup_idx: Option<usize> = None;
            let mut del_idx: Option<usize> = None;
            let mut screenshot_idx: Option<usize> = None;
            let mut profile_switched = false;

            egui::ScrollArea::vertical().show(ui, |ui| {
                for i in 0..app.cfg.profiles.len() {
                    let (matches, is_default, name, kind, group, visible) = {
                        let p = &app.cfg.profiles[i];
                        let m = q.is_empty()
                            || p.name.to_lowercase().contains(&q)
                            || p.id.to_lowercase().contains(&q)
                            || p.group.to_lowercase().contains(&q);
                        (
                            m,
                            p.is_default,
                            p.name.clone(),
                            p.kind.clone(),
                            p.group.clone(),
                            p.show_in_jumplist,
                        )
                    };
                    if !matches {
                        continue;
                    }

                    let selected = app.selected == i;
                    let row_bg = if selected {
                        v.selection.bg_fill.linear_multiply(0.28)
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    let row_stroke = if selected {
                        egui::Stroke::new(1.0_f32, v.selection.bg_fill)
                    } else {
                        egui::Stroke::NONE
                    };

                    egui::Frame::none()
                        .fill(row_bg)
                        .stroke(row_stroke)
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(5.0, 3.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut show_cb = visible;
                                if ui
                                    .checkbox(&mut show_cb, "")
                                    .on_hover_text(txt.tip_sidebar_visibility())
                                    .changed()
                                {
                                    app.cfg.profiles[i].show_in_jumplist = show_cb;
                                    toggled_dirty = true;
                                }

                                let star = if is_default { "★ " } else { "" };
                                let hidden = if visible {
                                    "".to_string()
                                } else {
                                    format!(" {}", txt.tag_hidden())
                                };
                                let text = format!("{}{}{}", star, name, hidden);
                                let rich = if visible {
                                    egui::RichText::new(text)
                                } else {
                                    egui::RichText::new(text).color(muted_color(ui))
                                };

                                let resp = ui
                                    .add(egui::SelectableLabel::new(selected, rich))
                                    .on_hover_text(format!("{} — çift tıkla aç / double-click to launch", group));
                                if resp.clicked() {
                                    if app.selected != i {
                                        app.selected = i;
                                        profile_switched = true;
                                    }
                                }
                                if resp.double_clicked() {
                                    app.selected = i;
                                    launch_idx = Some(i);
                                }
                                resp.context_menu(|ui| {
                                    ui.label(egui::RichText::new(&name).strong());
                                    ui.separator();
                                    if ui.button(txt.pick("▶ Başlat", "▶ Launch")).clicked() {
                                        launch_idx = Some(i);
                                        ui.close_menu();
                                    }
                                    if ui.button(txt.pick("📷 Ekran Görüntüsü Al", "📷 Take Screenshot")).clicked() {
                                        screenshot_idx = Some(i);
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui.button(txt.pick("☀ Uyandır (KEYCODE_WAKEUP)", "☀ Wake Device")).clicked() {
                                        power_action = Some((i, "wake"));
                                        ui.close_menu();
                                    }
                                    if ui.button(txt.pick("↻ Yeniden Başlat (adb reboot)", "↻ Reboot (adb reboot)")).clicked() {
                                        power_action = Some((i, "reboot"));
                                        ui.close_menu();
                                    }
                                    if ui.button(txt.pick("⚙ Recovery Modu", "⚙ Reboot Recovery")).clicked() {
                                        power_action = Some((i, "recovery"));
                                        ui.close_menu();
                                    }
                                    if ui.button(txt.pick("🔧 Bootloader / Fastboot", "🔧 Reboot Bootloader")).clicked() {
                                        power_action = Some((i, "bootloader"));
                                        ui.close_menu();
                                    }
                                    if ui.button(txt.pick("⏻ Cihazı Kapat", "⏻ Power Off")).clicked() {
                                        power_action = Some((i, "power_off"));
                                        ui.close_menu();
                                    }
                                    if ui.button(txt.pick("🌙 Ekranı Aç/Kapat", "🌙 Toggle Screen")).clicked() {
                                        power_action = Some((i, "screen_toggle"));
                                        ui.close_menu();
                                    }
                                    if ui.button(txt.pick("✂ Bağlantıyı Kes", "✂ Disconnect")).clicked() {
                                        power_action = Some((i, "disconnect"));
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui.button(txt.btn_duplicate()).clicked() {
                                        dup_idx = Some(i);
                                        ui.close_menu();
                                    }
                                    if ui.button(egui::RichText::new(txt.btn_delete()).color(ui.visuals().error_fg_color)).clicked() {
                                        del_idx = Some(i);
                                        ui.close_menu();
                                    }
                                });

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        kind_badge(ui, &kind);
                                    },
                                );
                            });
                        });
                    ui.add_space(1.5);
                }
            });

            if toggled_dirty {
                app.dirty = true;
            }
            if profile_switched && (app.tab == crate::app::ActiveTab::Apps || app.tab == crate::app::ActiveTab::Monitor) {
                app.device_snapshot = None;
                app.sync_apps_device_to_profile(ctx);
            }
            if let Some(idx) = screenshot_idx {
                if let Some(p) = app.cfg.profiles.get(idx).cloned() {
                    app.selected = idx;
                    app.take_profile_screenshot(ctx, p, true);
                }
            }
            if let Some(idx) = launch_idx {
                if let Some(p) = app.cfg.profiles.get(idx).cloned() {
                    match launch_profile(&app.cfg, &p, &app.base_dir) {
                        Ok(_) => app.set_ok(txt.status_launched(&p.name)),
                        Err(e) => app.set_err(e),
                    }
                }
            }
            if let Some((idx, act)) = power_action {
                if let Some(p) = app.cfg.profiles.get(idx).cloned() {
                    app.selected = idx;
                    app.run_profile_power_action(ctx, p, act);
                }
            }
            if let Some(idx) = dup_idx {
                app.selected = idx;
                app.duplicate_selected();
            }
            if let Some(idx) = del_idx {
                app.selected = idx;
                app.confirm_delete = true;
            }
        });
}
