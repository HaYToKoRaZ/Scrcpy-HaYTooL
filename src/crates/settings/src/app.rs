use crate::theme::{apply_mode, init_themes};
use crate::ui;
use eframe::egui;
use haytool_scrcpy_core::adb::{self, AdbDevice, DeviceSnapshot, PackageSource, PackageState};
use haytool_scrcpy_core::config::{exe_base_dir, AppConfig, Language, Profile, ProfileKind, ThemeMode};
use haytool_scrcpy_core::i18n::Texts;
use haytool_scrcpy_core::netscan::{self, DiscoveredEndpoint};
use haytool_scrcpy_core::audio::{self, AudioOutputDevice};
use haytool_scrcpy_core::runner::{get_scrcpy_version, list_monitors, MonitorInfo};
use haytool_scrcpy_core::updater::{self, AppUpdateInfo, UpdateResult};
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Profile,
    Apps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorSubTab {
    General,
    VideoCamera,
    AudioInput,
    WindowRecord,
    Automation,
}

pub enum BgEvent {
    Progress(String),
    UpdateDone(Result<UpdateResult, String>, String),
    AppUpdate(Result<AppUpdateInfo, String>),
    NetScan(Result<Vec<DiscoveredEndpoint>, String>),
    Devices(Result<Vec<AdbDevice>, String>),
    Packages(Result<Vec<String>, String>),
    Snapshot(Result<DeviceSnapshot, String>),
    Logcat(Result<String, String>),
    AdbActionDone(Result<String, String>, bool),
}

pub struct SettingsApp {
    pub base_dir: PathBuf,
    pub cfg: AppConfig,
    pub selected: usize,
    pub scrcpy_version: String,
    pub status_msg: String,
    pub status_is_err: bool,
    pub dirty: bool,
    pub search_query: String,
    pub confirm_delete: bool,
    pub tab: ActiveTab,
    pub editor_tab: EditorSubTab,

    pub busy: bool,
    pub rx: Option<Receiver<BgEvent>>,

    pub discovered_hosts: Vec<DiscoveredEndpoint>,
    pub adb_devices: Vec<AdbDevice>,
    pub selected_device: String,
    pub adb_packages: Vec<String>,
    pub adb_pkg_source: PackageSource,
    pub adb_pkg_state: PackageState,
    pub adb_filter: String,
    pub confirm_uninstall: Option<String>,
    pub device_snapshot: Option<DeviceSnapshot>,
    pub logcat_text: Option<String>,
    pub last_rect: Option<egui::Rect>,
    pub update_banner: Option<AppUpdateInfo>,
    pub monitors: Vec<MonitorInfo>,
    pub native_audio_devices: Vec<AudioOutputDevice>,
    pub svv_path: String,
    pub audio_outputs: Vec<(String, String)>,
    pub boot_wifi_port: u16,
}

