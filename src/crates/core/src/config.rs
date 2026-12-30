use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_APP_USER_MODEL_ID: &str = "HaYTooL.ScrcpyLauncher";
pub const CONFIG_FILE_NAME: &str = "HaYTooL-Scrcpy.json";
pub const LEGACY_CONFIG_FILE_NAME: &str = "config.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Tr,
    En,
}

impl Language {
    pub fn code(&self) -> &'static str {
        match self {
            Language::Tr => "TR",
            Language::En => "EN",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
    Youtube,
    Discord,
    Matrix,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 6] = [
        ThemeMode::System,
        ThemeMode::Dark,
        ThemeMode::Light,
        ThemeMode::Youtube,
        ThemeMode::Discord,
        ThemeMode::Matrix,
    ];

    pub fn label(&self, lang: Language) -> &'static str {
        match (self, lang) {
            (ThemeMode::System, Language::Tr) => "Sistem",
            (ThemeMode::System, Language::En) => "System",
            (ThemeMode::Dark, Language::Tr) => "Koyu",
            (ThemeMode::Dark, Language::En) => "Dark",
            (ThemeMode::Light, Language::Tr) => "Açık",
            (ThemeMode::Light, Language::En) => "Light",
            (ThemeMode::Youtube, _) => "YouTube",
            (ThemeMode::Discord, _) => "Discord",
            (ThemeMode::Matrix, _) => "Matrix",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileKind {
    Usb,
    TcpIp,
    Serial,
    CustomCommand,
    AdbReset,
    OpenSettings,
}

impl ProfileKind {
    pub fn label(&self, lang: Language) -> &'static str {
        match (self, lang) {
            (ProfileKind::Usb, _) => "USB (-d)",
            (ProfileKind::TcpIp, Language::Tr) => "Wi-Fi / Ağ (--tcpip)",
            (ProfileKind::TcpIp, Language::En) => "Wi-Fi / Network (--tcpip)",
            (ProfileKind::Serial, Language::Tr) => "Seri No (-s)",
            (ProfileKind::Serial, Language::En) => "Serial No (-s)",
            (ProfileKind::CustomCommand, Language::Tr) => "Özel Komut / PC",
            (ProfileKind::CustomCommand, Language::En) => "Custom Command / PC",
            (ProfileKind::AdbReset, Language::Tr) => "ADB Sıfırla",
            (ProfileKind::AdbReset, Language::En) => "Restart ADB",
            (ProfileKind::OpenSettings, Language::Tr) => "Ayarları Aç",
            (ProfileKind::OpenSettings, Language::En) => "Open Settings",
        }
    }

    pub fn badge(&self) -> &'static str {
        match self {
            ProfileKind::Usb => "USB",
            ProfileKind::TcpIp => "WIFI",
            ProfileKind::Serial => "SER",
            ProfileKind::CustomCommand => "CMD",
            ProfileKind::AdbReset => "ADB",
            ProfileKind::OpenSettings => "SET",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub kind: ProfileKind,
    pub is_default: bool,
    pub show_in_jumplist: bool,
    pub group: String,
    pub ip: String,
    pub port: u16,
    pub serial: String,
    pub window_title: String,

    // Video & Display options
    pub video_bit_rate: String,
    pub max_size: String,
    pub max_fps: String,
    pub video_codec: String,
    pub video_codec_options: String,
    pub video_encoder: String,
    pub video_source: String,
    pub video_buffer: String,
    pub display_id: String,
    pub new_display: String,
    pub orientation: String,
    pub angle: String,
    pub crop: String,
    pub render_driver: String,
    pub no_video: bool,
    pub no_video_playback: bool,
    pub no_mipmaps: bool,
    pub print_fps: bool,

    // Camera options
    pub camera_id: String,
    pub camera_facing: String,
    pub camera_size: String,
    pub camera_fps: String,

    // Audio options
    pub no_audio: bool,
    pub require_audio: bool,
    pub audio_bit_rate: String,
    pub audio_source: String,
    pub audio_codec: String,
    pub audio_encoder: String,
    pub audio_buffer: String,
    pub audio_output_buffer: String,
    pub audio_dup: bool,

    // Input & Control options
    pub no_control: bool,
    pub otg: bool,
    pub keyboard_mode: String,
    pub mouse_mode: String,
    pub gamepad_mode: String,
    pub mouse_bind: String,
    pub raw_key_events: bool,
    pub prefer_text: bool,
    pub no_key_repeat: bool,
    pub forward_all_clicks: bool,
    pub legacy_paste: bool,
    pub no_clipboard_autosync: bool,
    pub show_touches: bool,
    pub shortcut_mod: String,

    // Window & Power options
    pub always_on_top: bool,
    pub fullscreen: bool,
    pub borderless: bool,
    pub no_window: bool,
    pub window_x: String,
    pub window_y: String,
    pub window_width: String,
    pub window_height: String,
    pub turn_screen_off: bool,
    pub stay_awake: bool,
    pub disable_screensaver: bool,
    pub power_off_on_close: bool,
    pub no_power_on: bool,
    pub kill_adb_on_close: bool,
    pub start_app: String,

    // Files & Recording
    pub push_target: String,
    pub record_wav_pattern: bool,
    pub record_file: String,
    pub record_format: String,
    pub time_limit: String,
    pub pause_on_exit: String,

    pub extra_args: String,
    pub icon_path: String,
    pub show_console: bool,

    // Monitor & Audio Output Automation hooks
    pub pre_launch_cmd: String,
    pub pre_launch_delay_ms: u32,
    pub post_exit_cmd: String,
    pub audio_device_id: String,
    pub audio_device_name: String,
    pub audio_use_svv: bool,
    pub audio_output_on_launch: String,
    pub audio_output_on_exit: String,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            id: "new-profile".to_string(),
            name: "Yeni Cihaz".to_string(),
            kind: ProfileKind::TcpIp,
            is_default: false,
            show_in_jumplist: true,
            group: "Cihazlar".to_string(),
            ip: "192.168.1.10".to_string(),
            port: 8899,
            serial: String::new(),
            window_title: String::new(),

            video_bit_rate: String::new(),
            max_size: String::new(),
            max_fps: String::new(),
            video_codec: String::new(),
            video_codec_options: String::new(),
            video_encoder: String::new(),
            video_source: String::new(),
            video_buffer: String::new(),
            display_id: String::new(),
            new_display: String::new(),
            orientation: String::new(),
            angle: String::new(),
            crop: String::new(),
            render_driver: String::new(),
            no_video: false,
            no_video_playback: false,
            no_mipmaps: false,
            print_fps: false,

            camera_id: String::new(),
            camera_facing: String::new(),
            camera_size: String::new(),
            camera_fps: String::new(),

            no_audio: false,
            require_audio: false,
            audio_bit_rate: String::new(),
            audio_source: String::new(),
            audio_codec: String::new(),
            audio_encoder: String::new(),
            audio_buffer: String::new(),
            audio_output_buffer: String::new(),
            audio_dup: false,

            no_control: false,
            otg: false,
            keyboard_mode: String::new(),
            mouse_mode: String::new(),
            gamepad_mode: String::new(),
            mouse_bind: String::new(),
            raw_key_events: false,
            prefer_text: false,
            no_key_repeat: false,
            forward_all_clicks: false,
            legacy_paste: false,
            no_clipboard_autosync: false,
            show_touches: true,
            shortcut_mod: String::new(),

            always_on_top: false,
            fullscreen: false,
            borderless: false,
            no_window: false,
            window_x: String::new(),
            window_y: String::new(),
            window_width: String::new(),
            window_height: String::new(),
            turn_screen_off: false,
            stay_awake: true,
            disable_screensaver: true,
            power_off_on_close: false,
            no_power_on: false,
            kill_adb_on_close: true,
            start_app: String::new(),

            push_target: String::new(),
            record_wav_pattern: false,
            record_file: String::new(),
            record_format: String::new(),
            time_limit: String::new(),
            pause_on_exit: String::new(),

            extra_args: String::new(),
            icon_path: "icons/icons8.ico".to_string(),
            show_console: false,

            pre_launch_cmd: String::new(),
            pre_launch_delay_ms: 0,
            post_exit_cmd: String::new(),
            audio_device_id: String::new(),
            audio_device_name: String::new(),
            audio_use_svv: false,
            audio_output_on_launch: String::new(),
            audio_output_on_exit: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub app_user_model_id: String,
    pub scrcpy_dir: String,
    pub language: Language,
    pub theme: ThemeMode,
    pub adb_include_system: bool,
    pub app_update_repo: String,
    pub window_x: Option<f32>,
    pub window_y: Option<f32>,
    pub window_width: Option<f32>,
    pub window_height: Option<f32>,
    pub jumplist_show_settings: bool,
    pub jumplist_show_adb_reset: bool,
    pub jumplist_tasks_on_top: bool,
    pub profiles: Vec<Profile>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app_user_model_id: DEFAULT_APP_USER_MODEL_ID.to_string(),
            scrcpy_dir: "bin/scrcpy".to_string(),
            language: Language::Tr,
            theme: ThemeMode::System,
            adb_include_system: false,
            app_update_repo: "HaYToKoRaZ/Scrcpy-HaYTooL".to_string(),
            window_x: None,
            window_y: None,
            window_width: Some(1280.0),
            window_height: Some(760.0),
            jumplist_show_settings: true,
            jumplist_show_adb_reset: true,
            jumplist_tasks_on_top: false,
            profiles: default_profiles(),
        }
    }
}

