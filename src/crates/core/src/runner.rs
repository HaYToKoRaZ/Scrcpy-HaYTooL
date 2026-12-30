use crate::config::{AppConfig, Profile, ProfileKind};
use chrono::Local;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[cfg(windows)]
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

pub fn scrcpy_dir_path(cfg: &AppConfig, base_dir: &Path) -> PathBuf {
    let p = PathBuf::from(&cfg.scrcpy_dir);
    if p.is_absolute() {
        p
    } else {
        base_dir.join(p)
    }
}

pub fn scrcpy_exe_path(cfg: &AppConfig, base_dir: &Path) -> PathBuf {
    scrcpy_dir_path(cfg, base_dir).join("scrcpy.exe")
}

pub fn adb_exe_path(cfg: &AppConfig, base_dir: &Path) -> PathBuf {
    scrcpy_dir_path(cfg, base_dir).join("adb.exe")
}

pub fn split_args_safe(raw: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quote_char = '"';
    for c in raw.chars() {
        if in_quotes {
            if c == quote_char {
                in_quotes = false;
            } else {
                current.push(c);
            }
        } else if c == '"' || c == '\'' {
            in_quotes = true;
            quote_char = c;
        } else if c.is_whitespace() {
            if !current.is_empty() {
                args.push(std::mem::take(&mut current));
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

fn push_kv(args: &mut Vec<String>, flag: &str, val: &str) {
    let v = val.trim();
    if !v.is_empty() {
        args.push(format!("{}={}", flag, v));
    }
}

pub fn build_scrcpy_args(profile: &Profile, base_dir: &Path) -> Vec<String> {
    let mut args = Vec::new();

    match profile.kind {
        ProfileKind::Usb => args.push("-d".to_string()),
        ProfileKind::TcpIp => {
            let ip = profile.ip.trim();
            if !ip.is_empty() {
                let target = if ip.contains(':') || profile.port == 0 {
                    ip.to_string()
                } else {
                    format!("{}:{}", ip, profile.port)
                };
                args.push(format!("--tcpip={}", target));
            }
        }
        ProfileKind::Serial => {
            let s = profile.serial.trim();
            if !s.is_empty() {
                args.push("-s".to_string());
                args.push(s.to_string());
            }
        }
        ProfileKind::CustomCommand | ProfileKind::AdbReset | ProfileKind::OpenSettings => {
            return split_args_safe(&profile.extra_args);
        }
    }

    // Video & Display
    if profile.no_video {
        args.push("--no-video".to_string());
    } else {
        if !profile.video_bit_rate.trim().is_empty() {
            args.push("-b".to_string());
            args.push(profile.video_bit_rate.trim().to_string());
        }
        push_kv(&mut args, "--max-size", &profile.max_size);
        push_kv(&mut args, "--max-fps", &profile.max_fps);
        push_kv(&mut args, "--video-codec", &profile.video_codec);
        push_kv(
            &mut args,
            "--video-codec-options",
            &profile.video_codec_options,
        );
        push_kv(&mut args, "--video-encoder", &profile.video_encoder);
        push_kv(&mut args, "--video-source", &profile.video_source);
        push_kv(&mut args, "--video-buffer", &profile.video_buffer);
        push_kv(&mut args, "--display-id", &profile.display_id);
        push_kv(&mut args, "--new-display", &profile.new_display);
        push_kv(&mut args, "--capture-orientation", &profile.orientation);
        push_kv(&mut args, "--angle", &profile.angle);
        push_kv(&mut args, "--crop", &profile.crop);
        push_kv(&mut args, "--render-driver", &profile.render_driver);
        if profile.no_video_playback {
            args.push("--no-video-playback".to_string());
        }
        if profile.no_mipmaps {
            args.push("--no-mipmaps".to_string());
        }
        if profile.print_fps {
            args.push("--print-fps".to_string());
        }

        // Camera (when video_source == "camera" or any camera field set)
        push_kv(&mut args, "--camera-id", &profile.camera_id);
        push_kv(&mut args, "--camera-facing", &profile.camera_facing);
        push_kv(&mut args, "--camera-size", &profile.camera_size);
        push_kv(&mut args, "--camera-fps", &profile.camera_fps);
    }

    // Audio
    if profile.no_audio {
        args.push("--no-audio".to_string());
    } else {
        if profile.require_audio {
            args.push("--require-audio".to_string());
        }
        push_kv(&mut args, "--audio-bit-rate", &profile.audio_bit_rate);
        push_kv(&mut args, "--audio-source", &profile.audio_source);
        push_kv(&mut args, "--audio-codec", &profile.audio_codec);
        push_kv(&mut args, "--audio-encoder", &profile.audio_encoder);
        push_kv(&mut args, "--audio-buffer", &profile.audio_buffer);
        push_kv(
            &mut args,
            "--audio-output-buffer",
            &profile.audio_output_buffer,
        );
        if profile.audio_dup {
            args.push("--audio-dup".to_string());
        }
    }

    // Input & Control
    if profile.otg {
        args.push("--otg".to_string());
    }
    if profile.no_control {
        args.push("--no-control".to_string());
    }
    push_kv(&mut args, "--keyboard", &profile.keyboard_mode);
    push_kv(&mut args, "--mouse", &profile.mouse_mode);
    push_kv(&mut args, "--gamepad", &profile.gamepad_mode);
    push_kv(&mut args, "--mouse-bind", &profile.mouse_bind);
    push_kv(&mut args, "--shortcut-mod", &profile.shortcut_mod);
    if profile.raw_key_events {
        args.push("--raw-key-events".to_string());
    }
    if profile.prefer_text {
        args.push("--prefer-text".to_string());
    }
    if profile.no_key_repeat {
        args.push("--no-key-repeat".to_string());
    }
    if profile.forward_all_clicks {
        args.push("--forward-all-clicks".to_string());
    }
    if profile.legacy_paste {
        args.push("--legacy-paste".to_string());
    }
    if profile.no_clipboard_autosync {
        args.push("--no-clipboard-autosync".to_string());
    }
    if profile.show_touches {
        args.push("--show-touches".to_string());
    }

    // Window & Power
    if profile.always_on_top {
        args.push("--always-on-top".to_string());
    }
    if profile.fullscreen {
        args.push("--fullscreen".to_string());
    }
    if profile.borderless {
        args.push("--window-borderless".to_string());
    }
    if profile.no_window {
        args.push("--no-window".to_string());
    }
    push_kv(&mut args, "--window-x", &profile.window_x);
    push_kv(&mut args, "--window-y", &profile.window_y);
    push_kv(&mut args, "--window-width", &profile.window_width);
    push_kv(&mut args, "--window-height", &profile.window_height);
    if profile.turn_screen_off {
        args.push("--turn-screen-off".to_string());
    }
    if profile.stay_awake {
        args.push("--stay-awake".to_string());
    }
    if profile.disable_screensaver {
        args.push("--disable-screensaver".to_string());
    }
    if profile.power_off_on_close {
        args.push("--power-off-on-close".to_string());
    }
    if profile.no_power_on {
        args.push("--no-power-on".to_string());
    }
    if profile.kill_adb_on_close {
        args.push("--kill-adb-on-close".to_string());
    }
    push_kv(&mut args, "--start-app", &profile.start_app);

    // Files & Recording
    push_kv(&mut args, "--push-target", &profile.push_target);
    push_kv(&mut args, "--window-title", &profile.window_title);
    push_kv(&mut args, "--time-limit", &profile.time_limit);
    push_kv(&mut args, "--pause-on-exit", &profile.pause_on_exit);
    if profile.record_wav_pattern {
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        let rec_path = base_dir.join(format!("ses_kaydi_{}.wav", stamp));
        args.push("-r".to_string());
        args.push(rec_path.to_string_lossy().to_string());
        args.push("--record-format=wav".to_string());
    } else if !profile.record_file.trim().is_empty() {
        args.push("-r".to_string());
        args.push(profile.record_file.trim().to_string());
        push_kv(&mut args, "--record-format", &profile.record_format);
    }

    if !profile.extra_args.trim().is_empty() {
        args.extend(split_args_safe(&profile.extra_args));
    }

    args
}

/// Stops all running `scrcpy.exe` instances cleanly without showing a console window.
pub fn stop_scrcpy() -> Result<String, String> {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("taskkill");
        cmd.args(["/IM", "scrcpy.exe", "/F"]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        let out = cmd
            .output()
            .map_err(|e| format!("scrcpy durdurulamadı: {}", e))?;
        if out.status.success() {
            Ok("Çalışan scrcpy penceresi durduruldu.".to_string())
        } else {
            Ok("Çalışan scrcpy bulunamadı.".to_string())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("pkill").arg("scrcpy").output();
        Ok("Çalışan scrcpy durduruldu.".to_string())
    }
}

pub fn run_adb_reset(cfg: &AppConfig, base_dir: &Path) -> Result<String, String> {
    let adb = adb_exe_path(cfg, base_dir);
    if !adb.exists() {
        return Err(format!("adb.exe bulunamadı: {}", adb.display()));
    }

    let mut c1 = Command::new(&adb);
    c1.arg("disconnect");
    #[cfg(windows)]
    c1.creation_flags(CREATE_NO_WINDOW);
    let _ = c1.output();

    let mut c2 = Command::new(&adb);
    c2.arg("kill-server");
    #[cfg(windows)]
    c2.creation_flags(CREATE_NO_WINDOW);
    let out = c2
        .output()
        .map_err(|e| format!("adb kill-server hatası: {}", e))?;

    if out.status.success() {
        Ok("ADB bağlantıları kesildi ve sunucu durduruldu.".to_string())
    } else {
        Ok("ADB sunucusu sıfırlandı.".to_string())
    }
}

/// Runs an external automation hook command safely without shell string concatenation.
pub fn run_hook_command(raw: &str, base_dir: &Path) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let parts = split_args_safe(trimmed);
    let Some((program, rest)) = parts.split_first() else {
        return Ok(());
    };
    let mut cmd = Command::new(program);
    cmd.args(rest).current_dir(base_dir);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.status()
        .map_err(|e| format!("Otomasyon komutu çalıştırılamadı ({}): {}", program, e))?;
    Ok(())
}

/// Finds `SoundVolumeView.exe` from any profile's audio command so profiles with default audio
/// can also reset a live `scrcpy.exe` PID back to `DefaultRenderDevice`.
fn find_svv_exe_in_config(cfg: &AppConfig) -> Option<String> {
    for p in &cfg.profiles {
        for raw in [&p.audio_output_on_launch, &p.audio_output_on_exit] {
            if let Some((prog, _)) = split_args_safe(raw).split_first() {
                if prog.to_ascii_lowercase().ends_with("soundvolumeview.exe")
                    && Path::new(prog).exists()
                {
                    return Some(prog.clone());
                }
            }
        }
    }
    None
}

fn has_hooks(cfg: &AppConfig, profile: &Profile) -> bool {
    !profile.pre_launch_cmd.trim().is_empty()
        || !profile.post_exit_cmd.trim().is_empty()
        || !profile.audio_device_id.trim().is_empty()
        || !profile.audio_output_on_launch.trim().is_empty()
        || !profile.audio_output_on_exit.trim().is_empty()
        || find_svv_exe_in_config(cfg).is_some()
}

/// Non-blocking launcher for GUI callers: runs pre/post monitor & audio hooks on a background thread
/// so the Settings window never freezes while waiting for scrcpy to exit.
pub fn launch_profile_bg(cfg: &AppConfig, profile: &Profile, base_dir: &Path) -> Result<(), String> {
    if !has_hooks(cfg, profile) {
        return launch_profile(cfg, profile, base_dir);
    }
    let cfg_c = cfg.clone();
    let prof_c = profile.clone();
    let base_c = base_dir.to_path_buf();
    std::thread::spawn(move || {
        let _ = launch_profile(&cfg_c, &prof_c, &base_c);
    });
    Ok(())
}

pub fn launch_profile(cfg: &AppConfig, profile: &Profile, base_dir: &Path) -> Result<(), String> {
    match profile.kind {
        ProfileKind::AdbReset => {
            let _ = run_adb_reset(cfg, base_dir)?;
            Ok(())
        }
        ProfileKind::OpenSettings => {
            let settings_exe = base_dir.join("Scrcpy-HaYTooL-Settings.exe");
            if !settings_exe.exists() {
                return Err(format!("Scrcpy-HaYTooL-Settings.exe bulunamadı: {}", settings_exe.display()));
            }
            Command::new(&settings_exe)
                .current_dir(base_dir)
                .spawn()
                .map_err(|e| format!("Scrcpy-HaYTooL-Settings.exe başlatılamadı: {}", e))?;
            Ok(())
        }
        ProfileKind::CustomCommand => {
            let parts = split_args_safe(&profile.extra_args);
            let Some((program, rest)) = parts.split_first() else {
                return Err("Özel komut boş.".to_string());
            };
            let mut cmd = Command::new(program);
            cmd.args(rest).current_dir(base_dir);
            #[cfg(windows)]
            cmd.creation_flags(CREATE_NO_WINDOW);
            cmd.stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("Özel komut başlatılamadı ({}): {}", program, e))?;
            Ok(())
        }
        ProfileKind::Usb | ProfileKind::TcpIp | ProfileKind::Serial => {
            let scrcpy = scrcpy_exe_path(cfg, base_dir);
            if !scrcpy.exists() {
                return Err(format!("scrcpy.exe bulunamadı: {}", scrcpy.display()));
            }

            // Pre-launch automation:
            // 1) Enable monitor FIRST and wait `pre_launch_delay_ms` so HDMI audio endpoint wakes up!
            // 2) THEN switch global default audio output (/SetDefault) + brief 250ms settle before scrcpy spawns.
            let audio_is_per_app = profile
                .audio_output_on_launch
                .to_ascii_lowercase()
                .contains("/setappdefault");
            let _ = run_hook_command(&profile.pre_launch_cmd, base_dir);
            if !profile.pre_launch_cmd.trim().is_empty() && profile.pre_launch_delay_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(
                    profile.pre_launch_delay_ms as u64,
                ));
            }
            if !audio_is_per_app && !profile.audio_output_on_launch.trim().is_empty() {
                let _ = run_hook_command(&profile.audio_output_on_launch, base_dir);
                std::thread::sleep(std::time::Duration::from_millis(250));
            }

            // If this profile has NO custom audio device, clear any stale persisted Windows
            // routing for this scrcpy.exe so it cleanly uses Windows default audio.
            let scrcpy_suffix = scrcpy
                .to_string_lossy()
                .replace('/', "\\");
            let suffix_key = scrcpy_suffix
                .split('\\')
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\\");
            if profile.audio_device_id.trim().is_empty() && !audio_is_per_app {
                crate::audio::clear_persisted_app_audio_for_exe(&suffix_key);
            }

            let args = build_scrcpy_args(profile, base_dir);
            let mut cmd = Command::new(&scrcpy);
            cmd.args(&args).current_dir(scrcpy_dir_path(cfg, base_dir));
            if profile.show_console {
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NEW_CONSOLE);
            } else {
                cmd.stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            let mut child = cmd
                .spawn()
                .map_err(|e| format!("scrcpy.exe başlatılamadı: {}", e))?;
            let pid = child.id();

            // Run per-app audio routing IMMEDIATELY (0ms, BEFORE apply_window_aumid_for_child
            // waits for the window and BEFORE SDL2 opens its audio device!).
            let svv_reset_cmd = if !audio_is_per_app
                && profile.audio_device_id.trim().is_empty()
                && profile.audio_output_on_launch.trim().is_empty()
            {
                find_svv_exe_in_config(cfg).map(|svv_exe| {
                    format!("\"{}\" /SetAppDefault DefaultRenderDevice all {}", svv_exe, pid)
                })
            } else {
                None
            };
            if audio_is_per_app {
                let _ = run_hook_command(&profile.audio_output_on_launch, base_dir);
            } else if let Some(ref reset_cmd) = svv_reset_cmd {
                let _ = run_hook_command(reset_cmd, base_dir);
            }

            #[cfg(windows)]
            crate::jumplist::apply_window_aumid_for_child(
                &mut child,
                &cfg.app_user_model_id,
                base_dir,
            );

            // Native zero-dependency per-app audio routing (no external exe needed!)
            if !profile.audio_device_id.trim().is_empty() {
                let dev_id = profile.audio_device_id.clone();
                if let Err(e) = crate::audio::set_app_default_audio_endpoint(pid, &dev_id) {
                    let _ = std::fs::write(base_dir.join("audio_debug.log"), format!("{}\n", e));
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
                if let Err(e) = crate::audio::set_app_default_audio_endpoint(pid, &dev_id) {
                    let _ = std::fs::write(base_dir.join("audio_debug.log"), format!("{}\n", e));
                }
            }

            // Re-apply once after window appears (covers slower Wi-Fi audio session creation)
            if audio_is_per_app {
                let _ = run_hook_command(&profile.audio_output_on_launch, base_dir);
            } else if let Some(ref reset_cmd) = svv_reset_cmd {
                let _ = run_hook_command(reset_cmd, base_dir);
            }

            // Post-exit automation: keep tiny launcher alive at 0 CPU until scrcpy exits, then restore
            if !profile.post_exit_cmd.trim().is_empty()
                || !profile.audio_output_on_exit.trim().is_empty()
                || !profile.audio_device_id.trim().is_empty()
                || audio_is_per_app
            {
                let _ = child.wait();
                if audio_is_per_app && profile.audio_output_on_exit.trim().is_empty() {
                    // Derive SoundVolumeView.exe path directly from audio_output_on_launch and
                    // reset scrcpy.exe to DefaultRenderDevice in real time so audiosrv updates its cache!
                    if let Some((svv_exe, _)) = split_args_safe(&profile.audio_output_on_launch).split_first() {
                        let reset_cmd = format!(
                            "\"{}\" /SetAppDefault DefaultRenderDevice all scrcpy.exe",
                            svv_exe
                        );
                        let _ = run_hook_command(&reset_cmd, base_dir);
                    }
                }
                if !profile.audio_device_id.trim().is_empty() || audio_is_per_app {
                    crate::audio::clear_persisted_app_audio_for_exe(&suffix_key);
                }
                let _ = run_hook_command(&profile.post_exit_cmd, base_dir);
                let _ = run_hook_command(&profile.audio_output_on_exit, base_dir);
            }
            Ok(())
        }
    }
}

pub fn get_scrcpy_version(cfg: &AppConfig, base_dir: &Path) -> String {
    let scrcpy = scrcpy_exe_path(cfg, base_dir);
    if !scrcpy.exists() {
        return "Bulunamadı".to_string();
    }
    let mut cmd = Command::new(&scrcpy);
    cmd.arg("--version");
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(out) => {
            let txt = String::from_utf8_lossy(&out.stdout);
            txt.lines()
                .next()
                .unwrap_or("Bilinmiyor")
                .trim()
                .to_string()
        }
        Err(_) => "Okunamadı".to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub index: usize,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_primary: bool,
}

impl MonitorInfo {
    pub fn label(&self, tr: bool) -> String {
        let pos = if self.is_primary {
            if tr { "Ana" } else { "Primary" }
        } else if self.y < 0 {
            if tr { "Üstte" } else { "Top" }
        } else if self.y > 0 {
            if tr { "Altta" } else { "Bottom" }
        } else if self.x < 0 {
            if tr { "Solda" } else { "Left" }
        } else {
            if tr { "Sağda" } else { "Right" }
        };
        format!(
            "Monitör {} ({}×{}, {})",
            self.index, self.width, self.height, pos
        )
    }
}

#[cfg(windows)]
pub fn list_monitors() -> Vec<MonitorInfo> {
    use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };

    unsafe extern "system" fn cb(
        hmon: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let vec = &mut *(data.0 as *mut Vec<MonitorInfo>);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut info).as_bool() {
            let r = info.rcMonitor;
            vec.push(MonitorInfo {
                index: vec.len() + 1,
                x: r.left,
                y: r.top,
                width: r.right - r.left,
                height: r.bottom - r.top,
                is_primary: (info.dwFlags & 1) != 0,
            });
        }
        BOOL(1)
    }

    let mut out: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(cb),
            LPARAM(&mut out as *mut _ as isize),
        );
    }
    out
}