impl SettingsApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let base_dir = exe_base_dir();
        let (cfg, status_msg, status_is_err) = match AppConfig::load_or_create(&base_dir) {
            Ok(c) => {
                let txt = Texts::new(c.language);
                (c, txt.status_ready().to_string(), false)
            }
            Err(e) => (AppConfig::default(), format!("Config: {}", e), true),
        };
        init_themes(&cc.egui_ctx, cfg.theme);

        let scrcpy_version = get_scrcpy_version(&cfg, &base_dir);
        let selected = cfg.profiles.iter().position(|p| p.is_default).unwrap_or(0);

        // Silent non-blocking update check + auto-connect all listed Wi-Fi ADB profiles on startup
        let (tx, rx) = mpsc::channel();
        let repo = cfg.app_update_repo.clone();
        let cfg_bg = cfg.clone();
        let base_bg = base_dir.clone();
        let ctx_c = cc.egui_ctx.clone();
        thread::spawn(move || {
            let info = updater::check_app_update(&repo);
            let _ = tx.send(BgEvent::AppUpdate(info));
            for p in cfg_bg.profiles.iter().filter(|p| p.kind == ProfileKind::TcpIp && !p.ip.trim().is_empty()) {
                let _ = adb::connect_tcpip(&cfg_bg, &base_bg, &p.ip, p.port);
            }
            let devs = adb::list_devices(&cfg_bg, &base_bg);
            let _ = tx.send(BgEvent::Devices(devs));
            ctx_c.request_repaint();
        });

        let default_svv = r"D:\Program Files\SoundVolumeView\SoundVolumeView.exe";
        let svv_path = if std::path::Path::new(default_svv).exists() {
            default_svv.to_string()
        } else {
            String::new()
        };

        Self {
            base_dir,
            cfg,
            selected,
            scrcpy_version,
            status_msg,
            status_is_err,
            dirty: false,
            search_query: String::new(),
            confirm_delete: false,
            tab: ActiveTab::Profile,
            editor_tab: EditorSubTab::General,
            busy: false,
            rx: Some(rx),
            discovered_hosts: Vec::new(),
            adb_devices: Vec::new(),
            selected_device: String::new(),
            adb_packages: Vec::new(),
            adb_pkg_source: PackageSource::User,
            adb_pkg_state: PackageState::Enabled,
            adb_filter: String::new(),
            confirm_uninstall: None,
            device_snapshot: None,
            logcat_text: None,
            last_rect: None,
            update_banner: None,
            monitors: list_monitors(),
            native_audio_devices: audio::list_playback_devices().unwrap_or_default(),
            svv_path,
            audio_outputs: Vec::new(),
            boot_wifi_port: 8899,
        }
    }

    pub fn set_ok(&mut self, msg: impl Into<String>) {
        self.status_msg = msg.into();
        self.status_is_err = false;
    }

    pub fn set_err(&mut self, msg: impl Into<String>) {
        self.status_msg = msg.into();
        self.status_is_err = true;
    }

    pub fn persist_prefs(&mut self) {
        if let Err(e) = self.cfg.save(&self.base_dir) {
            self.set_err(e);
        }
    }

    pub fn set_language(&mut self, lang: Language) {
        if self.cfg.language != lang {
            self.cfg.language = lang;
            self.persist_prefs();
            let txt = Texts::new(lang);
            self.set_ok(txt.status_ready());
        }
    }

    pub fn set_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        if self.cfg.theme != mode {
            self.cfg.theme = mode;
            apply_mode(ctx, mode);
            self.persist_prefs();
        }
    }

    pub fn save_and_refresh(&mut self) {
        let txt = Texts::new(self.cfg.language);
        if let Err(e) = self.cfg.save(&self.base_dir) {
            self.set_err(e);
            return;
        }
        self.dirty = false;

        #[cfg(windows)]
        {
            match haytool_scrcpy_core::jumplist::update_jumplist(&self.cfg, &self.base_dir) {
                Ok(n) => self.set_ok(txt.status_saved_jumplist(n)),
                Err(e) => self.set_err(txt.status_saved_jumplist_warn(&e)),
            }
        }
        #[cfg(not(windows))]
        self.set_ok("HaYTooL-Scrcpy.json saved.");
    }

    pub fn open_screenshots_folder(&mut self) {
        let dir = self.base_dir.join("screenshots");
        let _ = std::fs::create_dir_all(&dir);
        #[cfg(windows)]
        {
            let _ = Command::new("explorer").arg(&dir).spawn();
        }
    }

    pub fn take_profile_screenshot(&mut self, ctx: &egui::Context, profile: Profile, open_after: bool) {
        if self.busy {
            return;
        }
        let target_args =
            adb::profile_adb_target(&profile.kind, &profile.ip, profile.port, &profile.serial);
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.set_ok("Ekran görüntüsü alınıyor...");
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = adb::capture_screenshot(&cfg, &base_dir, &target_args).map(|path| {
                if open_after {
                    #[cfg(windows)]
                    let _ = Command::new("cmd").args(["/C", "start", ""]).arg(&path).spawn();
                }
                format!("Ekran görüntüsü kaydedildi: {}", path.display())
            });
            let _ = tx.send(BgEvent::AdbActionDone(res, false));
            ctx_c.request_repaint();
        });
    }

    pub fn open_folder(&mut self) {
        #[cfg(windows)]
        {
            let _ = Command::new("explorer").arg(&self.base_dir).spawn();
        }
    }

    pub fn start_scrcpy_update(&mut self, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.set_ok("GitHub kontrol ediliyor...");
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = updater::update_scrcpy_native(&cfg, &base_dir, |msg| {
                let _ = tx.send(BgEvent::Progress(msg.to_string()));
                ctx_c.request_repaint();
            });
            let new_ver = get_scrcpy_version(&cfg, &base_dir);
            let _ = tx.send(BgEvent::UpdateDone(res, new_ver));
            let app_upd = updater::check_app_update(&cfg.app_update_repo);
            let _ = tx.send(BgEvent::AppUpdate(app_upd));
            ctx_c.request_repaint();
        });
    }

    pub fn start_net_scan(&mut self, ctx: &egui::Context, extra_port: u16) {
        if self.busy {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.set_ok(Texts::new(self.cfg.language).pick("Yerel ağ taranıyor...", "Scanning local network..."));
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = netscan::scan_local_adb_ports(extra_port);
            let _ = tx.send(BgEvent::NetScan(res));
            ctx_c.request_repaint();
        });
    }

    pub fn sync_apps_device_to_profile(&mut self, ctx: &egui::Context) {
        let Some(profile) = self.cfg.profiles.get(self.selected).cloned() else {
            self.selected_device.clear();
            self.adb_packages.clear();
            return;
        };
        let matched = match_device_for_profile(&profile, &self.adb_devices);
        if let Some(serial) = matched {
            if self.selected_device != serial {
                self.selected_device = serial;
                self.adb_packages.clear();
                self.load_adb_packages(ctx);
            } else if self.adb_packages.is_empty() {
                self.load_adb_packages(ctx);
            }
        } else {
            // SAFETY: never keep another device selected when the chosen profile isn't connected.
            self.selected_device.clear();
            self.adb_packages.clear();
            let txt = Texts::new(self.cfg.language);
            self.set_err(format!(
                "⚠ '{}' {}",
                profile.name,
                txt.pick(
                    "bağlı ADB cihazlarında bulunamadı (yanlış cihazda işlem engellendi).",
                    "is not among connected ADB devices (action blocked for safety).",
                )
            ));
        }
    }

    pub fn refresh_adb_devices(&mut self, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let active_wifi = self
            .cfg
            .profiles
            .get(self.selected)
            .filter(|p| p.kind == ProfileKind::TcpIp && !p.ip.trim().is_empty())
            .map(|p| (p.ip.clone(), p.port));
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            // Ensure active Wi-Fi profile is connected before listing devices.
            if let Some((ip, port)) = active_wifi {
                let _ = adb::connect_tcpip(&cfg, &base_dir, &ip, port);
            }
            let res = adb::list_devices(&cfg, &base_dir);
            let _ = tx.send(BgEvent::Devices(res));
            ctx_c.request_repaint();
        });
    }

    pub fn pull_adb_apk(&mut self, ctx: &egui::Context, pkg: String, dest: PathBuf) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.set_ok(format!("APK yedekleniyor: {} ...", pkg));
        let ctx_c = ctx.clone();
        thread::spawn(move || {
            let res = adb::pull_package_apk(&cfg, &base_dir, &serial, &pkg, &dest);
            let _ = tx.send(BgEvent::AdbActionDone(res, false));
            ctx_c.request_repaint();
        });
    }

    pub fn push_adb_file(&mut self, ctx: &egui::Context, file: PathBuf) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let remote_dir = self
            .cfg
            .profiles
            .get(self.selected)
            .map(|p| p.push_target.clone())
            .unwrap_or_default();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.set_ok(format!("Dosya gönderiliyor: {} ...", file.display()));
        let ctx_c = ctx.clone();
        thread::spawn(move || {
            let res = adb::push_file_to_device(&cfg, &base_dir, &serial, &file, &remote_dir);
            let _ = tx.send(BgEvent::AdbActionDone(res, false));
            ctx_c.request_repaint();
        });
    }

    pub fn open_logcat_snapshot(&mut self, ctx: &egui::Context) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_c = ctx.clone();
        thread::spawn(move || {
            let res = adb::read_logcat_tail(&cfg, &base_dir, &serial, 150);
            let _ = tx.send(BgEvent::Logcat(res));
            ctx_c.request_repaint();
        });
    }

    pub fn run_boot_script_action(
        &mut self,
        ctx: &egui::Context,
        action: &'static str,
        pkg: String,
        port: u16,
    ) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.set_ok("Root service.d betiği güncelleniyor...");
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = match action {
                "wifi_install" => adb::install_wifi_adb_boot_script(&cfg, &base_dir, &serial, port),
                "wifi_remove" => adb::remove_wifi_adb_boot_script(&cfg, &base_dir, &serial, port),
                "app_install" => adb::install_app_boot_script(&cfg, &base_dir, &serial, &pkg),
                "app_remove" => adb::remove_app_boot_script(&cfg, &base_dir, &serial, &pkg),
                _ => Err("Bilinmeyen işlem".to_string()),
            };
            let _ = tx.send(BgEvent::AdbActionDone(res, false));
            ctx_c.request_repaint();
        });
    }

    pub fn run_device_toggle_action(&mut self, ctx: &egui::Context, cmd: &'static str) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_c = ctx.clone();
        thread::spawn(move || {
            let res = adb::run_device_toggle(&cfg, &base_dir, &serial, cmd);
            let _ = tx.send(BgEvent::AdbActionDone(res, false));
            ctx_c.request_repaint();
        });
    }

    pub fn refresh_device_snapshot(&mut self, ctx: &egui::Context) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = adb::get_device_snapshot(&cfg, &base_dir, &serial);
            let _ = tx.send(BgEvent::Snapshot(res));
            ctx_c.request_repaint();
        });
    }

    pub fn load_adb_packages(&mut self, ctx: &egui::Context) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let source = self.adb_pkg_source;
        let state = self.adb_pkg_state;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = adb::list_packages_combined(&cfg, &base_dir, &serial, source, state);
            let _ = tx.send(BgEvent::Packages(res));
            ctx_c.request_repaint();
        });
    }

    pub fn run_adb_install_apk(&mut self, ctx: &egui::Context, apk_path: PathBuf) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.set_ok(format!("APK yükleniyor: {}", apk_path.display()));
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = adb::install_apk(&cfg, &base_dir, &serial, &apk_path);
            let _ = tx.send(BgEvent::AdbActionDone(res, true));
            ctx_c.request_repaint();
        });
    }

    pub fn start_adb_connect(&mut self, ctx: &egui::Context, ip: String, port: u16) {
        if self.busy {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let show_port = if port == 0 { 5555 } else { port };
        self.set_ok(format!("ADB bağlanıyor: {}:{} ...", ip.trim(), show_port));
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = adb::connect_tcpip(&cfg, &base_dir, &ip, port);
            let _ = tx.send(BgEvent::AdbActionDone(res, false));
            ctx_c.request_repaint();
        });
    }

    pub fn run_profile_power_action(
        &mut self,
        ctx: &egui::Context,
        profile: Profile,
        action: &'static str,
    ) {
        if self.busy {
            return;
        }
        let target_args =
            adb::profile_adb_target(&profile.kind, &profile.ip, profile.port, &profile.serial);
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let res = adb::run_device_power_action(&cfg, &base_dir, &target_args, action);
            let _ = tx.send(BgEvent::AdbActionDone(res, false));
            ctx_c.request_repaint();
        });
    }

    pub fn run_adb_pkg_action(&mut self, ctx: &egui::Context, pkg: String, action: &'static str) {
        if self.busy || self.selected_device.is_empty() {
            return;
        }
        let cfg = self.cfg.clone();
        let base_dir = self.base_dir.clone();
        let serial = self.selected_device.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_c = ctx.clone();

        thread::spawn(move || {
            let (res, reload) = match action {
                "uninstall" => (adb::uninstall_package(&cfg, &base_dir, &serial, &pkg), true),
                "stop" => (adb::force_stop_package(&cfg, &base_dir, &serial, &pkg), false),
                "clear" => (adb::clear_package_data(&cfg, &base_dir, &serial, &pkg), false),
                "freeze" => (adb::freeze_package(&cfg, &base_dir, &serial, &pkg), true),
                "unfreeze" => (adb::unfreeze_package(&cfg, &base_dir, &serial, &pkg), true),
                _ => (adb::launch_package(&cfg, &base_dir, &serial, &pkg), false),
            };
            let _ = tx.send(BgEvent::AdbActionDone(res, reload));
            ctx_c.request_repaint();
        });
    }

    fn poll_bg(&mut self, ctx: &egui::Context) {
        let mut clear = false;
        let mut reload_pkgs = false;
        let events: Vec<BgEvent> = match &self.rx {
            Some(rx) => {
                let mut v = Vec::new();
                while let Ok(ev) = rx.try_recv() {
                    v.push(ev);
                }
                v
            }
            None => Vec::new(),
        };

        for ev in events {
            match ev {
                BgEvent::Progress(msg) => self.set_ok(msg),
                BgEvent::UpdateDone(res, new_ver) => {
                    self.scrcpy_version = new_ver;
                    match res {
                        Ok(UpdateResult::AlreadyUpToDate(tag)) => {
                            self.set_ok(format!("scrcpy zaten güncel ({})", tag));
                        }
                        Ok(UpdateResult::Updated { from, to }) => {
                            self.set_ok(format!("scrcpy güncellendi: {} -> {}", from, to));
                        }
                        Err(e) => self.set_err(e),
                    }
                }
                BgEvent::AppUpdate(res) => {
                    self.busy = false;
                    clear = true;
                    if let Ok(info) = res {
                        if info.has_update {
                            self.set_ok(format!(
                                "Yeni HaYTooL Scrcpy sürümü: v{} (mevcut: v{})",
                                info.latest, info.current
                            ));
                            self.update_banner = Some(info);
                        }
                    }
                }
                BgEvent::NetScan(res) => {
                    self.busy = false;
                    clear = true;
                    match res {
                        Ok(list) => {
                            let c = list.len();
                            self.discovered_hosts = list;
                            self.set_ok(format!("Ağ taraması tamamlandı: {} cihaz bulundu.", c));
                        }
                        Err(e) => self.set_err(e),
                    }
                }
                BgEvent::Devices(res) => {
                    self.busy = false;
                    clear = true;
                    match res {
                        Ok(devs) => {
                            let unauthorized: Vec<String> = devs
                                .iter()
                                .filter(|d| d.state == "unauthorized")
                                .map(|d| d.serial.clone())
                                .collect();
                            let count = devs.len();
                            self.adb_devices = devs;
                            let active_profile = self.cfg.profiles.get(self.selected).cloned();
                            let matched = active_profile
                                .as_ref()
                                .and_then(|p| match_device_for_profile(p, &self.adb_devices));
                            self.selected_device = matched.clone().unwrap_or_default();
                            self.adb_packages.clear();

                            if !unauthorized.is_empty() {
                                let txt = Texts::new(self.cfg.language);
                                let msg = format!(
                                    "⚠ {} ({})",
                                    txt.pick(
                                        "Cihazda USB hata ayıklama yetkisini onaylayın!",
                                        "Accept the USB debugging prompt on your device!",
                                    ),
                                    unauthorized.join(", ")
                                );
                                self.set_err(msg);
                            } else if let Some(ref p) = active_profile {
                                if matched.is_some() {
                                    self.set_ok(format!("{} ADB cihazı bulundu — '{}'.", count, p.name));
                                    reload_pkgs = true;
                                } else {
                                    let txt = Texts::new(self.cfg.language);
                                    self.set_err(format!(
                                        "⚠ '{}' {}",
                                        p.name,
                                        txt.pick(
                                            "bağlı ADB cihazlarında bulunamadı (yanlış cihazda işlem engellendi).",
                                            "is not connected via ADB (wrong-device actions blocked).",
                                        )
                                    ));
                                }
                            } else {
                                self.set_ok(format!("{} ADB cihazı bulundu.", count));
                            }
                        }
                        Err(e) => self.set_err(e),
                    }
                }
                BgEvent::Logcat(res) => {
                    self.busy = false;
                    clear = true;
                    match res {
                        Ok(txt) => {
                            self.logcat_text = Some(txt);
                            self.set_ok("Logcat yüklendi.");
                        }
                        Err(e) => self.set_err(e),
                    }
                }
                BgEvent::Snapshot(res) => {
                    self.busy = false;
                    clear = true;
                    match res {
                        Ok(snap) => {
                            let c = snap.processes.len();
                            self.device_snapshot = Some(snap);
                            self.set_ok(format!("Cihaz bilgileri güncellendi ({} süreç).", c));
                        }
                        Err(e) => self.set_err(e),
                    }
                }
                BgEvent::Packages(res) => {
                    self.busy = false;
                    clear = true;
                    match res {
                        Ok(pkgs) => {
                            let c = pkgs.len();
                            self.adb_packages = pkgs;
                            self.set_ok(format!("{} uygulama listelendi.", c));
                        }
                        Err(e) => self.set_err(e),
                    }
                }
                BgEvent::AdbActionDone(res, should_reload) => {
                    self.busy = false;
                    clear = true;
                    match res {
                        Ok(msg) => {
                            self.set_ok(if msg.is_empty() { "Tamamlandı." } else { &msg });
                            if should_reload {
                                reload_pkgs = true;
                            }
                        }
                        Err(e) => self.set_err(e),
                    }
                }
            }
        }

        if clear {
            self.rx = None;
        }
        if reload_pkgs {
            self.load_adb_packages(ctx);
        }
        // Automatically fetch hardware snapshot once packages finish loading on the ADB tab.
        if !self.busy
            && self.tab == ActiveTab::Apps
            && !self.selected_device.is_empty()
            && self.device_snapshot.is_none()
            && !self.adb_packages.is_empty()
        {
            self.refresh_device_snapshot(ctx);
        }
    }

    pub fn add_profile(&mut self) {
        let idx = self.cfg.profiles.len() + 1;
        let p = Profile {
            id: format!("cihaz-{}", idx),
            name: format!("Yeni Cihaz {}", idx),
            kind: ProfileKind::TcpIp,
            is_default: self.cfg.profiles.is_empty(),
            ..Profile::default()
        };
        self.cfg.profiles.push(p);
        self.selected = self.cfg.profiles.len() - 1;
        self.dirty = true;
    }

    pub fn duplicate_selected(&mut self) {
        if let Some(p) = self.cfg.profiles.get(self.selected).cloned() {
            let mut copy = p;
            copy.id = format!("{}-kopya", copy.id);
            copy.name = format!("{} (Copy)", copy.name);
            copy.is_default = false;
            self.cfg.profiles.insert(self.selected + 1, copy);
            self.selected += 1;
            self.dirty = true;
        }
    }

    pub fn delete_selected(&mut self) {
        if self.cfg.profiles.is_empty() {
            return;
        }
        let was_default = self.cfg.profiles[self.selected].is_default;
        self.cfg.profiles.remove(self.selected);
        if self.selected >= self.cfg.profiles.len() && !self.cfg.profiles.is_empty() {
            self.selected = self.cfg.profiles.len() - 1;
        }
        if was_default {
            if let Some(first) = self.cfg.profiles.first_mut() {
                first.is_default = true;
            }
        }
        self.dirty = true;
    }

    pub fn move_selected_up(&mut self) {
        if self.selected > 0 {
            self.cfg.profiles.swap(self.selected, self.selected - 1);
            self.selected -= 1;
            self.dirty = true;
        }
    }

    pub fn move_selected_down(&mut self) {
        if self.selected + 1 < self.cfg.profiles.len() {
            self.cfg.profiles.swap(self.selected, self.selected + 1);
            self.selected += 1;
            self.dirty = true;
        }
    }
}

