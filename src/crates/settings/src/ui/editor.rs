use crate::app::{EditorSubTab, SettingsApp};
use crate::theme::{card_frame, divider_color, muted_color, pill_track_frame};
use crate::widgets::{
    combo_row, device_icon_picker, draw_device_icon, icon_button, kind_badge, preset_text_row,
    segmented_tab, toggle_chip, IconKind,
};
use eframe::egui;
use haytool_scrcpy_core::config::ProfileKind;
use haytool_scrcpy_core::i18n::Texts;
use haytool_scrcpy_core::runner::build_scrcpy_args;

fn row_text(ui: &mut egui::Ui, label: &str, val: &mut String, tip: &str) -> bool {
    ui.label(egui::RichText::new(label).color(muted_color(ui)))
        .on_hover_text(tip);
    let w = ui.available_width().clamp(80.0, 480.0);
    let ch = ui
        .add(
            egui::TextEdit::singleline(val)
                .margin(egui::Margin::symmetric(8.0, 5.0))
                .desired_width(w),
        )
        .on_hover_text(tip)
        .changed();
    ui.end_row();
    ch
}

pub fn render_editor(app: &mut SettingsApp, ctx: &egui::Context) {
    let txt = Texts::new(app.cfg.language);
    let lang = app.cfg.language;
    let def_lbl = txt.pick("Varsayılan", "Default");
    let v = ctx.style().visuals.clone();

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(v.window_fill)
                .inner_margin(egui::Margin::symmetric(16.0, 14.0)),
        )
        .show(ctx, |ui| {
            if app.cfg.profiles.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(txt.empty_state()).size(15.0).color(muted_color(ui)));
                        ui.add_space(10.0);
                        if icon_button(ui, IconKind::Plus, txt.btn_add(), txt.tip_add(), true, true).clicked() {
                            app.add_profile();
                        }
                    });
                });
                return;
            }

            let mut make_default = false;
            let base_dir_clone = app.base_dir.clone();
            let mut changed = false;
            let mut copy_clicked = false;
            let mut preview_to_copy = String::new();
            let mut pick_icon = false;
            let mut open_apps_for_start_app = false;
            let mut scan_port: Option<u16> = None;
            let mut connect_target: Option<(String, u16)> = None;
            let discovered = app.discovered_hosts.clone();
            let monitors_list = app.monitors.clone();
            let mut refresh_monitors = false;
            let native_audio_list = app.native_audio_devices.clone();
            let mut refresh_native_audio = false;
            let mut svv_path_local = app.svv_path.clone();
            let mut audio_outputs_local = app.audio_outputs.clone();
            let mut scan_audio = false;
            let mut pick_svv = false;
            let is_busy = app.busy;

            let p = &mut app.cfg.profiles[app.selected];

            // Profile hero header bar
            // Profile hero header bar (responsive wrap on narrow windows)
            ui.horizontal_wrapped(|ui| {
                let (ico_rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                draw_device_icon(ui.painter(), ico_rect, &p.icon_path);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(egui::RichText::new(&p.name).size(17.5).strong()).truncate());
                        kind_badge(ui, &p.kind);
                    });
                    let meta = if p.group.is_empty() {
                        format!("ID: {}", p.id)
                    } else {
                        format!("ID: {} · {}", p.id, p.group)
                    };
                    ui.label(egui::RichText::new(meta).size(11.5).color(muted_color(ui)));
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_chip(
                        ui,
                        &mut p.show_console,
                        txt.pick("Debug CMD", "Debug CMD"),
                        txt.pick("Kapalıyken (varsayılan) CMD penceresi açılmaz. Hata ayıklamak için açın.", "Hidden by default (no CMD window). Enable for live scrcpy debug logs."),
                    );
                    changed |= toggle_chip(
                        ui,
                        &mut p.show_in_jumplist,
                        txt.pick("Jump List", "Jump List"),
                        txt.tip_sidebar_visibility(),
                    );
                    let mut def_cb = p.is_default;
                    if toggle_chip(
                        ui,
                        &mut def_cb,
                        txt.pick("★ Varsayılan", "★ Default"),
                        txt.pick("Görev çubuğundaki simgeye sol tıklayınca bu profil açılır.", "Opens automatically when left-clicking the taskbar icon."),
                    ) {
                        if def_cb {
                            make_default = true;
                        }
                        changed = true;
                    }
                });
            });

            ui.add_space(10.0);

            // Modern segmented sub-tab bar (wraps cleanly on narrow windows)
            ui.horizontal_wrapped(|ui| {
                pill_track_frame(ui).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        if segmented_tab(
                            ui,
                            app.editor_tab == EditorSubTab::General,
                            txt.pick("Genel ve Bağlantı", "General & Connection"),
                            txt.pick("Profil adı, ID, grup, bağlantı tipi ve ikon ayarları.", "Profile name, ID, group, connection type, and icon."),
                        )
                        .clicked()
                        {
                            app.editor_tab = EditorSubTab::General;
                        }
                        if p.kind != ProfileKind::CustomCommand {
                            if segmented_tab(
                                ui,
                                app.editor_tab == EditorSubTab::VideoCamera,
                                txt.pick("Video ve Kamera", "Video & Camera"),
                                txt.pick("Bitrate, çözünürlük, FPS, codec, ekran ve kamera ayarları.", "Bitrate, resolution, FPS, codec, display, and camera options."),
                            )
                            .clicked()
                            {
                                app.editor_tab = EditorSubTab::VideoCamera;
                            }
                            if segmented_tab(
                                ui,
                                app.editor_tab == EditorSubTab::AudioInput,
                                txt.pick("Ses ve Giriş", "Audio & Input"),
                                txt.pick("Ses kaynağı, codec, bitrate, klavye, fare, gamepad ve pano.", "Audio source, codec, bitrate, keyboard, mouse, gamepad, and clipboard."),
                            )
                            .clicked()
                            {
                                app.editor_tab = EditorSubTab::AudioInput;
                            }
                            if segmented_tab(
                                ui,
                                app.editor_tab == EditorSubTab::WindowRecord,
                                txt.pick("Pencere ve Kayıt", "Window & Recording"),
                                txt.pick("Pencere boyutu/konumu, güç seçenekleri, uygulama başlatma ve kayıt.", "Window geometry, power flags, start app, and recording options."),
                            )
                            .clicked()
                            {
                                app.editor_tab = EditorSubTab::WindowRecord;
                            }
                            if segmented_tab(
                                ui,
                                app.editor_tab == EditorSubTab::Automation,
                                txt.pick("Monitör ve Ses", "Monitor & Audio"),
                                txt.pick("Açılışta/kapanışta monitör açma-kapatma (MultiMonitorTool vb.) ve ses çıkışı değiştirme komutları.", "Turn monitor on/off and switch audio output automatically on launch and exit."),
                            )
                            .clicked()
                            {
                                app.editor_tab = EditorSubTab::Automation;
                            }
                        }
                    });
                });
            });

            ui.add_space(10.0);

            egui::ScrollArea::vertical()
                .id_salt("editor_body_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
            match app.editor_tab {
                EditorSubTab::General => {
                    card_frame(ui).show(ui, |ui| {
                        ui.label(egui::RichText::new(txt.pick("Profil ve Bağlantı Ayarları", "Profile & Connection Settings")).size(14.0).strong());
                        ui.add_space(8.0);

                        ui.columns(2, |cols| {
                            egui::Grid::new("gen_l")
                                .num_columns(2)
                                .spacing([12.0, 9.0])
                                .min_col_width(118.0)
                                .show(&mut cols[0], |ui| {
                                    changed |= row_text(ui, txt.pick("Görünen Ad", "Display Name"), &mut p.name, txt.pick("Listedeki ve görev çubuğu sağ tık menüsündeki ad.", "Name shown in the sidebar and taskbar right-click menu."));
                                    changed |= row_text(ui, txt.pick("Profil ID", "Profile ID"), &mut p.id, txt.pick("--profile <ID> parametresi için benzersiz kimlik.", "Unique identifier passed to --profile <ID>."));
                                    changed |= row_text(
                                        ui,
                                        txt.pick("Grup", "Group"),
                                        &mut p.group,
                                        txt.pick("Aynı gruptaki profiller sağ tık menüsünde başlık öneki eklenmeden bir arada sıralanır.", "Profiles with the same group are clustered together in the right-click menu without adding any title prefix."),
                                    );
                                    changed |= row_text(ui, txt.pick("Pencere Başlığı", "Window Title"), &mut p.window_title, txt.pick("--window-title: scrcpy pencere başlığını belirler.", "--window-title: Sets the scrcpy window title."));
                                    changed |= row_text(ui, txt.pick("Dosya Hedefi", "Push Target"), &mut p.push_target, txt.pick("--push-target: Pencereye sürüklenen dosyaların cihazda kaydedileceği klasör.", "--push-target: Device folder for drag-and-drop file transfers."));
                                });

                            egui::Grid::new("gen_r")
                                .num_columns(2)
                                .spacing([12.0, 9.0])
                                .min_col_width(118.0)
                                .show(&mut cols[1], |ui| {
                                    ui.label(egui::RichText::new(txt.pick("Bağlantı Tipi", "Connection Type")).color(muted_color(ui)))
                                        .on_hover_text(txt.pick("USB (-d), Wi-Fi (--tcpip), Seri No (-s) veya özel komut.", "Choose USB (-d), Wi-Fi (--tcpip), Serial (-s), or custom command."));
                                    egui::ComboBox::from_id_salt("kind_combo")
                                        .width(ui.available_width().max(130.0))
                                        .selected_text(p.kind.label(lang))
                                        .show_ui(ui, |ui| {
                                            for k in [ProfileKind::Usb, ProfileKind::TcpIp, ProfileKind::Serial, ProfileKind::CustomCommand] {
                                                if ui.selectable_value(&mut p.kind, k.clone(), k.label(lang)).changed() {
                                                    changed = true;
                                                }
                                            }
                                        });
                                    ui.end_row();

                                    if p.kind == ProfileKind::TcpIp {
                                        ui.label(egui::RichText::new("IP / Port").color(muted_color(ui)))
                                            .on_hover_text(txt.pick("--tcpip=IP:PORT ile kablosuz ADB bağlantısı. Port 0 ise 5555 kullanılır.", "Wireless ADB target via --tcpip=IP:PORT. Defaults to 5555 when port is 0."));
                                        ui.horizontal(|ui| {
                                            let ip_w = (ui.available_width() - 210.0).max(80.0);
                                            changed |= ui
                                                .add(
                                                    egui::TextEdit::singleline(&mut p.ip)
                                                        .margin(egui::Margin::symmetric(8.0, 5.0))
                                                        .desired_width(ip_w),
                                                )
                                                .on_hover_text("192.168.1.21")
                                                .changed();
                                            let mut pv = p.port as u32;
                                            if ui.add(egui::DragValue::new(&mut pv).range(0..=65535)).on_hover_text("Port (0 = 5555)").changed() {
                                                p.port = pv as u16;
                                                changed = true;
                                            }
                                            if ui
                                                .add_enabled(!is_busy, egui::Button::new(txt.pick("Bağlan", "Connect")))
                                                .on_hover_text(txt.pick("adb connect çalıştırır ve TV/telefon ekranında RSA yetki onayını tetikler.", "Runs adb connect to trigger the RSA authorization popup on the TV/phone."))
                                                .clicked()
                                            {
                                                connect_target = Some((p.ip.clone(), p.port));
                                            }
                                            if ui
                                                .add_enabled(!is_busy, egui::Button::new(txt.pick("Tara", "Scan")))
                                                .on_hover_text(txt.pick("Yerel ağda açık ADB portlarını (5555 ve seçili port) tara.", "Scan local network for open ADB ports (5555 and selected port)."))
                                                .clicked()
                                            {
                                                scan_port = Some(p.port);
                                            }
                                        });
                                        ui.end_row();
                                    } else if p.kind == ProfileKind::Serial {
                                        changed |= row_text(ui, txt.pick("Seri No (-s)", "Serial (-s)"), &mut p.serial, txt.pick("-s <seri>: adb devices çıktısındaki cihaz kimliği.", "-s <serial>: Exact device serial from adb devices."));
                                    }

                                    // Always visible for USB, Wi-Fi, and Serial profiles!
                                    ui.label(egui::RichText::new(txt.pick("Başlangıç Uyg.", "Start App")).color(muted_color(ui)))
                                        .on_hover_text(txt.pick("--start-app: Bağlanınca otomatik açılacak Android paket adı.", "--start-app: Android package to launch on connect."));
                                    ui.horizontal(|ui| {
                                        let w = (ui.available_width() - 96.0).max(80.0);
                                        changed |= ui
                                            .add(
                                                egui::TextEdit::singleline(&mut p.start_app)
                                                    .margin(egui::Margin::symmetric(8.0, 5.0))
                                                    .desired_width(w),
                                            )
                                            .on_hover_text(txt.pick("Elle yazın veya sağdaki butonla APK listesinden sağ tıkla seçin.", "Type manually or click the button to pick from the APK list via right-click."))
                                            .changed();
                                        if ui
                                            .button(egui::RichText::new(txt.pick("ADB'den Seç", "Pick (ADB)")).size(11.5))
                                            .on_hover_text(txt.pick("APK ve Sistem (ADB) sekmesini açar; listede bir uygulamaya sağ tıklayıp 'scrcpy Açılış Uygulaması Yap' deyin.", "Opens APK & System (ADB); right-click any app and choose 'Set as scrcpy Start App'."))
                                            .clicked()
                                        {
                                            open_apps_for_start_app = true;
                                        }
                                    });
                                    ui.end_row();

                                    ui.label(egui::RichText::new(txt.pick("Cihaz İkonu", "Device Icon")).color(muted_color(ui)))
                                        .on_hover_text(txt.pick("Hazır cihaz ikonlarından doğrudan tıklayarak seçin veya kendi .ico dosyanızı ekleyin.", "Click a built-in device icon directly or browse for a custom .ico file."));
                                    ui.horizontal(|ui| {
                                        let w = (ui.available_width() - 74.0).max(80.0);
                                        changed |= ui
                                            .add(
                                                egui::TextEdit::singleline(&mut p.icon_path)
                                                    .margin(egui::Margin::symmetric(8.0, 5.0))
                                                    .desired_width(w),
                                            )
                                            .changed();
                                        if ui.button(txt.pick("Seç...", "Browse...")).on_hover_text(txt.pick("Bilgisayardan .ico dosyası seç.", "Browse for a .ico file.")).clicked() {
                                            pick_icon = true;
                                        }
                                    });
                                    ui.end_row();
                                });
                        });

                        ui.add_space(10.0);
                        changed |= device_icon_picker(ui, &mut p.icon_path, lang);
                    });

                    if !discovered.is_empty() && p.kind == ProfileKind::TcpIp {
                        ui.add_space(8.0);
                        let ac = ui.visuals().selection.bg_fill;
                        egui::Frame::none()
                            .fill(ac.linear_multiply(0.14))
                            .stroke(egui::Stroke::new(1.2_f32, ac))
                            .rounding(egui::Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} ({})",
                                            txt.pick("● Bulunan ADB Cihazları — tıklayarak seçin:", "● Found ADB Devices — click to select:"),
                                            discovered.len()
                                        ))
                                        .strong(),
                                    );
                                    ui.add_space(6.0);
                                    for ep in &discovered {
                                        let label = format!("  {}:{}  ", ep.ip, ep.port);
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .strong()
                                                .color(egui::Color32::WHITE),
                                        )
                                        .fill(ac)
                                        .rounding(egui::Rounding::same(99.0));
                                        if ui
                                            .add(btn)
                                            .on_hover_text(txt.pick("Bu IP ve portu profile uygula.", "Apply this IP and port to the profile."))
                                            .clicked()
                                        {
                                            p.ip = ep.ip.clone();
                                            p.port = ep.port;
                                            changed = true;
                                        }
                                    }
                                });
                            });
                    }

                    ui.add_space(8.0);
                    egui::Frame::none()
                        .fill(v.extreme_bg_color)
                        .stroke(egui::Stroke::new(1.0_f32, divider_color(ui)))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                egui::RichText::new(txt.pick(
                                    "Görev Çubuğuna Sabitleme ve Sağ Tık Menüsü",
                                    "Taskbar Pinning & Right-Click Menu Guide",
                                ))
                                .size(12.5)
                                .strong(),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                egui::RichText::new(txt.pick(
                                    "1) main\\Scrcpy-HaYTooL.exe dosyasını görev çubuğuna sabitleyin.  2) Sol tık 'Varsayılan' profili açar.  3) Sol listedeki kutucuklarla sağ tık menüsünde hangi cihazların görüneceğini seçip 'Kaydet'e basın.",
                                    "1) Pin main\\Scrcpy-HaYTooL.exe to the taskbar.  2) Left-click opens the Default profile.  3) Use the sidebar checkboxes to choose which devices appear on right-click, then click 'Save'.",
                                ))
                                .size(12.0)
                                .color(muted_color(ui)),
                            );
                        });
                }
                EditorSubTab::VideoCamera => {
                    let avail = ui.available_width();
                    let two_col = avail >= 920.0;
                    let draw_video = |ui: &mut egui::Ui, p: &mut haytool_scrcpy_core::config::Profile, changed: &mut bool| {
                        let slot_w = ui.available_width();
                        card_frame(ui).show(ui, |ui| {
                            let inner_w = (slot_w - 28.0).max(200.0);
                            ui.set_max_width(inner_w);
                            ui.set_min_width(inner_w);
                            let val_w = (inner_w - 130.0).max(110.0);
                            ui.label(egui::RichText::new(txt.pick("Video ve Ekran", "Video & Display")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("vc_vid")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(105.0)
                                .max_col_width(val_w)
                                .show(ui, |ui| {
                                    *changed |= preset_text_row(ui, "vb_pre", txt.pick("Video Bitrate (-b)", "Video Bitrate (-b)"), &mut p.video_bit_rate, &["4M", "8M", "12M", "16M", "20M", "30M", "40M", "60M"], txt.pick("Varsayılan (8M)", "Default (8M)"), txt.pick("-b: Video akış hızı. Yüksek = daha net görüntü.\nVarsayılan: 8M (Wi-Fi için 8–16M, USB için 20–40M önerilir).", "-b: Video bitrate. Higher = sharper image.\nDefault: 8M (8–16M Wi-Fi, 20–40M USB recommended)."));
                                    *changed |= preset_text_row(ui, "ms_pre", "Max Size", &mut p.max_size, &["720", "1024", "1280", "1600", "1920", "2560"], txt.pick("Varsayılan (Tam)", "Default (Native)"), txt.pick("--max-size: Görüntü uzun kenar çözünürlük sınırı.\nVarsayılan: Telefonun kendi çözünürlüğü (sınırsız).", "--max-size: Maximum video dimension.\nDefault: Device native resolution."));
                                    *changed |= preset_text_row(ui, "fps_pre", "Max FPS", &mut p.max_fps, &["15", "24", "30", "60", "90", "120"], txt.pick("Varsayılan (Sınırsız)", "Default (Unlimited)"), txt.pick("--max-fps: Saniyedeki maksimum kare hızı.\nVarsayılan: Sınırsız (ekranın yenileme hızına göre).", "--max-fps: Maximum frame rate.\nDefault: Unlimited."));
                                    *changed |= combo_row(ui, "vc_c", "Video Codec", &mut p.video_codec, &["h264", "h265", "av1"], txt.pick("Varsayılan (h264)", "Default (h264)"), txt.pick("--video-codec: Görüntü sıkıştırma formatı.\nVarsayılan: h264 (en uyumlu ve düşük gecikmeli).", "--video-codec: Video compression codec.\nDefault: h264 (most compatible)."));
                                    *changed |= row_text(ui, "Codec Options", &mut p.video_codec_options, txt.pick("--video-codec-options: Kodlayıcıya özel anahtar=değer çiftleri.", "--video-codec-options: Comma-separated key=value encoder options."));
                                    *changed |= row_text(ui, "Video Encoder", &mut p.video_encoder, txt.pick("--video-encoder: Kullanılacak özel Android video kodlayıcı adı.", "--video-encoder: Specific Android MediaCodec video encoder."));
                                    *changed |= combo_row(ui, "vr_d", "Render Driver", &mut p.render_driver, &["direct3d", "opengl", "opengles2", "software"], def_lbl, txt.pick("--render-driver: PC tarafında SDL çizim motoru.", "--render-driver: SDL renderer driver on PC."));
                                    *changed |= row_text(ui, "Display ID", &mut p.display_id, txt.pick("--display-id: Çoklu ekranlı cihazlarda hedef ekran ID.", "--display-id: Target display ID for multi-display devices."));
                                    *changed |= row_text(ui, "New Display", &mut p.new_display, txt.pick("--new-display: Sanal ekran oluştur (örn. 1920x1080/240).", "--new-display: Create a virtual display (e.g. 1920x1080/240)."));
                                    *changed |= row_text(ui, "Buffer (ms)", &mut p.video_buffer, txt.pick("--video-buffer: Daha akıcı görüntü için gecikme tamponu (ms).", "--video-buffer: Buffering delay in ms for smoother video."));
                                });
                        });
                    };
                    let draw_cam = |ui: &mut egui::Ui, p: &mut haytool_scrcpy_core::config::Profile, changed: &mut bool| {
                        let slot_w = ui.available_width();
                        card_frame(ui).show(ui, |ui| {
                            let inner_w = (slot_w - 28.0).max(200.0);
                            ui.set_max_width(inner_w);
                            ui.set_min_width(inner_w);
                            let val_w = (inner_w - 130.0).max(110.0);
                            ui.label(egui::RichText::new(txt.pick("Yönlendirme ve Kamera", "Orientation & Camera")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("vc_cam")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(105.0)
                                .max_col_width(val_w)
                                .show(ui, |ui| {
                                    *changed |= combo_row(ui, "vsrc_c", txt.pick("Video Kaynağı", "Video Source"), &mut p.video_source, &["display", "camera"], txt.pick("Varsayılan (display)", "Default (display)"), txt.pick("--video-source: Ekran mı yoksa kamera mı aktarılacak.\nVarsayılan: display (telefon ekranı).", "--video-source: Forward device display or camera.\nDefault: display."));
                                    *changed |= combo_row(ui, "vori_c", txt.pick("Yakalama Yönü", "Orientation"), &mut p.orientation, &["0", "90", "180", "270", "flip0", "flip90", "flip180", "flip270"], txt.pick("Varsayılan (0°)", "Default (0°)"), txt.pick("--capture-orientation: Görüntüyü döndürür veya çevirir.\nVarsayılan: 0° (olduğu gibi).", "--capture-orientation: Rotate or flip captured video.\nDefault: 0°."));
                                    *changed |= row_text(ui, txt.pick("Açı (--angle)", "Angle (--angle)"), &mut p.angle, txt.pick("--angle: Serbest döndürme açısı (derece).", "--angle: Free rotation angle in degrees."));
                                    *changed |= row_text(ui, "Crop", &mut p.crop, txt.pick("--crop: Görüntü kırpma alanı (Genişlik:Yükseklik:X:Y).", "--crop: Crop region as width:height:x:y."));
                                    *changed |= combo_row(ui, "cfac_c", txt.pick("Kamera Yüzü", "Camera Facing"), &mut p.camera_facing, &["front", "back", "external"], def_lbl, txt.pick("--camera-facing: Ön, arka veya harici kamera.", "--camera-facing: Front, back, or external camera."));
                                    *changed |= row_text(ui, "Camera ID", &mut p.camera_id, txt.pick("--camera-id: Kullanılacak özel kamera ID.", "--camera-id: Specific camera ID."));
                                    *changed |= row_text(ui, "Camera Size", &mut p.camera_size, txt.pick("--camera-size: Kamera çözünürlüğü (örn. 1920x1080).", "--camera-size: Camera resolution (e.g. 1920x1080)."));
                                    *changed |= preset_text_row(ui, "cfps_p", "Camera FPS", &mut p.camera_fps, &["15", "24", "30", "60"], def_lbl, txt.pick("--camera-fps: Kamera kare hızı.", "--camera-fps: Camera frame rate."));
                                });
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                *changed |= toggle_chip(ui, &mut p.no_video, "--no-video", txt.pick("Video akışını tamamen kapatır (sadece ses için).", "Disables video forwarding (audio only)."));
                                *changed |= toggle_chip(ui, &mut p.no_video_playback, "--no-video-playback", txt.pick("Görüntüyü PC ekranında çizmeden sadece kayıt alır.", "Disables video playback window while recording."));
                                *changed |= toggle_chip(
                                    ui,
                                    &mut p.no_mipmaps,
                                    "--no-mipmaps",
                                    txt.pick(
                                        "OpenGL mipmap üretimini kapatır (yalnızca --render-driver=opengl ile etkilidir).\nAÇIK: Küçük ekranda görüntü hafif daha keskin olabilir ama kenarlarda titreme yapabilir.\nKAPALI (önerilen): Küçültülen görüntü daha yumuşak ve akıcı görünür.",
                                        "Disables OpenGL mipmap generation (only affects --render-driver=opengl).\nON: Slightly sharper on small windows, may shimmer/alias.\nOFF (recommended): Smoother downscaled rendering.",
                                    ),
                                );
                                *changed |= toggle_chip(ui, &mut p.print_fps, "--print-fps", txt.pick("Anlık FPS bilgisini konsola yazar.", "Logs live FPS measurements."));
                            });
                        });
                    };
                    if two_col {
                        ui.columns(2, |cols| {
                            draw_video(&mut cols[0], p, &mut changed);
                            draw_cam(&mut cols[1], p, &mut changed);
                        });
                    } else {
                        draw_video(ui, p, &mut changed);
                        ui.add_space(8.0);
                        draw_cam(ui, p, &mut changed);
                    }
                }
                EditorSubTab::AudioInput => {
                    ui.columns(2, |cols| {
                        let slot_l = cols[0].available_width();
                        card_frame(&cols[0]).show(&mut cols[0], |ui| {
                            let inner_w = (slot_l - 28.0).max(200.0);
                            ui.set_max_width(inner_w);
                            ui.set_min_width(inner_w);
                            let val_w = (inner_w - 130.0).max(110.0);
                            ui.label(egui::RichText::new(txt.pick("Ses Ayarları", "Audio Settings")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("ai_aud")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(105.0)
                                .max_col_width(val_w)
                                .show(ui, |ui| {
                                    changed |= preset_text_row(
                                        ui,
                                        "ab_pre",
                                        txt.pick("Ses Bitrate", "Audio Bitrate"),
                                        &mut p.audio_bit_rate,
                                        &["64K", "96K", "128K", "192K", "256K", "320K"],
                                        txt.pick("Varsayılan (128K)", "Default (128K)"),
                                        txt.pick(
                                            "Ses kalitesini belirler. Sayı büyüdükçe ses netleşir ama biraz daha fazla internet/CPU kullanır.\nVarsayılan: Boş (128K) — günlük kullanım için idealdir.",
                                            "Sets audio quality. Higher = clearer sound, slightly more bandwidth.\nDefault: Empty (128K) — ideal for everyday use.",
                                        ),
                                    );
                                    changed |= combo_row(
                                        ui,
                                        "asrc_c",
                                        txt.pick("Ses Kaynağı", "Audio Source"),
                                        &mut p.audio_source,
                                        &["output", "playback", "mic", "mic-unprocessed", "mic-camcorder", "mic-voice-recognition", "mic-voice-communication", "voice-call", "voice-call-uplink", "voice-call-downlink"],
                                        txt.pick("Varsayılan (output)", "Default (output)"),
                                        txt.pick(
                                            "Telefondan hangi sesin PC'ye geleceğini seçer.\n• output (Varsayılan): Telefonun tüm normal sesleri (video, oyun vb.).\n• mic: Telefonun mikrofonu.\n• voice-call: Telefon görüşmesi sesi (her cihazda çalışmayabilir).",
                                            "Chooses which device audio is sent to your PC.\n• output (Default): Normal device audio (videos, games).\n• mic: Device microphone.\n• voice-call: Phone call audio (device-dependent).",
                                        ),
                                    );
                                    changed |= combo_row(
                                        ui,
                                        "acod_c",
                                        "Audio Codec",
                                        &mut p.audio_codec,
                                        &["opus", "aac", "flac", "raw"],
                                        txt.pick("Varsayılan (opus)", "Default (opus)"),
                                        txt.pick(
                                            "Sesin nasıl sıkıştırılacağını seçer.\nVarsayılan: Boş (opus) — en düşük gecikme ve iyi kalite. Değiştirmenize genelde gerek yoktur.",
                                            "Audio compression format.\nDefault: Empty (opus) — lowest latency and great quality. Usually leave empty.",
                                        ),
                                    );
                                    changed |= row_text(
                                        ui,
                                        "Audio Encoder",
                                        &mut p.audio_encoder,
                                        txt.pick(
                                            "Telefondaki belirli bir ses kodlayıcıyı zorla seçer.\nVarsayılan: Boş (en iyisini otomatik seçer). Sorun yoksa boş bırakın.",
                                            "Forces a specific Android audio encoder.\nDefault: Empty (auto-select). Leave empty unless troubleshooting.",
                                        ),
                                    );
                                    changed |= row_text(
                                        ui,
                                        "Buffer (ms)",
                                        &mut p.audio_buffer,
                                        txt.pick(
                                            "Ses kesik kesik geliyorsa küçük bir bekleme süresi ekler (örn. 50 veya 100 ms).\nVarsayılan: Boş (50 ms). Seste takılma yoksa boş bırakın.",
                                            "Adds a small audio buffer if sound stutters (e.g. 50 or 100 ms).\nDefault: Empty (50 ms). Leave empty if audio is smooth.",
                                        ),
                                    );
                                    changed |= row_text(
                                        ui,
                                        "Output Buffer",
                                        &mut p.audio_output_buffer,
                                        txt.pick(
                                            "PC tarafındaki ses çıkış tamponu (ms).\nVarsayılan: Boş. Seste çıtırtı yoksa değiştirmeyin.",
                                            "PC-side audio output buffer size (ms).\nDefault: Empty. Leave empty unless you hear crackling.",
                                        ),
                                    );
                                });
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.no_audio,
                                    "--no-audio",
                                    txt.pick(
                                        "Telefondan PC'ye ses aktarımını tamamen kapatır.\nNe zaman açılır: Sadece görüntü istiyorsanız veya ses sorun çıkarıyorsa.\nVarsayılan: KAPALI (ses açık).",
                                        "Turns off all audio forwarding from phone to PC.\nUse when: You only want video.\nDefault: OFF (audio enabled).",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.require_audio,
                                    "--require-audio",
                                    txt.pick(
                                        "Ses başlatılamazsa scrcpy'nin açılmamasını sağlar.\nNe zaman açılır: Ses kaydı alırken sessiz video oluşmasın istiyorsanız.\nVarsayılan: KAPALI.",
                                        "Prevents scrcpy from starting if audio fails.\nUse when: Recording audio is mandatory.\nDefault: OFF.",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.audio_dup,
                                    "--audio-dup",
                                    txt.pick(
                                        "Sesi PC'ye gönderirken telefon hoparlöründen de çalmaya devam eder (Android 13+).\nVarsayılan: KAPALI (ses sadece PC'den gelir).",
                                        "Keeps playing audio on the phone speaker while forwarding to PC (Android 13+).\nDefault: OFF (audio plays on PC only).",
                                    ),
                                );
                            });
                        });

                        let slot_r = cols[1].available_width();
                        card_frame(&cols[1]).show(&mut cols[1], |ui| {
                            let inner_w = (slot_r - 28.0).max(200.0);
                            ui.set_max_width(inner_w);
                            ui.set_min_width(inner_w);
                            let val_w = (inner_w - 130.0).max(110.0);
                            ui.label(egui::RichText::new(txt.pick("Giriş ve Pano", "Input & Clipboard")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("ai_inp")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(105.0)
                                .max_col_width(val_w)
                                .show(ui, |ui| {
                                    changed |= combo_row(
                                        ui,
                                        "kbd_c",
                                        txt.pick("Klavye", "Keyboard"),
                                        &mut p.keyboard_mode,
                                        &["disabled", "sdk", "uhid", "aoa"],
                                        txt.pick("Varsayılan (sdk)", "Default (sdk)"),
                                        txt.pick(
                                            "PC klavyesiyle telefonda nasıl yazı yazılacağını seçer.\n• sdk (Varsayılan): Normal kullanım için en kolayı.\n• uhid: Fiziksel USB klavye gibi davranır (Türkçe karakterler ve oyunlar için iyi).\n• disabled: Klavyeyi kapatır.",
                                            "How your PC keyboard types on the phone.\n• sdk (Default): Easiest for everyday use.\n• uhid: Acts like a physical USB keyboard (great for games/layouts).\n• disabled: Turns keyboard off.",
                                        ),
                                    );
                                    changed |= combo_row(
                                        ui,
                                        "mse_c",
                                        txt.pick("Fare", "Mouse"),
                                        &mut p.mouse_mode,
                                        &["disabled", "sdk", "uhid", "aoa"],
                                        txt.pick("Varsayılan (sdk)", "Default (sdk)"),
                                        txt.pick(
                                            "PC faresinin telefonda nasıl çalışacağını seçer.\n• sdk (Varsayılan): Normal dokunma gibi çalışır.\n• uhid: Telefonda gerçek fare imleci çıkar (oyun/masaüstü modu için).\n• disabled: Fareyi kapatır.",
                                            "How your PC mouse controls the phone.\n• sdk (Default): Normal touch control.\n• uhid: Shows a real mouse cursor (games/desktop mode).\n• disabled: Turns mouse off.",
                                        ),
                                    );
                                    changed |= combo_row(
                                        ui,
                                        "gmp_c",
                                        "Gamepad",
                                        &mut p.gamepad_mode,
                                        &["disabled", "uhid", "aoa"],
                                        txt.pick("Varsayılan (Kapalı)", "Default (Off)"),
                                        txt.pick(
                                            "PC'ye takılı oyun kolunu telefona bağlar.\nVarsayılan: Boş (kapalı). Oyun kolu kullanıyorsanız 'uhid' seçin.",
                                            "Forwards a PC game controller to the phone.\nDefault: Empty (off). Choose 'uhid' if using a gamepad.",
                                        ),
                                    );
                                    changed |= row_text(
                                        ui,
                                        "Mouse Bind",
                                        &mut p.mouse_bind,
                                        txt.pick(
                                            "Farenin sağ / orta / yan tuşlarının telefonda ne yapacağını belirler (geri, ana ekran vb.).\nVarsayılan: Boş (scrcpy kendi ayarını kullanır). Ne yaptığınızı bilmiyorsanız boş bırakın.",
                                            "Assigns right/middle/side mouse buttons (back, home, etc.).\nDefault: Empty. Leave empty for standard behavior.",
                                        ),
                                    );
                                    changed |= combo_row(
                                        ui,
                                        "smod_c",
                                        "Shortcut Mod",
                                        &mut p.shortcut_mod,
                                        &["lalt", "ralt", "lctrl", "rctrl", "lsuper", "rsuper"],
                                        txt.pick("Varsayılan (lalt)", "Default (lalt)"),
                                        txt.pick(
                                            "scrcpy kısayollarını (tam ekran Alt+F, geri Alt+B vb.) hangi tuşla kullanacağınızı seçer.\nVarsayılan: Boş (Sol Alt / lalt).",
                                            "Modifier key for scrcpy shortcuts (Alt+F fullscreen, Alt+B back, etc.).\nDefault: Empty (Left Alt / lalt).",
                                        ),
                                    );
                                });
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.no_control,
                                    "--no-control",
                                    txt.pick(
                                        "Sadece görüntü izleme modu: Fare ve klavyeniz telefona dokunamaz.\nNe zaman açılır: Ekranı sadece izlerken yanlışlıkla tıklamamak için.\nVarsayılan: KAPALI (kontrol açık).",
                                        "View-only mode: your mouse and keyboard cannot control the phone.\nUse when: Watching without accidentally clicking.\nDefault: OFF (control enabled).",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.otg,
                                    "--otg",
                                    txt.pick(
                                        "Görüntü olmadan sadece USB kablosuyla klavye/fare gönderir (ADB bile gerekmez).\nNe zaman açılır: Ekranı kırık veya USB hata ayıklaması kapalı telefonda.\nVarsayılan: KAPALI.",
                                        "Controls the phone with keyboard/mouse over USB without mirroring or ADB.\nUse when: Screen is broken or USB debugging is off.\nDefault: OFF.",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.raw_key_events,
                                    "--raw-key-events",
                                    txt.pick(
                                        "Klavyeden yazdığınız harfler yerine ham tuş sinyali gönderir.\nNe zaman açılır: Oyunlarda veya kısayol tuşları çalışmıyorsa. Normal yazı yazarken Türkçe karakterleri bozabilir.\nVarsayılan: KAPALI.",
                                        "Sends raw key signals instead of text characters.\nUse when: Games or shortcuts don't register.\nDefault: OFF.",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.prefer_text,
                                    "--prefer-text",
                                    txt.pick(
                                        "Harf ve rakamları doğrudan yazı olarak telefona yazar.\nNe zaman açılır: Türkçe/özel karakterler yanlış çıkıyorsa. Oyunlarda WASD çalışmayabilir.\nVarsayılan: KAPALI.",
                                        "Injects letters/numbers directly as text.\nUse when: Typing special characters fails (may break WASD in games).\nDefault: OFF.",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.no_key_repeat,
                                    "--no-key-repeat",
                                    txt.pick(
                                        "Bir tuşa basılı tuttuğunuzda sürekli tekrar etmesini engeller.\nNe zaman açılır: Oyunlarda veya uzak kontrolde takılma oluyorsa.\nVarsayılan: KAPALI.",
                                        "Stops a held key from repeating automatically.\nUse when: Playing games that treat repeats badly.\nDefault: OFF.",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.forward_all_clicks,
                                    "--forward-all-clicks",
                                    txt.pick(
                                        "Sağ ve orta fare tıklamalarını 'Geri / Ana Ekran' yerine doğrudan uygulamaya gönderir.\nNe zaman açılır: Uzak masaüstü veya sağ tık kullanan oyunlarda.\nVarsayılan: KAPALI.",
                                        "Sends right/middle clicks straight to apps instead of Back/Home.\nUse when: Remote desktop or games using right-click.\nDefault: OFF.",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.legacy_paste,
                                    "--legacy-paste",
                                    txt.pick(
                                        "Ctrl+V yaptığınızda yazıyı tek tek klavyeyle yazar gibi yapıştırır.\nNe zaman açılır: Normal yapıştırma bazı uygulamalarda çalışmıyorsa.\nVarsayılan: KAPALI.",
                                        "Pastes text by simulating keystrokes on Ctrl+V.\nUse when: Normal paste doesn't work in an app.\nDefault: OFF.",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.no_clipboard_autosync,
                                    "--no-clipboard-autosync",
                                    txt.pick(
                                        "PC'de kopyaladığınız yazıların telefona otomatik geçmesini (ve tersini) kapatır.\nNe zaman açılır: Şifre/gizli bilgi kopyalarken telefona gitmesin istiyorsanız.\nVarsayılan: KAPALI (pano otomatik paylaşılır).",
                                        "Stops automatic clipboard sharing between PC and phone.\nUse when: You don't want copied passwords synced to phone.\nDefault: OFF (clipboard synced).",
                                    ),
                                );
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.show_touches,
                                    "--show-touches",
                                    txt.pick(
                                        "Ekrana dokunduğunuz yerde beyaz küçük bir nokta gösterir.\nNe zaman açılır: Ekran kaydı/video çekerken nereye tıkladığınızı göstermek için.\nVarsayılan: Normal kullanımda KAPALI.",
                                        "Shows a small white dot wherever you tap on the phone screen.\nUse when: Recording tutorials/demos.\nDefault: OFF for normal use.",
                                    ),
                                );
                            });
                        });
                    });
                }
                EditorSubTab::WindowRecord => {
                    ui.columns(2, |cols| {
                        let slot_l = cols[0].available_width();
                        card_frame(&cols[0]).show(&mut cols[0], |ui| {
                            let inner_w = (slot_l - 28.0).max(200.0);
                            ui.set_max_width(inner_w);
                            ui.set_min_width(inner_w);
                            let val_w = (inner_w - 130.0).max(110.0);
                            ui.label(egui::RichText::new(txt.pick("Pencere ve Güç", "Window & Power")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("wr_win")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(105.0)
                                .max_col_width(val_w)
                                .show(ui, |ui| {
                                    changed |= row_text(ui, "Width", &mut p.window_width, txt.pick("--window-width: Başlangıç pencere genişliği (px).\nVarsayılan: Boş (otomatik boyut).", "--window-width: Initial window width.\nDefault: Empty (auto)."));
                                    changed |= row_text(ui, "Height", &mut p.window_height, txt.pick("--window-height: Başlangıç pencere yüksekliği (px).\nVarsayılan: Boş (otomatik boyut).", "--window-height: Initial window height.\nDefault: Empty (auto)."));
                                });
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(txt.pick(
                                    "Not: Pencere konumu (Window X / Y) ve tam ekran monitör seçimi 'Monitör ve Ses' sekmesindedir.",
                                    "Note: Window X / Y position and monitor selection live in the 'Monitor & Audio' tab.",
                                ))
                                .size(11.0)
                                .color(muted_color(ui)),
                            );
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                changed |= toggle_chip(ui, &mut p.always_on_top, "--always-on-top", txt.pick("scrcpy penceresini her zaman üstte tutar.", "Keep scrcpy window always on top."));
                                changed |= toggle_chip(ui, &mut p.fullscreen, "--fullscreen", txt.pick("Tam ekran olarak başlatır.", "Start scrcpy in fullscreen mode."));
                                changed |= toggle_chip(ui, &mut p.borderless, "--window-borderless", txt.pick("Çerçevesiz pencere olarak açar.", "Start without window borders."));
                                changed |= toggle_chip(ui, &mut p.no_window, "--no-window", txt.pick("Pencere açmadan arka planda çalışır.", "Disable scrcpy window."));
                                changed |= toggle_chip(ui, &mut p.turn_screen_off, "--turn-screen-off", txt.pick("Bağlanınca telefon ekranını kapatır.", "Turn off physical device screen on start."));
                                changed |= toggle_chip(ui, &mut p.stay_awake, "--stay-awake", txt.pick("Bağlıyken cihazı uyanık tutar.", "Prevent device from sleeping while connected."));
                                changed |= toggle_chip(ui, &mut p.disable_screensaver, "--disable-screensaver", txt.pick("Bilgisayarın ekran koruyucusunu kapatır.", "Disable PC screensaver while running."));
                                changed |= toggle_chip(ui, &mut p.power_off_on_close, "--power-off-on-close", txt.pick("scrcpy kapanınca telefon ekranını kapatır.", "Turn off device screen on exit."));
                                changed |= toggle_chip(ui, &mut p.no_power_on, "--no-power-on", txt.pick("Başlarken kapalı ekranı uyandırmaz.", "Do not power on device on start."));
                                changed |= toggle_chip(ui, &mut p.kill_adb_on_close, "--kill-adb-on-close", txt.pick("scrcpy kapanınca ADB sunucusunu durdurur.", "Kill ADB server when scrcpy exits."));
                            });
                        });

                        let slot_r = cols[1].available_width();
                        card_frame(&cols[1]).show(&mut cols[1], |ui| {
                            let inner_w = (slot_r - 28.0).max(200.0);
                            ui.set_max_width(inner_w);
                            ui.set_min_width(inner_w);
                            let val_w = (inner_w - 130.0).max(110.0);
                            ui.label(egui::RichText::new(txt.pick("Kayıt ve Süre", "Recording & Limits")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("wr_rec")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(105.0)
                                .max_col_width(val_w)
                                .show(ui, |ui| {
                                    changed |= row_text(ui, txt.pick("Kayıt Dosyası (-r)", "Record File (-r)"), &mut p.record_file, txt.pick("-r: Video/ses kayıt dosya yolu (örn. kayit.mp4).", "-r: Output recording path (e.g. capture.mp4)."));
                                    changed |= combo_row(ui, "rfmt_c", txt.pick("Kayıt Formatı", "Record Format"), &mut p.record_format, &["mp4", "mkv", "m4a", "mka", "opus", "aac", "flac", "wav"], def_lbl, txt.pick("--record-format: Kayıt dosya biçimi.", "--record-format: Recording container format."));
                                    changed |= row_text(ui, txt.pick("Süre Sınırı (sn)", "Time Limit (s)"), &mut p.time_limit, txt.pick("--time-limit: Oturum süresi (saniye).", "--time-limit: Maximum session duration in seconds."));
                                    changed |= combo_row(ui, "poe_c", txt.pick("Çıkışta Bekle", "Pause on Exit"), &mut p.pause_on_exit, &["true", "false", "if-error"], txt.pick("Varsayılan (false)", "Default (false)"), txt.pick("--pause-on-exit: Kapanmadan önce konsolu açık tutma kuralı.\nVarsayılan: false (hemen kapanır).", "--pause-on-exit: Pause before exiting.\nDefault: false."));
                                });
                            ui.add_space(10.0);
                            changed |= toggle_chip(
                                ui,
                                &mut p.record_wav_pattern,
                                txt.pick("Tarih-saat etiketli WAV ses kaydı", "Timestamped WAV audio recording"),
                                txt.pick("Otomatik ses_kaydi_YYYYMMDD_HHMMSS.wav dosyasına kaydeder.", "Automatically records to ses_kaydi_YYYYMMDD_HHMMSS.wav."),
                            );
                        });
                    });
                }
                EditorSubTab::Automation => {
                    ui.columns(2, |cols| {
                        card_frame(&cols[0]).show(&mut cols[0], |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                egui::RichText::new(txt.pick(
                                    "Monitör Açma / Kapatma Otomasyonu",
                                    "Monitor Power Automation",
                                ))
                                .size(14.0)
                                .strong(),
                            );
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(txt.pick(
                                    "Örn: MultiMonitorTool.exe /LoadConfig \"2monitorust.cfg\" ile 2. monitörü açın, scrcpy kapanınca otomatik kapatın.",
                                    "Example: run MultiMonitorTool.exe /LoadConfig \"2monitorust.cfg\" on launch and disable it on exit.",
                                ))
                                .size(11.5)
                                .color(muted_color(ui)),
                            );
                            ui.add_space(8.0);
                            egui::Grid::new("auto_mon")
                                .num_columns(2)
                                .spacing([12.0, 8.0])
                                .min_col_width(135.0)
                                .show(ui, |ui| {
                                    changed |= row_text(
                                        ui,
                                        txt.pick("Açılış Öncesi Komut", "Pre-Launch Cmd"),
                                        &mut p.pre_launch_cmd,
                                        txt.pick(
                                            "scrcpy başlamadan önce gizli çalıştırılır (CMD penceresi açılmaz).",
                                            "Runs silently before scrcpy launches (no CMD window).",
                                        ),
                                    );
                                    ui.label(egui::RichText::new(txt.pick("Açılış Beklemesi (ms)", "Startup Delay (ms)")).color(muted_color(ui)))
                                        .on_hover_text(txt.pick(
                                            "Monitör açıldıktan sonra scrcpy başlamadan beklenecek süre (önerilen: 1000–1500 ms).",
                                            "Delay after pre-launch command before scrcpy starts (recommended: 1000–1500 ms).",
                                        ));
                                    let mut delay = p.pre_launch_delay_ms;
                                    if ui
                                        .add(egui::DragValue::new(&mut delay).range(0..=15000).speed(50.0).suffix(" ms"))
                                        .changed()
                                    {
                                        p.pre_launch_delay_ms = delay;
                                        changed = true;
                                    }
                                    ui.end_row();
                                    changed |= row_text(
                                        ui,
                                        txt.pick("Kapanış Sonrası Komut", "Post-Exit Cmd"),
                                        &mut p.post_exit_cmd,
                                        txt.pick(
                                            "scrcpy kapandığı an gizli çalıştırılır (örn. 2monitorkapali.cfg).",
                                            "Runs silently right after scrcpy exits (e.g. disable 2nd monitor).",
                                        ),
                                    );
                                });
                            ui.add_space(5.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new(txt.pick("Hazır Windows (ek araçsız):", "Built-in Windows:")).size(11.0).color(muted_color(ui)));
                                if ui
                                    .button(egui::RichText::new(txt.pick("Ekranı Genişlet + Kapat", "Extend + Internal")).size(11.0))
                                    .on_hover_text(txt.pick(
                                        "Açılışta 2. monitörü genişletir, scrcpy kapanınca tekrar kapatır.",
                                        "Extends to 2nd monitor on launch and switches back to internal on exit.",
                                    ))
                                    .clicked()
                                {
                                    p.pre_launch_cmd = r"C:\Windows\System32\DisplaySwitch.exe /extend".to_string();
                                    p.post_exit_cmd = r"C:\Windows\System32\DisplaySwitch.exe /internal".to_string();
                                    if p.pre_launch_delay_ms == 0 {
                                        p.pre_launch_delay_ms = 1200;
                                    }
                                    changed = true;
                                }
                                if ui
                                    .button(egui::RichText::new(txt.pick("Sadece Genişlet (Açık Kalsın)", "Extend Only (Keep On)")).size(11.0))
                                    .on_hover_text(txt.pick(
                                        "Açılışta 2. monitörü açar ama scrcpy kapanınca monitörü kapatmaz.",
                                        "Extends on launch and leaves the 2nd monitor open after scrcpy exits.",
                                    ))
                                    .clicked()
                                {
                                    p.pre_launch_cmd = r"C:\Windows\System32\DisplaySwitch.exe /extend".to_string();
                                    p.post_exit_cmd.clear();
                                    if p.pre_launch_delay_ms == 0 {
                                        p.pre_launch_delay_ms = 1200;
                                    }
                                    changed = true;
                                }
                                if !p.post_exit_cmd.is_empty()
                                    && ui
                                        .button(egui::RichText::new(txt.pick("Kapanışı Temizle", "Clear Exit")).size(11.0))
                                        .on_hover_text(txt.pick(
                                            "Kapanış Sonrası Komut alanını tek tıkla boşaltır.",
                                            "Clears the post-exit command so the monitor stays on.",
                                        ))
                                        .clicked()
                                {
                                    p.post_exit_cmd.clear();
                                    changed = true;
                                }
                            });
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(txt.pick("2. Monitör Tam Ekran Konumu", "2nd Monitor Fullscreen Position"))
                                        .size(12.5)
                                        .strong(),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .button(egui::RichText::new(txt.pick("Monitörleri Yenile", "Refresh Monitors")).size(11.5))
                                        .on_hover_text(txt.pick("Bağlı tüm ekranları ve koordinatlarını otomatik bulur.", "Auto-detects all connected displays and coordinates."))
                                        .clicked()
                                    {
                                        refresh_monitors = true;
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            if !monitors_list.is_empty() {
                                ui.label(
                                    egui::RichText::new(txt.pick(
                                        "Not: Konum seçerken hedef monitörün açık olması gerekir; kapalıysa önce açıp 'Monitörleri Yenile'ye basın.",
                                        "Note: Target monitor must be turned on when picking coordinates; turn it on and click 'Refresh Monitors'.",
                                    ))
                                    .size(11.0)
                                    .color(v.warn_fg_color),
                                );
                                ui.label(
                                    egui::RichText::new(txt.pick("Bir monitöre tıklayın — X ve Y otomatik doldurulur:", "Click a monitor to auto-fill X and Y:"))
                                        .size(11.2)
                                        .color(muted_color(ui)),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    for m in &monitors_list {
                                        let lbl = m.label(lang == haytool_scrcpy_core::config::Language::Tr);
                                        let active = p.window_x == m.x.to_string() && p.window_y == m.y.to_string();
                                        let btn = egui::Button::new(
                                            egui::RichText::new(lbl).size(11.5).color(if active {
                                                v.selection.stroke.color
                                            } else {
                                                v.text_color()
                                            }),
                                        )
                                        .fill(if active {
                                            v.selection.bg_fill
                                        } else {
                                            v.widgets.inactive.bg_fill
                                        });
                                        if ui
                                            .add(btn)
                                            .on_hover_text(format!("Window X: {}  |  Window Y: {}", m.x, m.y))
                                            .clicked()
                                        {
                                            p.window_x = m.x.to_string();
                                            p.window_y = m.y.to_string();
                                            p.fullscreen = true;
                                            changed = true;
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                            }
                            ui.horizontal_wrapped(|ui| {
                                changed |= toggle_chip(
                                    ui,
                                    &mut p.fullscreen,
                                    txt.pick("Tam Ekran (--fullscreen)", "Fullscreen (--fullscreen)"),
                                    txt.pick("Hedef monitörde tam ekran açar.", "Opens fullscreen on the target monitor."),
                                );
                            });
                            ui.add_space(6.0);
                            egui::Grid::new("auto_mon_pos")
                                .num_columns(2)
                                .spacing([12.0, 6.0])
                                .min_col_width(135.0)
                                .show(ui, |ui| {
                                    changed |= row_text(ui, "Window X", &mut p.window_x, txt.pick("Seçilen monitörün sol üst X koordinatı.", "Top-left X coordinate of selected monitor."));
                                    changed |= row_text(ui, "Window Y", &mut p.window_y, txt.pick("Seçilen monitörün sol üst Y koordinatı.", "Top-left Y coordinate of selected monitor."));
                                });
                        });

                        card_frame(&cols[1]).show(&mut cols[1], |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(txt.pick("Ses Çıkışı Yönlendirme", "Audio Output Routing"))
                                        .size(14.0)
                                        .strong(),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    pill_track_frame(ui).show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            if segmented_tab(
                                                ui,
                                                !p.audio_use_svv,
                                                "Native Windows",
                                                txt.pick(
                                                    "Ek program gerektirmeyen yerleşik Windows ses yönlendirme.",
                                                    "Built-in Windows audio routing (no external tool required).",
                                                ),
                                            )
                                            .clicked()
                                            {
                                                p.audio_use_svv = false;
                                                p.audio_output_on_launch.clear();
                                                p.audio_output_on_exit.clear();
                                                changed = true;
                                            }
                                            if segmented_tab(
                                                ui,
                                                p.audio_use_svv,
                                                "SoundVolumeView",
                                                txt.pick(
                                                    "NirSoft SoundVolumeView.exe ile ses yönlendirme (Windows 11 25H2 için önerilir).",
                                                    "Audio routing via NirSoft SoundVolumeView.exe (recommended on Windows 11 25H2).",
                                                ),
                                            )
                                            .clicked()
                                            {
                                                p.audio_use_svv = true;
                                                p.audio_device_id.clear();
                                                p.audio_device_name.clear();
                                                changed = true;
                                            }
                                        });
                                    });
                                });
                            });
                            ui.add_space(6.0);

                            if !p.audio_use_svv {
                                ui.label(
                                    egui::RichText::new(txt.pick(
                                        "Windows varsayılanına dokunmadan SADECE bu profilin scrcpy sesini seçilen cihaza yönlendirir. Hiçbir ek program gerekmez.",
                                        "Routes ONLY this profile's scrcpy audio to the selected device without touching Windows default. Zero external tools required.",
                                    ))
                                    .size(11.5)
                                    .color(muted_color(ui)),
                                );
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(txt.pick("Hedef Ses Cihazı:", "Target Audio Device:")).size(12.0).color(muted_color(ui)));
                                    let sel_txt = if p.audio_device_id.is_empty() {
                                        txt.pick("Varsayılan (Windows)", "Default (Windows)").to_string()
                                    } else if !p.audio_device_name.is_empty() {
                                        p.audio_device_name.clone()
                                    } else {
                                        p.audio_device_id.clone()
                                    };
                                    egui::ComboBox::from_id_salt("native_audio_combo")
                                        .width((ui.available_width() - 96.0).max(150.0))
                                        .selected_text(sel_txt)
                                        .show_ui(ui, |ui| {
                                            if ui
                                                .selectable_label(
                                                    p.audio_device_id.is_empty(),
                                                    txt.pick("Varsayılan (Windows)", "Default (Windows)"),
                                                )
                                                .clicked()
                                            {
                                                p.audio_device_id.clear();
                                                p.audio_device_name.clear();
                                                changed = true;
                                            }
                                            for dev in &native_audio_list {
                                                if ui
                                                    .selectable_label(p.audio_device_id == dev.id, &dev.name)
                                                    .on_hover_text(&dev.id)
                                                    .clicked()
                                                {
                                                    p.audio_device_id = dev.id.clone();
                                                    p.audio_device_name = dev.name.clone();
                                                    changed = true;
                                                }
                                            }
                                        })
                                        .response
                                        .on_hover_text(txt.pick(
                                            "Seçilen cihaz yalnızca bu scrcpy oturumu için kullanılır; kapanınca otomatik varsayılana döner.",
                                            "Selected device is used only for this scrcpy session; resets to default automatically on exit.",
                                        ));
                                    if ui
                                        .button(egui::RichText::new(txt.pick("Yenile", "Refresh")).size(11.5))
                                        .on_hover_text(txt.pick(
                                            "Bağlı Windows ses çıkış cihazlarını yeniden listeler.",
                                            "Rescans active Windows playback devices.",
                                        ))
                                        .clicked()
                                    {
                                        refresh_native_audio = true;
                                    }
                                });
                            } else {
                                egui::Frame::none()
                                    .fill(v.extreme_bg_color)
                                    .stroke(egui::Stroke::new(1.0_f32, divider_color(ui)))
                                    .rounding(egui::Rounding::same(10.0))
                                    .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                egui::RichText::new(txt.pick(
                                                    "Neden SoundVolumeView.exe?",
                                                    "Why SoundVolumeView.exe?",
                                                ))
                                                .size(12.0)
                                                .strong(),
                                            );
                                            if ui
                                                .add(
                                                    egui::Label::new(
                                                        egui::RichText::new(txt.pick(
                                                            "Resmi İndirme Sayfası (NirSoft)",
                                                            "Official Download (NirSoft)",
                                                        ))
                                                        .size(11.5)
                                                        .strong()
                                                        .color(v.hyperlink_color)
                                                        .underline(),
                                                    )
                                                    .sense(egui::Sense::click()),
                                                )
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .on_hover_text("https://www.nirsoft.net/utils/sound_volume_view.html")
                                                .clicked()
                                            {
                                                ctx.open_url(egui::OpenUrl::new_tab(
                                                    "https://www.nirsoft.net/utils/sound_volume_view.html",
                                                ));
                                            }
                                        });
                                        ui.add_space(3.0);
                                        ui.label(
                                            egui::RichText::new(txt.pick(
                                                "Windows 11 25H2 uygulama bazlı ses yönlendirme için resmi bir komut sunmaz; scrcpy.exe adını değiştirmek fare profillerini bozar.\n1) Linkten indirip çıkarın.  2) 'Seç...' ile SoundVolumeView.exe gösterin.  3) 'Ses Cihazlarını Tara'ya basın.  4) 'Sadece scrcpy' seçin — scrcpy kapanınca otomatik varsayılana döner.",
                                                "Windows 11 25H2 provides no official CLI for per-app audio routing, and renaming scrcpy.exe breaks mouse profiles.\n1) Download & extract.  2) Pick SoundVolumeView.exe.  3) Click 'Scan Audio'.  4) Click 'scrcpy Only' — resets to default automatically on exit.",
                                            ))
                                            .size(11.0)
                                            .color(muted_color(ui)),
                                        );
                                    });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new("SoundVolumeView.exe").size(11.5).color(muted_color(ui)))
                                        .on_hover_text(txt.pick(
                                            "NirSoft SoundVolumeView.exe yolu.",
                                            "Path to NirSoft SoundVolumeView.exe.",
                                        ));
                                    let w = (ui.available_width() - 165.0).max(90.0);
                                    ui.add(
                                        egui::TextEdit::singleline(&mut svv_path_local)
                                            .margin(egui::Margin::symmetric(7.0, 4.0))
                                            .desired_width(w),
                                    )
                                    .on_hover_text(txt.pick(
                                        "SoundVolumeView.exe dosyasının tam yolu.",
                                        "Full path to SoundVolumeView.exe.",
                                    ));
                                    if ui
                                        .button(egui::RichText::new(txt.pick("Seç...", "Browse...")).size(11.5))
                                        .on_hover_text(txt.pick("SoundVolumeView.exe dosyasını seçin.", "Browse for SoundVolumeView.exe."))
                                        .clicked()
                                    {
                                        pick_svv = true;
                                    }
                                    if ui
                                        .button(egui::RichText::new(txt.pick("Ses Cihazlarını Tara", "Scan Audio")).size(11.5))
                                        .on_hover_text(txt.pick("Windows ses çıkış cihazlarını listeler.", "Lists Windows playback devices."))
                                        .clicked()
                                    {
                                        scan_audio = true;
                                    }
                                });
                                ui.add_space(6.0);
                                egui::Grid::new("auto_aud")
                                    .num_columns(2)
                                    .spacing([12.0, 6.0])
                                    .min_col_width(135.0)
                                    .show(ui, |ui| {
                                        changed |= row_text(
                                            ui,
                                            txt.pick("Açılışta Ses Komutu", "On Launch Audio Cmd"),
                                            &mut p.audio_output_on_launch,
                                            txt.pick("Listeden tıkladığınızda otomatik dolar.", "Auto-filled when you click a device below."),
                                        );
                                        changed |= row_text(
                                            ui,
                                            txt.pick("Kapanışta Ses Komutu", "On Exit Audio Cmd"),
                                            &mut p.audio_output_on_exit,
                                            txt.pick(
                                                "Sadece scrcpy seçildiğinde scrcpy kapanınca otomatik varsayılana sıfırlanır. Sistem genelinde değiştirmek için Kapanış butonuna basın.",
                                                "Automatically resets to default on exit for 'scrcpy Only'. Use 'Exit' to restore system-wide default.",
                                            ),
                                        );
                                    });
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(
                                        if p.audio_output_on_launch.to_ascii_lowercase().contains("/setappdefault")
                                            || p.audio_output_on_launch.trim().is_empty()
                                        {
                                            txt.pick(
                                                "ℹ 'Sadece scrcpy' modunda Kapanış boş bırakılırsa scrcpy kapandığında ses otomatik Varsayılan (Windows)'a döner.",
                                                "ℹ In 'scrcpy Only' mode, leaving Exit empty automatically resets audio to Default (Windows) when scrcpy closes.",
                                            )
                                        } else {
                                            txt.pick(
                                                "⚠ 'Açılış' (/SetDefault) modunda Kapanış boş kalırsa Windows sesi seçili cihazda kalır — dönmesi için ana cihazınızda 'Kapanış' seçin.",
                                                "⚠ In 'Launch' (/SetDefault) mode, leaving Exit empty keeps Windows audio on that device — click 'Exit' on your main device to restore.",
                                            )
                                        },
                                    )
                                    .size(11.0)
                                    .color(if p.audio_output_on_launch.to_ascii_lowercase().contains("/setappdefault")
                                        || p.audio_output_on_launch.trim().is_empty()
                                    {
                                        muted_color(ui)
                                    } else {
                                        v.warn_fg_color
                                    }),
                                );
                                ui.add_space(5.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .button(egui::RichText::new(txt.pick("🔊 Açılış: Windows Varsayılanı (Sadece scrcpy)", "🔊 Launch: Windows Default (scrcpy Only)")).size(11.2))
                                        .on_hover_text(txt.pick(
                                            "Windows genel sesine (SteelSeries Sonar vb.) dokunmadan SADECE scrcpy.exe'yi Windows varsayılanına döndürür.",
                                            "Routes ONLY scrcpy.exe back to Windows default without touching system audio (SteelSeries Sonar, etc.).",
                                        ))
                                        .clicked()
                                    {
                                        p.audio_output_on_launch = format!(
                                            "\"{}\" /SetAppDefault DefaultRenderDevice all scrcpy.exe",
                                            svv_path_local.trim().trim_matches('"')
                                        );
                                        p.audio_output_on_exit.clear();
                                        changed = true;
                                    }
                                    if ui
                                        .button(egui::RichText::new(txt.pick("↺ Temizle", "↺ Clear")).size(11.2))
                                        .on_hover_text(txt.pick(
                                            "Bu profilin ses komutlarını temizler.",
                                            "Clears this profile's audio commands.",
                                        ))
                                        .clicked()
                                    {
                                        p.audio_output_on_launch.clear();
                                        p.audio_output_on_exit.clear();
                                        changed = true;
                                    }
                                });
                                if !audio_outputs_local.is_empty() {
                                    ui.add_space(6.0);
                                    egui::ScrollArea::vertical()
                                        .id_salt("svv_devices_scroll")
                                        .max_height(150.0)
                                        .show(ui, |ui| {
                                            for (label, target_id) in &audio_outputs_local {
                                                let cmd_global = format!(
                                                    "\"{}\" /SetDefault \"{}\" all",
                                                    svv_path_local.trim().trim_matches('"'),
                                                    target_id
                                                );
                                                let cmd_app_only = format!(
                                                    "\"{}\" /SetAppDefault \"{}\" all scrcpy.exe",
                                                    svv_path_local.trim().trim_matches('"'),
                                                    target_id
                                                );
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Label::new(egui::RichText::new(label).size(11.8)).truncate())
                                                        .on_hover_text(format!("{}\nID: {}", label, target_id));
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        if ui
                                                            .button(egui::RichText::new(txt.pick("Kapanış", "Exit")).size(10.8))
                                                            .on_hover_text(txt.pick(
                                                                "scrcpy kapanınca Windows varsayılan ses çıkışını bu cihaza döndürür.",
                                                                "Restores Windows default audio to this device on exit.",
                                                            ))
                                                            .clicked()
                                                        {
                                                            p.audio_output_on_exit = cmd_global.clone();
                                                            changed = true;
                                                        }
                                                        if ui
                                                            .button(egui::RichText::new(txt.pick("Açılış", "Launch")).size(10.8))
                                                            .on_hover_text(txt.pick(
                                                                "scrcpy açılırken Windows varsayılan ses çıkışını bu cihaz yapar.",
                                                                "Switches Windows default audio to this device on launch.",
                                                            ))
                                                            .clicked()
                                                        {
                                                            p.audio_output_on_launch = cmd_global;
                                                            changed = true;
                                                        }
                                                        if ui
                                                            .button(egui::RichText::new(txt.pick("Sadece scrcpy", "scrcpy Only")).size(10.8))
                                                            .on_hover_text(txt.pick(
                                                                "Sadece scrcpy.exe sesini bu cihaza gönderir; scrcpy kapanınca otomatik DefaultRenderDevice (Windows varsayılanı) yapar.",
                                                                "Routes only scrcpy.exe audio here and automatically resets to DefaultRenderDevice on exit.",
                                                            ))
                                                            .clicked()
                                                        {
                                                            p.audio_output_on_launch = cmd_app_only;
                                                            p.audio_output_on_exit = format!(
                                                                "\"{}\" /SetAppDefault DefaultRenderDevice all scrcpy.exe",
                                                                svv_path_local.trim().trim_matches('"')
                                                            );
                                                            changed = true;
                                                        }
                                                    });
                                                });
                                            }
                                        });
                                }
                            }
                        });
                    });
                }
            }

            ui.add_space(10.0);

            // Always-visible Extra Args + Command Preview card
            let bottom_w = ui.available_width();
            card_frame(ui).show(ui, |ui| {
                ui.set_max_width((bottom_w - 28.0).max(200.0));
                ui.horizontal(|ui| {
                    let lbl_txt = if p.kind == ProfileKind::CustomCommand {
                        txt.pick("Özel Komut", "Custom Command")
                    } else {
                        txt.pick("Ek Argümanlar", "Extra Args")
                    };
                    ui.label(egui::RichText::new(lbl_txt).size(12.5).color(muted_color(ui)));
                    let ea_w = (ui.available_width() - 6.0).max(120.0);
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut p.extra_args)
                                .margin(egui::Margin::symmetric(8.0, 5.0))
                                .desired_width(ea_w),
                        )
                        .on_hover_text(txt.pick("Doğrudan scrcpy.exe'ye iletilen ek ham argümanlar.", "Additional raw flags passed straight to scrcpy.exe."))
                        .changed();
                });
                ui.add_space(7.0);
                let prev_w = ui.available_width();
                ui.allocate_ui_with_layout(
                    egui::vec2(prev_w, 30.0),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.add_space(4.0);
                        if icon_button(ui, IconKind::Copy, txt.btn_copy_cmd(), txt.tip_copy_cmd(), false, true).clicked() {
                            copy_clicked = true;
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(txt.section_preview()).size(12.5).strong());
                        });
                    },
                );
                let preview = if p.kind == ProfileKind::CustomCommand {
                    p.extra_args.clone()
                } else {
                    let args = build_scrcpy_args(p, &base_dir_clone);
                    format!("scrcpy.exe {}", args.join(" "))
                };
                preview_to_copy = preview.clone();
                let mut prev_mut = preview;
                ui.add(
                    egui::TextEdit::multiline(&mut prev_mut)
                        .font(egui::TextStyle::Monospace)
                        .margin(egui::Margin::symmetric(10.0, 7.0))
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                )
                .on_hover_text(txt.pick("Başlatma sırasında çalıştırılacak tam komut.", "Exact command line executed on launch."));
            });
            }); // end editor_body_scroll

            if let Some((ip, port)) = connect_target {
                app.start_adb_connect(ctx, ip, port);
            }
            if open_apps_for_start_app {
                app.tab = crate::app::ActiveTab::Apps;
                app.refresh_adb_devices(ctx);
                app.set_ok(txt.pick(
                    "Listede bir uygulamaya sağ tıklayıp 'scrcpy Açılış Uygulaması Yap' seçin.",
                    "Right-click any app in the list and choose 'Set as scrcpy Start App'.",
                ));
            }
            if let Some(port) = scan_port {
                app.start_net_scan(ctx, port);
            }
            if refresh_monitors {
                app.monitors = haytool_scrcpy_core::runner::list_monitors();
                app.set_ok(format!("{} monitör algılandı.", app.monitors.len()));
            }
            if refresh_native_audio {
                match haytool_scrcpy_core::audio::list_playback_devices() {
                    Ok(devs) => {
                        app.set_ok(format!("{} ses çıkış cihazı bulundu.", devs.len()));
                        app.native_audio_devices = devs;
                    }
                    Err(e) => app.set_err(e),
                }
            }
            if pick_svv {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("SoundVolumeView (*.exe)", &["exe"])
                    .pick_file()
                {
                    svv_path_local = path.to_string_lossy().to_string();
                }
            }
            if scan_audio {
                match haytool_scrcpy_core::runner::list_audio_outputs_svv(&svv_path_local) {
                    Ok(devs) => {
                        app.set_ok(format!("{} ses çıkış cihazı bulundu.", devs.len()));
                        audio_outputs_local = devs;
                    }
                    Err(e) => app.set_err(e),
                }
            }
            app.svv_path = svv_path_local;
            app.audio_outputs = audio_outputs_local;
            if pick_icon {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Icon (*.ico)", &["ico"])
                    .pick_file()
                {
                    let rel = path
                        .strip_prefix(&base_dir_clone)
                        .map(|r| r.to_string_lossy().replace('\\', "/"))
                        .unwrap_or_else(|_| path.to_string_lossy().to_string());
                    app.cfg.profiles[app.selected].icon_path = rel;
                    changed = true;
                }
            }
            if copy_clicked {
                ctx.copy_text(preview_to_copy);
                app.set_ok(txt.status_copied());
            }
            if make_default {
                for (idx, pr) in app.cfg.profiles.iter_mut().enumerate() {
                    pr.is_default = idx == app.selected;
                }
            }
            if changed {
                app.dirty = true;
            }
        });

    if app.confirm_delete {
        let profile_name = app
            .cfg
            .profiles
            .get(app.selected)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        egui::Window::new(txt.confirm_delete_title())
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(format!("'{}'?", profile_name));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(txt.confirm_delete_btn())
                                .color(ui.visuals().error_fg_color)
                                .strong(),
                        )
                        .clicked()
                    {
                        app.delete_selected();
                        app.confirm_delete = false;
                    }
                    if ui.button(txt.cancel_btn()).clicked() {
                        app.confirm_delete = false;
                    }
                });
            });
    }
}