#[cfg(not(windows))]
pub fn list_monitors() -> Vec<MonitorInfo> {
    Vec::new()
}

/// Quote-aware CSV line splitter so fields like `"0.00 dB, 0.00 dB"` do not shift columns.
pub fn split_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                fields.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    fields.push(cur);
    fields
}

/// Discovers Windows playback (output) devices using NirSoft SoundVolumeView.exe (`/scomma`).
/// Works regardless of Windows display language (TR/EN/etc.) by matching `\Device\...\Render`
/// in the language-independent Command-Line Friendly ID column.
/// Returns `(display_label, command_target_id)` pairs.
pub fn list_audio_outputs_svv(svv_path: &str) -> Result<Vec<(String, String)>, String> {
    let exe = PathBuf::from(svv_path.trim().trim_matches('"'));
    if !exe.exists() {
        return Err(format!("SoundVolumeView.exe bulunamadı: {}", exe.display()));
    }
    let tmp = std::env::temp_dir().join("haytool_svv_devices.csv");
    let mut cmd = Command::new(&exe);
    cmd.args(["/scomma", &tmp.to_string_lossy()]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let status = cmd
        .status()
        .map_err(|e| format!("SoundVolumeView.exe çalıştırılamadı: {}", e))?;
    if !status.success() || !tmp.exists() {
        return Err("SoundVolumeView.exe cihaz listesini dışa aktaramadı.".to_string());
    }
    let raw = std::fs::read(&tmp).unwrap_or_default();
    let _ = std::fs::remove_file(&tmp);
    let text = String::from_utf8_lossy(&raw);
    let mut devices: Vec<(String, String)> = Vec::new();
    for line in text.lines().skip(1) {
        let cols = split_csv_line(line);
        if cols.len() >= 19 {
            let name = cols[0].trim();
            let device_name = cols[3].trim();
            let friendly_id = cols[18].trim();
            let is_render_device =
                friendly_id.contains("\\Device\\") && friendly_id.ends_with("\\Render");
            if is_render_device && !devices.iter().any(|(_, id)| id == friendly_id) {
                let label = if device_name.is_empty() {
                    name.to_string()
                } else {
                    format!("{} — {}", name, device_name)
                };
                devices.push((label, friendly_id.to_string()));
            }
        }
    }
    Ok(devices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_default_usb_args() {
        let cfg = AppConfig::default();
        let p = cfg.default_profile().unwrap();
        let args = build_scrcpy_args(p, Path::new("D:\\test"));
        assert!(args.contains(&"-d".to_string()));
        assert!(args.contains(&"-b".to_string()));
        assert!(args.contains(&"40M".to_string()));
        assert!(args.contains(&"--audio-bit-rate=192K".to_string()));
        assert!(args.contains(&"--turn-screen-off".to_string()));
        assert!(args.contains(&"--power-off-on-close".to_string()));
        assert!(args.contains(&"--window-title=Note_10_Pro_Max-USB".to_string()));
    }

    #[test]
    fn builds_tcpip_args() {
        let cfg = AppConfig::default();
        let p = cfg.find_profile("note10-wifi").unwrap();
        let args = build_scrcpy_args(p, Path::new("D:\\test"));
        assert!(args.contains(&"--tcpip=192.168.1.3:8899".to_string()));
    }

    #[test]
    fn splits_quoted_extra_args() {
        let parts = split_args_safe("--max-size=1024 --window-title=\"Benim Telefon\"");
        assert_eq!(
            parts,
            vec!["--max-size=1024", "--window-title=Benim Telefon"]
        );
    }

    #[test]
    fn parses_quoted_svv_csv_line() {
        let line = r#"ASUS VP249,Cihaz,İşle,NVIDIA High Definition Audio,,,,Etkin,Hayır,0.00 dB,100.0%,-96.00 dB,0.00 dB,1.50 dB,2,"0.00 dB, 0.00 dB","100.0%, 100.0%",{0.0.0.00000000}.{6bb8ee5c},NVIDIA High Definition Audio\Device\ASUS VP249\Render,,,,HKEY,0x3,"2 Channel, 16 bit, 48000 Hz""#;
        let cols = split_csv_line(line);
        assert_eq!(cols[0], "ASUS VP249");
        assert_eq!(cols[3], "NVIDIA High Definition Audio");
        assert_eq!(
            cols[18],
            r"NVIDIA High Definition Audio\Device\ASUS VP249\Render"
        );
    }

    #[test]
    fn splits_quoted_hook_command() {
        let parts = split_args_safe(
            r#""D:\Program Files\multimonitortool-x64\MultiMonitorTool.exe" /LoadConfig "D:\Program Files\multimonitortool-x64\2monitorust.cfg""#,
        );
        assert_eq!(
            parts,
            vec![
                r"D:\Program Files\multimonitortool-x64\MultiMonitorTool.exe",
                "/LoadConfig",
                r"D:\Program Files\multimonitortool-x64\2monitorust.cfg",
            ]
        );
    }

    #[test]
    fn builds_extended_scrcpy_options() {
        let mut p = Profile::default();
        p.max_size = "1280".to_string();
        p.max_fps = "60".to_string();
        p.video_codec = "h265".to_string();
        p.camera_facing = "back".to_string();
        p.always_on_top = true;
        p.fullscreen = true;
        p.no_audio = true;
        p.print_fps = true;
        p.start_app = "com.example.app".to_string();
        let args = build_scrcpy_args(&p, Path::new("D:\\test"));
        assert!(args.contains(&"--max-size=1280".to_string()));
        assert!(args.contains(&"--max-fps=60".to_string()));
        assert!(args.contains(&"--video-codec=h265".to_string()));
        assert!(args.contains(&"--camera-facing=back".to_string()));
        assert!(args.contains(&"--always-on-top".to_string()));
        assert!(args.contains(&"--fullscreen".to_string()));
        assert!(args.contains(&"--no-audio".to_string()));
        assert!(args.contains(&"--print-fps".to_string()));
        assert!(args.contains(&"--start-app=com.example.app".to_string()));
    }
}