impl eframe::App for SettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_bg(ctx);

        // Track latest window geometry so we can persist it on close.
        if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
            self.last_rect = Some(outer);
        }
        if let Some(inner) = ctx.input(|i| i.viewport().inner_rect) {
            if inner.width() >= 1100.0 && inner.height() >= 650.0 {
                self.cfg.window_width = Some(inner.width());
                self.cfg.window_height = Some(inner.height());
            }
        }

        let save_sc = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::S);
        if ctx.input_mut(|i| i.consume_shortcut(&save_sc)) {
            self.save_and_refresh();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.confirm_delete = false;
            self.confirm_uninstall = None;
        }

        let txt = Texts::new(self.cfg.language);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(txt.app_title().to_string()));

        ui::top_bar::render_top_bar(self, ctx);
        ui::status_bar::render_status_bar(self, ctx);
        ui::sidebar::render_sidebar(self, ctx);
        match self.tab {
            ActiveTab::Profile => ui::editor::render_editor(self, ctx),
            ActiveTab::Apps => ui::apps::render_apps_tab(self, ctx),
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(r) = self.last_rect {
            self.cfg.window_x = Some(r.min.x);
            self.cfg.window_y = Some(r.min.y);
        }
        let _ = self.cfg.save(&self.base_dir);
        let _ = haytool_scrcpy_core::runner::run_adb_reset(&self.cfg, &self.base_dir);
    }
}

