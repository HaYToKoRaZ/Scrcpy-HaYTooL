use crate::app::SettingsApp;
use crate::theme::{divider_color, muted_color};
use crate::widgets::{draw_device_icon, kind_badge};
use eframe::egui;
use haytool_scrcpy_core::config::ProfileKind;
use haytool_scrcpy_core::i18n::Texts;
use haytool_scrcpy_core::runner::launch_profile_bg;

pub fn render_sidebar(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let v = ctx.style().visuals.clone();

    egui::SidePanel::left("profiles_panel")
        .resizable(true)
        .show_separator_line(false)
        .default_width(305.0)
        .min_width(260.0)
        .max_width(420.0)
        .frame(
            egui::Frame::none()
                .fill(v.widgets.noninteractive.bg_fill)
                .inner_margin(egui::Margin::symmetric(12.0, 12.0)),
        )
        .show(ctx, |ui| {
            let panel_rect = ui.max_rect();

            // Header row
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(txt.sidebar_heading()).size(14.5).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let vis = app.cfg.visible_jumplist_count();
                    let total = app.cfg.profiles.len();
                    egui::Frame::none()
                        .fill(v.extreme_bg_color)
                        .rounding(egui::Rounding::same(99.0))
                        .inner_margin(egui::Margin::symmetric(7.0, 2.0))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!("{}/{}", vis, total))
                                    .size(11.0)
                                    .color(muted_color(ui)),
                            )
                            .on_hover_text(txt.tip_sidebar_visibility());
                        });
                });
            });

            ui.add_space(6.0);

            // Rounded search field
            ui.add(
                egui::TextEdit::singleline(&mut app.search_query)
                    .hint_text(txt.search_hint())
                    .margin(egui::Margin::symmetric(9.0, 6.0))
                    .desired_width(f32::INFINITY),
            )
            .on_hover_text(txt.tip_search());

            ui.add_space(6.0);

            // Compact single-row profile action toolbar
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let add_btn = egui::Button::new(
                    egui::RichText::new(txt.pick("+ Yeni", "+ New"))
                        .size(12.2)
                        .strong()
                        .color(v.selection.stroke.color),
                )
                .fill(v.selection.bg_fill)
                .stroke(egui::Stroke::NONE);
                if ui.add(add_btn).on_hover_text(txt.tip_add()).clicked() {
                    app.add_profile();
                }

                if ui
                    .add_enabled(
                        !app.cfg.profiles.is_empty(),
                        egui::Button::new(egui::RichText::new(txt.pick("Kopyala", "Copy")).size(12.0)),
                    )
                    .on_hover_text(txt.tip_duplicate())
                    .clicked()
                {
                    app.duplicate_selected();
                }

                let can_up = app.selected > 0 && !app.cfg.profiles.is_empty();
                let can_down = app.selected + 1 < app.cfg.profiles.len();
                if ui
                    .add_enabled(can_up, egui::Button::new("↑"))
                    .on_hover_text(txt.tip_move_up())
                    .clicked()
                {
                    app.move_selected_up();
                }
                if ui
                    .add_enabled(can_down, egui::Button::new("↓"))
                    .on_hover_text(txt.tip_move_down())
                    .clicked()
                {
                    app.move_selected_down();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !app.cfg.profiles.is_empty(),
                            egui::Button::new(
                                egui::RichText::new(txt.pick("Sil", "Del"))
                                    .size(12.0)
                                    .color(v.error_fg_color),
                            ),
                        )
                        .on_hover_text(txt.tip_delete())
                        .clicked()
                    {
                        app.confirm_delete = true;
                    }
                });
            });

            ui.add_space(8.0);

            let q = app.search_query.trim().to_lowercase();
            let mut toggled_dirty = false;
            let mut launch_idx: Option<usize> = None;
            let mut power_action: Option<(usize, &'static str)> = None;
            let mut dup_idx: Option<usize> = None;
            let mut del_idx: Option<usize> = None;
            let mut screenshot_idx: Option<usize> = None;
            let mut profile_switched = false;

            // Leave clean room for bottom Jump List card
            let list_h = (ui.available_height() - 88.0).max(160.0);
            egui::ScrollArea::vertical()
                .id_salt("sidebar_profiles_scroll")
                .max_height(list_h)
                .show(ui, |ui| {
                    for i in 0..app.cfg.profiles.len() {
                        let (matches, is_default, name, kind, group, visible, icon_path, subtitle) = {
                            let p = &app.cfg.profiles[i];
                            let m = q.is_empty()
                                || p.name.to_lowercase().contains(&q)
                                || p.id.to_lowercase().contains(&q)
                                || p.group.to_lowercase().contains(&q);
                            let sub = match p.kind {
                                ProfileKind::TcpIp => {
                                    let port = if p.port == 0 { 5555 } else { p.port };
                                    if p.ip.is_empty() {
                                        "Wi-Fi".to_string()
                                    } else {
                                        format!("{}:{}", p.ip, port)
                                    }
                                }
                                ProfileKind::Serial => {
                                    if p.serial.is_empty() {
                                        "Serial".to_string()
                                    } else {
                                        p.serial.clone()
                                    }
                                }
                                ProfileKind::Usb => "USB (-d)".to_string(),
                                ProfileKind::CustomCommand => txt.pick("Özel komut", "Custom cmd").to_string(),
                                _ => p.group.clone(),
                            };
                            (
                                m,
                                p.is_default,
                                p.name.clone(),
                                p.kind.clone(),
                                p.group.clone(),
                                p.show_in_jumplist,
                                p.icon_path.clone(),
                                sub,
                            )
                        };
                        if !matches {
                            continue;
                        }

                        let selected = app.selected == i;
                        let ac = v.selection.bg_fill;
                        let card_bg = if selected {
                            ac.linear_multiply(if v.dark_mode { 0.20 } else { 0.12 })
                        } else {
                            v.faint_bg_color
                        };
                        let card_stroke = if selected {
                            egui::Stroke::new(1.2_f32, ac)
                        } else {
                            egui::Stroke::new(1.0_f32, divider_color(ui).linear_multiply(0.75))
                        };

                        let card_resp = egui::Frame::none()
                            .fill(card_bg)
                            .stroke(card_stroke)
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(7.0, 4.0))
                            .show(ui, |ui| {
                                let row_w = ui.available_width();
                                ui.allocate_ui_with_layout(
                                    egui::vec2(row_w, 24.0),
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        // Clean borderless 3-dot menu button (no ugly square frame!)
                                        let (dots_rect, dots_resp) = ui.allocate_exact_size(
                                            egui::vec2(20.0, 22.0),
                                            egui::Sense::click(),
                                        );
                                        if dots_resp.hovered() {
                                            ui.painter().rect_filled(
                                                dots_rect,
                                                egui::Rounding::same(5.0),
                                                v.widgets.hovered.bg_fill,
                                            );
                                        }
                                        let dc = if dots_resp.hovered() {
                                            v.text_color()
                                        } else {
                                            muted_color(ui)
                                        };
                                        let cx = dots_rect.center().x;
                                        let cy = dots_rect.center().y;
                                        for dy in [-4.5_f32, 0.0_f32, 4.5_f32] {
                                            ui.painter().circle_filled(egui::pos2(cx, cy + dy), 1.45, dc);
                                        }
                                        let dots_menu_id = egui::Id::new(("prof_menu", i));
                                        let dots_resp = dots_resp
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text(txt.pick(
                                                "Cihaz işlemleri menüsü (sağ tıkla da açılır)",
                                                "Device actions menu (also opens on right-click)",
                                            ));
                                        if dots_resp.clicked() {
                                            ui.memory_mut(|m| m.toggle_popup(dots_menu_id));
                                        }
                                        egui::popup::popup_below_widget(
                                            ui,
                                            dots_menu_id,
                                            &dots_resp,
                                            egui::PopupCloseBehavior::CloseOnClick,
                                            |ui| {
                                                ui.set_min_width(185.0);
                                                ui.label(egui::RichText::new(&name).strong());
                                                ui.separator();
                                                if ui.button(txt.pick("▶ Başlat", "▶ Launch")).clicked() {
                                                    launch_idx = Some(i);
                                                }
                                                if ui.button(txt.pick("📷 Ekran Görüntüsü Al", "📷 Take Screenshot")).clicked() {
                                                    screenshot_idx = Some(i);
                                                }
                                                ui.separator();
                                                if ui.button(txt.pick("☀ Uyandır (KEYCODE_WAKEUP)", "☀ Wake Device")).clicked() {
                                                    power_action = Some((i, "wake"));
                                                }
                                                if ui.button(txt.pick("↻ Yeniden Başlat (adb reboot)", "↻ Reboot (adb reboot)")).clicked() {
                                                    power_action = Some((i, "reboot"));
                                                }
                                                if ui.button(txt.pick("⚙ Recovery Modu", "⚙ Reboot Recovery")).clicked() {
                                                    power_action = Some((i, "recovery"));
                                                }
                                                if ui.button(txt.pick("🔧 Bootloader / Fastboot", "🔧 Reboot Bootloader")).clicked() {
                                                    power_action = Some((i, "bootloader"));
                                                }
                                                if ui.button(txt.pick("⏻ Cihazı Kapat", "⏻ Power Off")).clicked() {
                                                    power_action = Some((i, "power_off"));
                                                }
                                                if ui.button(txt.pick("🌙 Ekranı Aç/Kapat", "🌙 Toggle Screen")).clicked() {
                                                    power_action = Some((i, "screen_toggle"));
                                                }
                                                if ui.button(txt.pick("✂ Bağlantıyı Kes", "✂ Disconnect")).clicked() {
                                                    power_action = Some((i, "disconnect"));
                                                }
                                                ui.separator();
                                                if ui.button(txt.btn_duplicate()).clicked() {
                                                    dup_idx = Some(i);
                                                }
                                                if ui.button(egui::RichText::new(txt.btn_delete()).color(ui.visuals().error_fg_color)).clicked() {
                                                    del_idx = Some(i);
                                                }
                                            },
                                        );

                                        // Jump List visibility toggle
                                        let mut show_cb = visible;
                                        if ui
                                            .checkbox(&mut show_cb, "")
                                            .on_hover_text(txt.tip_sidebar_visibility())
                                            .changed()
                                        {
                                            app.cfg.profiles[i].show_in_jumplist = show_cb;
                                            toggled_dirty = true;
                                        }

                                        kind_badge(ui, &kind);

                                        // Left side: icon + star + truncated single-line name
                                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                            ui.spacing_mut().item_spacing.x = 5.0;
                                            let (ico_rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                                            draw_device_icon(ui.painter(), ico_rect, &icon_path);
                                            if is_default {
                                                ui.label(egui::RichText::new("★").size(12.0).color(v.warn_fg_color));
                                            }
                                            let name_col = if visible {
                                                v.text_color()
                                            } else {
                                                muted_color(ui)
                                            };
                                            let name_lbl = ui
                                                .add(
                                                    egui::Label::new(
                                                        egui::RichText::new(&name)
                                                            .size(12.5)
                                                            .strong()
                                                            .color(name_col),
                                                    )
                                                    .truncate()
                                                    .sense(egui::Sense::click()),
                                                )
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .on_hover_text(format!(
                                                    "{} · {}\n{}",
                                                    group,
                                                    subtitle,
                                                    txt.pick(
                                                        "Çift tıkla: aç · Sağ tık / ⋮: güç & menü",
                                                        "Double-click: launch · Right-click / ⋮: menu"
                                                    )
                                                ));
                                            if name_lbl.clicked() && app.selected != i {
                                                app.selected = i;
                                                profile_switched = true;
                                            }
                                            if name_lbl.double_clicked() {
                                                app.selected = i;
                                                launch_idx = Some(i);
                                            }
                                            name_lbl.context_menu(|ui| {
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
                                        });
                                    },
                                );
                            });

                        // Left accent pill bar on selected card
                        if selected {
                            let r = card_resp.response.rect;
                            let bar = egui::Rect::from_min_max(
                                egui::pos2(r.left() + 1.5, r.top() + 5.0),
                                egui::pos2(r.left() + 4.0, r.bottom() - 5.0),
                            );
                            ui.painter().rect_filled(bar, egui::Rounding::same(2.0), ac);
                        }

                        ui.add_space(5.0);
                    }
                });

            // Bottom Jump List quick config card
            ui.add_space(6.0);
            egui::Frame::none()
                .fill(v.extreme_bg_color)
                .stroke(egui::Stroke::new(1.0_f32, divider_color(ui)))
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(txt.pick("Sağ Tık Menüsü (Jump List)", "Right-Click Jump List"))
                            .size(11.5)
                            .strong()
                            .color(muted_color(ui)),
                    );
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .checkbox(&mut app.cfg.jumplist_show_settings, txt.pick("Ayarlar", "Settings"))
                            .on_hover_text(txt.pick("Sağ tık menüsünde Ayarlar göster.", "Show Settings in Jump List."))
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
                            .on_hover_text(txt.pick("Ayarlar ve ADB en üstte görünsün.", "Show Settings & ADB at the top."))
                            .changed()
                        {
                            app.dirty = true;
                        }
                    });
                });

            // Subtle right hairline divider
            let x = panel_rect.right() + 11.5;
            ui.painter().line_segment(
                [egui::pos2(x, panel_rect.top() - 12.0), egui::pos2(x, panel_rect.bottom() + 12.0)],
                egui::Stroke::new(1.0_f32, divider_color(ui)),
            );

            if toggled_dirty {
                app.dirty = true;
            }
            if profile_switched && app.tab == crate::app::ActiveTab::Apps {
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
                    match launch_profile_bg(&app.cfg, &p, &app.base_dir) {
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
