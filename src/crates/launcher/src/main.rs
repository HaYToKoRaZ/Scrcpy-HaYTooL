#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use haytool_scrcpy_core::config::{exe_base_dir, AppConfig};
use haytool_scrcpy_core::runner::{launch_profile, run_adb_reset};
use std::env;
use std::process::Command;

#[cfg(windows)]
fn show_error(msg: &str) {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let title = HSTRING::from("Scrcpy HaYTooL");
    let text = HSTRING::from(msg);
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_error(msg: &str) {
    eprintln!("Hata: {}", msg);
}

fn main() {
    let base_dir = exe_base_dir();
    let cfg = match AppConfig::load_or_create(&base_dir) {
        Ok(c) => c,
        Err(e) => {
            show_error(&e);
            return;
        }
    };

    #[cfg(windows)]
    haytool_scrcpy_core::jumplist::set_app_user_model_id(&cfg.app_user_model_id);

    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        #[cfg(windows)]
        let _ = haytool_scrcpy_core::jumplist::update_jumplist(&cfg, &base_dir);

        match cfg.default_profile() {
            Some(p) => {
                if let Err(e) = launch_profile(&cfg, p, &base_dir) {
                    show_error(&e);
                }
            }
            None => show_error("config.json içinde tanımlı profil bulunamadı."),
        }
        return;
    }

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--refresh-jumplist" => {
                #[cfg(windows)]
                if let Err(e) = haytool_scrcpy_core::jumplist::update_jumplist(&cfg, &base_dir) {
                    show_error(&e);
                }
                return;
            }
            "--adb-reset" => {
                if let Err(e) = run_adb_reset(&cfg, &base_dir) {
                    show_error(&e);
                }
                return;
            }
            "--settings" => {
                let settings_exe = base_dir.join("Scrcpy-HaYTooL-Settings.exe");
                if let Err(e) = Command::new(&settings_exe).current_dir(&base_dir).spawn() {
                    show_error(&format!("Scrcpy-HaYTooL-Settings.exe açılamadı: {}", e));
                }
                return;
            }
            "--profile" => {
                if let Some(id) = args.get(i + 1) {
                    match cfg.find_profile(id) {
                        Some(p) => {
                            if let Err(e) = launch_profile(&cfg, p, &base_dir) {
                                show_error(&e);
                            }
                        }
                        None => show_error(&format!("Profil bulunamadı: {}", id)),
                    }
                    return;
                } else {
                    show_error("--profile parametresi bir profil ID gerektirir.");
                    return;
                }
            }
            _ => {
                i += 1;
            }
        }
    }
}
