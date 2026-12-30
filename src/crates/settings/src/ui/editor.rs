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
    let ch = ui
        .add(
            egui::TextEdit::singleline(val)
                .margin(egui::Margin::symmetric(8.0, 5.0))
                .desired_width(f32::INFINITY),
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
            let mut scan_port: Option<u16> = None;
            let mut connect_target: Option<(String, u16)> = None;
            let discovered = app.discovered_hosts.clone();
            let is_busy = app.busy;

            let p = &mut app.cfg.profiles[app.selected];

            // Profile hero header bar
            ui.horizontal(|ui| {
                let (ico_rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                draw_device_icon(ui.painter(), ico_rect, &p.icon_path);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&p.name).size(17.5).strong());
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

            // Modern segmented sub-tab bar
            ui.horizontal(|ui| {
                pill_track_frame(ui).show(ui, |ui| {
                    ui.horizontal(|ui| {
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
                        }
                    });
                });
            });

            ui.add_space(10.0);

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
                                    } else {
                                        changed |= row_text(ui, txt.pick("Başlangıç Uyg.", "Start App"), &mut p.start_app, txt.pick("--start-app: Bağlanınca otomatik açılacak Android paket adı.", "--start-app: Android package to launch on connect."));
                                    }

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
                    ui.columns(2, |cols| {
                        card_frame(&cols[0]).show(&mut cols[0], |ui| {
                            ui.label(egui::RichText::new(txt.pick("Video ve Ekran", "Video & Display")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("vc_vid")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(115.0)
                                .show(ui, |ui| {
                                    changed |= preset_text_row(ui, "vb_pre", txt.pick("Video Bitrate (-b)", "Video Bitrate (-b)"), &mut p.video_bit_rate, &["4M", "8M", "12M", "16M", "20M", "30M", "40M", "60M"], def_lbl, txt.pick("-b: Video akış hızı. Listeden seçebilir veya elle yazabilirsiniz.", "-b: Video bitrate. Pick a preset or type manually."));
                                    changed |= preset_text_row(ui, "ms_pre", "Max Size", &mut p.max_size, &["720", "1024", "1280", "1600", "1920", "2560"], def_lbl, txt.pick("--max-size: Görüntü uzun kenar çözünürlük sınırı.", "--max-size: Maximum video dimension."));
                                    changed |= preset_text_row(ui, "fps_pre", "Max FPS", &mut p.max_fps, &["15", "24", "30", "60", "90", "120"], def_lbl, txt.pick("--max-fps: Saniyedeki maksimum kare hızı.", "--max-fps: Maximum frame rate."));
                                    changed |= combo_row(ui, "vc_c", "Video Codec", &mut p.video_codec, &["h264", "h265", "av1"], def_lbl, txt.pick("--video-codec: Görüntü sıkıştırma formatı.", "--video-codec: Video compression codec."));
                                    changed |= row_text(ui, "Codec Options", &mut p.video_codec_options, txt.pick("--video-codec-options: Kodlayıcıya özel anahtar=değer çiftleri.", "--video-codec-options: Comma-separated key=value encoder options."));
                                    changed |= row_text(ui, "Video Encoder", &mut p.video_encoder, txt.pick("--video-encoder: Kullanılacak özel Android video kodlayıcı adı.", "--video-encoder: Specific Android MediaCodec video encoder."));
                                    changed |= combo_row(ui, "vr_d", "Render Driver", &mut p.render_driver, &["direct3d", "opengl", "opengles2", "software"], def_lbl, txt.pick("--render-driver: PC tarafında SDL çizim motoru.", "--render-driver: SDL renderer driver on PC."));
                                    changed |= row_text(ui, "Display ID", &mut p.display_id, txt.pick("--display-id: Çoklu ekranlı cihazlarda hedef ekran ID.", "--display-id: Target display ID for multi-display devices."));
                                    changed |= row_text(ui, "New Display", &mut p.new_display, txt.pick("--new-display: Sanal ekran oluştur (örn. 1920x1080/240).", "--new-display: Create a virtual display (e.g. 1920x1080/240)."));
                                    changed |= row_text(ui, "Buffer (ms)", &mut p.video_buffer, txt.pick("--video-buffer: Daha akıcı görüntü için gecikme tamponu (ms).", "--video-buffer: Buffering delay in ms for smoother video."));
                                });
                        });

                        card_frame(&cols[1]).show(&mut cols[1], |ui| {
                            ui.label(egui::RichText::new(txt.pick("Yönlendirme ve Kamera", "Orientation & Camera")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("vc_cam")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(115.0)
                                .show(ui, |ui| {
                                    changed |= combo_row(ui, "vsrc_c", txt.pick("Video Kaynağı", "Video Source"), &mut p.video_source, &["display", "camera"], def_lbl, txt.pick("--video-source: Ekran mı yoksa kamera mı aktarılacak.", "--video-source: Forward device display or camera."));
                                    changed |= combo_row(ui, "vori_c", txt.pick("Yakalama Yönü", "Orientation"), &mut p.orientation, &["0", "90", "180", "270", "flip0", "flip90", "flip180", "flip270"], def_lbl, txt.pick("--capture-orientation: Görüntüyü döndürür veya çevirir.", "--capture-orientation: Rotate or flip captured video."));
                                    changed |= row_text(ui, txt.pick("Açı (--angle)", "Angle (--angle)"), &mut p.angle, txt.pick("--angle: Serbest döndürme açısı (derece).", "--angle: Free rotation angle in degrees."));
                                    changed |= row_text(ui, "Crop", &mut p.crop, txt.pick("--crop: Görüntü kırpma alanı (Genişlik:Yükseklik:X:Y).", "--crop: Crop region as width:height:x:y."));
                                    changed |= combo_row(ui, "cfac_c", txt.pick("Kamera Yüzü", "Camera Facing"), &mut p.camera_facing, &["front", "back", "external"], def_lbl, txt.pick("--camera-facing: Ön, arka veya harici kamera.", "--camera-facing: Front, back, or external camera."));
                                    changed |= row_text(ui, "Camera ID", &mut p.camera_id, txt.pick("--camera-id: Kullanılacak özel kamera ID.", "--camera-id: Specific camera ID."));
                                    changed |= row_text(ui, "Camera Size", &mut p.camera_size, txt.pick("--camera-size: Kamera çözünürlüğü (örn. 1920x1080).", "--camera-size: Camera resolution (e.g. 1920x1080)."));
                                    changed |= preset_text_row(ui, "cfps_p", "Camera FPS", &mut p.camera_fps, &["15", "24", "30", "60"], def_lbl, txt.pick("--camera-fps: Kamera kare hızı.", "--camera-fps: Camera frame rate."));
                                });
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                changed |= toggle_chip(ui, &mut p.no_video, "--no-video", txt.pick("Video akışını tamamen kapatır (sadece ses için).", "Disables video forwarding (audio only)."));
                                changed |= toggle_chip(ui, &mut p.no_video_playback, "--no-video-playback", txt.pick("Görüntüyü PC ekranında çizmeden sadece kayıt alır.", "Disables video playback window while recording."));
                                changed |= toggle_chip(ui, &mut p.no_mipmaps, "--no-mipmaps", txt.pick("OpenGL mipmap oluşturmayı kapatır.", "Disables OpenGL mipmap generation."));
                                changed |= toggle_chip(ui, &mut p.print_fps, "--print-fps", txt.pick("Anlık FPS bilgisini konsola yazar.", "Logs live FPS measurements."));
                            });
                        });
                    });
                }
                EditorSubTab::AudioInput => {
                    ui.columns(2, |cols| {
                        card_frame(&cols[0]).show(&mut cols[0], |ui| {
                            ui.label(egui::RichText::new(txt.pick("Ses Ayarları", "Audio Settings")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("ai_aud")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(115.0)
                                .show(ui, |ui| {
                                    changed |= preset_text_row(ui, "ab_pre", txt.pick("Ses Bitrate", "Audio Bitrate"), &mut p.audio_bit_rate, &["64K", "96K", "128K", "192K", "256K", "320K"], def_lbl, txt.pick("--audio-bit-rate: Ses kalitesi. Listeden seçin veya elle yazın.", "--audio-bit-rate: Audio bitrate. Pick preset or type manually."));
                                    changed |= combo_row(ui, "asrc_c", txt.pick("Ses Kaynağı", "Audio Source"), &mut p.audio_source, &["output", "playback", "mic", "mic-unprocessed", "mic-camcorder", "mic-voice-recognition", "mic-voice-communication", "voice-call", "voice-call-uplink", "voice-call-downlink"], def_lbl, txt.pick("--audio-source: Cihazdan hangi ses kaynağının aktarılacağı.", "--audio-source: Device audio source to capture."));
                                    changed |= combo_row(ui, "acod_c", "Audio Codec", &mut p.audio_codec, &["opus", "aac", "flac", "raw"], def_lbl, txt.pick("--audio-codec: Ses sıkıştırma formatı.", "--audio-codec: Audio codec format."));
                                    changed |= row_text(ui, "Audio Encoder", &mut p.audio_encoder, txt.pick("--audio-encoder: Özel Android ses kodlayıcı adı.", "--audio-encoder: Specific Android audio encoder."));
                                    changed |= row_text(ui, "Buffer (ms)", &mut p.audio_buffer, txt.pick("--audio-buffer: Ses gecikme tamponu (ms).", "--audio-buffer: Audio buffering delay in ms."));
                                    changed |= row_text(ui, "Output Buffer", &mut p.audio_output_buffer, txt.pick("--audio-output-buffer: SDL ses çıkış tamponu (ms).", "--audio-output-buffer: SDL audio output buffer size in ms."));
                                });
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                changed |= toggle_chip(ui, &mut p.no_audio, "--no-audio", txt.pick("Ses aktarımını tamamen kapatır.", "Disables audio forwarding."));
                                changed |= toggle_chip(ui, &mut p.require_audio, "--require-audio", txt.pick("Ses başlatılamazsa scrcpy'yi durdurur.", "Fails if audio forwarding cannot start."));
                                changed |= toggle_chip(ui, &mut p.audio_dup, "--audio-dup", txt.pick("Sesi hem telefonda hem PC'de çalmaya devam eder.", "Keeps playing audio on the device too."));
                            });
                        });

                        card_frame(&cols[1]).show(&mut cols[1], |ui| {
                            ui.label(egui::RichText::new(txt.pick("Giriş ve Pano", "Input & Clipboard")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("ai_inp")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(115.0)
                                .show(ui, |ui| {
                                    changed |= combo_row(ui, "kbd_c", txt.pick("Klavye", "Keyboard"), &mut p.keyboard_mode, &["disabled", "sdk", "uhid", "aoa"], def_lbl, txt.pick("--keyboard: Klavye simülasyon modu.", "--keyboard: Keyboard simulation mode."));
                                    changed |= combo_row(ui, "mse_c", txt.pick("Fare", "Mouse"), &mut p.mouse_mode, &["disabled", "sdk", "uhid", "aoa"], def_lbl, txt.pick("--mouse: Fare simülasyon modu.", "--mouse: Mouse simulation mode."));
                                    changed |= combo_row(ui, "gmp_c", "Gamepad", &mut p.gamepad_mode, &["disabled", "uhid", "aoa"], def_lbl, txt.pick("--gamepad: Oyun kolu simülasyon modu.", "--gamepad: Gamepad simulation mode."));
                                    changed |= row_text(ui, "Mouse Bind", &mut p.mouse_bind, txt.pick("--mouse-bind: Sağ/orta/yan tuş kısayol ataması (örn. bhsn:++++).", "--mouse-bind: Mouse button bindings (e.g. bhsn:++++)."));
                                    changed |= combo_row(ui, "smod_c", "Shortcut Mod", &mut p.shortcut_mod, &["lalt", "ralt", "lctrl", "rctrl", "lsuper", "rsuper"], def_lbl, txt.pick("--shortcut-mod: scrcpy kısayol tuşu (MOD).", "--shortcut-mod: Modifier key for scrcpy shortcuts."));
                                });
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                changed |= toggle_chip(ui, &mut p.no_control, "--no-control", txt.pick("Salt okunur mod; fare/klavye cihazı kontrol etmez.", "Read-only mode; disables device control."));
                                changed |= toggle_chip(ui, &mut p.otg, "--otg", txt.pick("USB OTG modunda ekran olmadan klavye/fare gönderir.", "OTG mode: control device via USB HID without mirroring."));
                                changed |= toggle_chip(ui, &mut p.raw_key_events, "--raw-key-events", txt.pick("Metin yerine ham tuş olayları gönderir.", "Send raw key events instead of text events."));
                                changed |= toggle_chip(ui, &mut p.prefer_text, "--prefer-text", txt.pick("Alfanümerik tuşları metin olarak enjekte eder.", "Inject alpha characters as text."));
                                changed |= toggle_chip(ui, &mut p.no_key_repeat, "--no-key-repeat", txt.pick("Basılı tuş tekrarını kapatır.", "Disable repeated key events when held."));
                                changed |= toggle_chip(ui, &mut p.forward_all_clicks, "--forward-all-clicks", txt.pick("Tüm fare tıklamalarını cihaza iletir.", "Forward all mouse clicks directly to device."));
                                changed |= toggle_chip(ui, &mut p.legacy_paste, "--legacy-paste", txt.pick("Yapıştırmada pano metnini tuş vuruşu olarak yazar.", "Inject clipboard text as key events on paste."));
                                changed |= toggle_chip(ui, &mut p.no_clipboard_autosync, "--no-clipboard-autosync", txt.pick("PC-telefon otomatik pano eşitlemesini kapatır.", "Disable automatic clipboard sync."));
                                changed |= toggle_chip(ui, &mut p.show_touches, "--show-touches", txt.pick("Dokunma noktalarını ekranda gösterir.", "Show physical touch indicators on device screen."));
                            });
                        });
                    });
                }
                EditorSubTab::WindowRecord => {
                    ui.columns(2, |cols| {
                        card_frame(&cols[0]).show(&mut cols[0], |ui| {
                            ui.label(egui::RichText::new(txt.pick("Pencere ve Güç", "Window & Power")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("wr_win")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(115.0)
                                .show(ui, |ui| {
                                    changed |= row_text(ui, "Window X", &mut p.window_x, txt.pick("--window-x: Pencerenin başlangıç X konumu (px).", "--window-x: Initial window X coordinate."));
                                    changed |= row_text(ui, "Window Y", &mut p.window_y, txt.pick("--window-y: Pencerenin başlangıç Y konumu (px).", "--window-y: Initial window Y coordinate."));
                                    changed |= row_text(ui, "Width", &mut p.window_width, txt.pick("--window-width: Başlangıç pencere genişliği (px).", "--window-width: Initial window width."));
                                    changed |= row_text(ui, "Height", &mut p.window_height, txt.pick("--window-height: Başlangıç pencere yüksekliği (px).", "--window-height: Initial window height."));
                                    changed |= row_text(ui, txt.pick("Başlangıç Uyg.", "Start App"), &mut p.start_app, txt.pick("--start-app: Bağlanınca otomatik açılacak uygulama paketi.", "--start-app: Android package to start automatically."));
                                });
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

                        card_frame(&cols[1]).show(&mut cols[1], |ui| {
                            ui.label(egui::RichText::new(txt.pick("Kayıt ve Süre", "Recording & Limits")).size(14.0).strong());
                            ui.add_space(8.0);
                            egui::Grid::new("wr_rec")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .min_col_width(115.0)
                                .show(ui, |ui| {
                                    changed |= row_text(ui, txt.pick("Kayıt Dosyası (-r)", "Record File (-r)"), &mut p.record_file, txt.pick("-r: Video/ses kayıt dosya yolu (örn. kayit.mp4).", "-r: Output recording path (e.g. capture.mp4)."));
                                    changed |= combo_row(ui, "rfmt_c", txt.pick("Kayıt Formatı", "Record Format"), &mut p.record_format, &["mp4", "mkv", "m4a", "mka", "opus", "aac", "flac", "wav"], def_lbl, txt.pick("--record-format: Kayıt dosya biçimi.", "--record-format: Recording container format."));
                                    changed |= row_text(ui, txt.pick("Süre Sınırı (sn)", "Time Limit (s)"), &mut p.time_limit, txt.pick("--time-limit: Oturum süresi (saniye).", "--time-limit: Maximum session duration in seconds."));
                                    changed |= combo_row(ui, "poe_c", txt.pick("Çıkışta Bekle", "Pause on Exit"), &mut p.pause_on_exit, &["true", "false", "if-error"], def_lbl, txt.pick("--pause-on-exit: Kapanmadan önce konsolu açık tutma kuralı.", "--pause-on-exit: Pause before exiting."));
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
            }

            ui.add_space(10.0);

            // Always-visible Extra Args + Command Preview card
            card_frame(ui).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(if p.kind == ProfileKind::CustomCommand {
                            txt.pick("Özel Komut", "Custom Command")
                        } else {
                            txt.pick("Ek Argümanlar", "Extra Args")
                        })
                        .size(12.5)
                        .color(muted_color(ui)),
                    );
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut p.extra_args)
                                .margin(egui::Margin::symmetric(8.0, 5.0))
                                .desired_width(f32::INFINITY),
                        )
                        .on_hover_text(txt.pick("Doğrudan scrcpy.exe'ye iletilen ek ham argümanlar.", "Additional raw flags passed straight to scrcpy.exe."))
                        .changed();
                });
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(txt.section_preview()).size(12.5).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, IconKind::Copy, txt.btn_copy_cmd(), txt.tip_copy_cmd(), false, true).clicked() {
                            copy_clicked = true;
                        }
                    });
                });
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

            if let Some((ip, port)) = connect_target {
                app.start_adb_connect(ctx, ip, port);
            }
            if let Some(port) = scan_port {
                app.start_net_scan(ctx, port);
            }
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