pub fn default_profiles() -> Vec<Profile> {
    vec![
        Profile {
            id: "note10-usb".to_string(),
            name: "Note 10 Pro Max (USB)".to_string(),
            kind: ProfileKind::Usb,
            is_default: true,
            show_in_jumplist: true,
            group: "Cihazlar".to_string(),
            ip: String::new(),
            port: 5555,
            window_title: "Note_10_Pro_Max-USB".to_string(),
            video_bit_rate: "40M".to_string(),
            audio_bit_rate: "192K".to_string(),
            no_mipmaps: true,
            turn_screen_off: true,
            power_off_on_close: true,
            icon_path: "icons/usb.ico".to_string(),
            ..Profile::default()
        },
        Profile {
            id: "note10-usb-call".to_string(),
            name: "Note 10 Pro Max (USB - Arama Sesi)".to_string(),
            kind: ProfileKind::Usb,
            show_in_jumplist: true,
            group: "Cihazlar".to_string(),
            window_title: "Note 10 Pro Max".to_string(),
            video_bit_rate: "20M".to_string(),
            audio_bit_rate: "192K".to_string(),
            audio_source: "voice-call".to_string(),
            no_mipmaps: true,
            icon_path: "icons/usb.ico".to_string(),
            ..Profile::default()
        },
        Profile {
            id: "note10-wifi".to_string(),
            name: "Note 10 Pro Max (Wi-Fi)".to_string(),
            kind: ProfileKind::TcpIp,
            show_in_jumplist: true,
            group: "Ağ / Wi-Fi".to_string(),
            ip: "192.168.1.3".to_string(),
            port: 8899,
            window_title: "Note 10 Pro Max Wifi".to_string(),
            icon_path: "icons/wifi.ico".to_string(),
            ..Profile::default()
        },
        Profile {
            id: "note9s-wifi-off".to_string(),
            name: "Note 9S (Wi-Fi - Ekran Kapalı)".to_string(),
            kind: ProfileKind::TcpIp,
            show_in_jumplist: true,
            group: "Ağ / Wi-Fi".to_string(),
            ip: "192.168.1.5".to_string(),
            port: 8899,
            window_title: "Note 9S Wifi".to_string(),
            power_off_on_close: true,
            icon_path: "icons/wifi.ico".to_string(),
            ..Profile::default()
        },
        Profile {
            id: "note9s-wifi-on".to_string(),
            name: "Note 9S (Wi-Fi - Ekran Açık)".to_string(),
            kind: ProfileKind::TcpIp,
            show_in_jumplist: true,
            group: "Ağ / Wi-Fi".to_string(),
            ip: "192.168.1.14".to_string(),
            port: 8899,
            window_title: "Note 9S Wifi".to_string(),
            turn_screen_off: false,
            icon_path: "icons/wifi.ico".to_string(),
            ..Profile::default()
        },
        Profile {
            id: "note9s-wifi-audio".to_string(),
            name: "Note 9S (Wi-Fi - Ses Kaydı WAV)".to_string(),
            kind: ProfileKind::TcpIp,
            show_in_jumplist: true,
            group: "Ağ / Wi-Fi".to_string(),
            ip: "192.168.1.5".to_string(),
            port: 8899,
            window_title: "Note 9S Ses Kaydi".to_string(),
            audio_bit_rate: "192K".to_string(),
            audio_source: "mic-unprocessed".to_string(),
            audio_codec: "raw".to_string(),
            no_video: true,
            turn_screen_off: false,
            stay_awake: false,
            disable_screensaver: false,
            show_touches: false,
            push_target: String::new(),
            record_wav_pattern: true,
            icon_path: "icons/audio.ico".to_string(),
            ..Profile::default()
        },
    ]
}