/// Strictly matches a `Profile` to its corresponding online ADB device serial.
/// Returns `None` if no matching online device exists — preventing accidental
/// actions on the wrong device.
pub fn match_device_for_profile(profile: &Profile, devices: &[AdbDevice]) -> Option<String> {
    let online: Vec<&AdbDevice> = devices.iter().filter(|d| d.state == "device").collect();
    match profile.kind {
        ProfileKind::TcpIp => {
            let ip = profile.ip.trim();
            if ip.is_empty() {
                return None;
            }
            let expected = if ip.contains(':') {
                ip.to_string()
            } else {
                let p = if profile.port == 0 { 5555 } else { profile.port };
                format!("{}:{}", ip, p)
            };
            online
                .iter()
                .find(|d| d.serial == expected)
                .map(|d| d.serial.clone())
        }
        ProfileKind::Serial => {
            let s = profile.serial.trim();
            if s.is_empty() {
                return None;
            }
            online
                .iter()
                .find(|d| d.serial == s)
                .map(|d| d.serial.clone())
        }
        ProfileKind::Usb => {
            // Match only USB devices (serials without ':' which denotes tcp/ip).
            online
                .iter()
                .find(|d| !d.serial.contains(':'))
                .map(|d| d.serial.clone())
        }
        _ => None,
    }
}
