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
            #[cfg(windows)]
            crate::jumplist::apply_window_aumid_for_child(
                &mut child,
                &cfg.app_user_model_id,
                base_dir,
            );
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