impl AppConfig {
    pub fn config_path(base_dir: &Path) -> PathBuf {
        base_dir.join(CONFIG_FILE_NAME)
    }

    pub fn load_or_create(base_dir: &Path) -> Result<Self, String> {
        let path = Self::config_path(base_dir);
        let legacy = base_dir.join(LEGACY_CONFIG_FILE_NAME);

        let read_path = if path.exists() {
            path.clone()
        } else if legacy.exists() {
            legacy.clone()
        } else {
            let cfg = Self::default();
            cfg.save(base_dir)?;
            return Ok(cfg);
        };

        let raw = fs::read_to_string(&read_path)
            .map_err(|e| format!("{} okunamadı: {}", read_path.display(), e))?;
        let mut cfg: AppConfig = serde_json::from_str(&raw)
            .map_err(|e| format!("{} ayrıştırılamadı: {}", read_path.display(), e))?;
        if cfg.app_user_model_id.trim().is_empty() {
            cfg.app_user_model_id = DEFAULT_APP_USER_MODEL_ID.to_string();
        }
        if cfg.scrcpy_dir.trim().is_empty() {
            cfg.scrcpy_dir = "bin/scrcpy".to_string();
        }

        // Automatically migrate legacy config.json -> HaYTooL-Scrcpy.json
        if !path.exists() && legacy.exists() {
            let _ = cfg.save(base_dir);
        }
        Ok(cfg)
    }

    pub fn save(&self, base_dir: &Path) -> Result<(), String> {
        let path = Self::config_path(base_dir);
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("{} serileştirilemedi: {}", CONFIG_FILE_NAME, e))?;
        fs::write(&path, json)
            .map_err(|e| format!("{} yazılamadı ({}): {}", CONFIG_FILE_NAME, path.display(), e))
    }

    pub fn default_profile(&self) -> Option<&Profile> {
        self.profiles
            .iter()
            .find(|p| p.is_default)
            .or_else(|| self.profiles.first())
    }

    pub fn find_profile(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn visible_jumplist_count(&self) -> usize {
        self.profiles.iter().filter(|p| p.show_in_jumplist).count()
    }
}

pub fn exe_base_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_config_json_to_new_name() {
        let dir = std::env::temp_dir().join(format!(
            "scrcpy_haytool_cfg_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        let legacy = dir.join(LEGACY_CONFIG_FILE_NAME);
        fs::write(&legacy, r#"{"scrcpy_dir":"bin/scrcpy","profiles":[]}"#).expect("write");

        let cfg = AppConfig::load_or_create(&dir).expect("load");
        assert!(dir.join(CONFIG_FILE_NAME).exists());
        assert_eq!(cfg.app_user_model_id, DEFAULT_APP_USER_MODEL_ID);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn new_profile_defaults_are_clean() {
        let p = Profile::default();
        assert!(!p.turn_screen_off);
        assert!(p.push_target.is_empty());
        assert!(!p.show_console);
    }
}
