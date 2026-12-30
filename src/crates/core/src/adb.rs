use crate::config::AppConfig;
use crate::runner::adb_exe_path;
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct AdbDevice {
    pub serial: String,
    pub state: String,
    pub model: String,
}

fn adb_cmd(cfg: &AppConfig, base_dir: &Path) -> Result<Command, String> {
    let adb = adb_exe_path(cfg, base_dir);
    if !adb.exists() {
        return Err(format!("adb.exe bulunamadı: {}", adb.display()));
    }
    let mut cmd = Command::new(adb);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    Ok(cmd)
}

fn run_adb_output(cfg: &AppConfig, base_dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = adb_cmd(cfg, base_dir)?;
    cmd.args(args);
    let out = cmd.output().map_err(|e| format!("ADB hatası: {}", e))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(stdout)
    } else if !stderr.is_empty() {
        Err(stderr)
    } else if !stdout.is_empty() {
        Err(stdout)
    } else {
        Err(format!("ADB komut hatası (kod {:?})", out.status.code()))
    }
}

pub fn list_devices(cfg: &AppConfig, base_dir: &Path) -> Result<Vec<AdbDevice>, String> {
    let raw = run_adb_output(cfg, base_dir, &["devices", "-l"])?;
    let mut devices = Vec::new();
    for line in raw.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('*') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(state) = parts.next() else { continue };
        let model = parts
            .find_map(|tok| tok.strip_prefix("model:"))
            .unwrap_or("")
            .replace('_', " ");
        devices.push(AdbDevice {
            serial: serial.to_string(),
            state: state.to_string(),
            model,
        });
    }
    Ok(devices)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackageSource {
    All,
    #[default]
    User,
    System,
}

impl PackageSource {
    pub const ALL: [PackageSource; 3] = [
        PackageSource::User,
        PackageSource::System,
        PackageSource::All,
    ];

    pub fn flag(&self) -> Option<&'static str> {
        match self {
            PackageSource::User => Some("-3"),
            PackageSource::System => Some("-s"),
            PackageSource::All => None,
        }
    }

    pub fn label(&self, lang: crate::config::Language) -> &'static str {
        use crate::config::Language;
        match (self, lang) {
            (PackageSource::User, Language::Tr) => "Kullanıcı",
            (PackageSource::User, Language::En) => "User",
            (PackageSource::System, Language::Tr) => "Sistem",
            (PackageSource::System, Language::En) => "System",
            (PackageSource::All, Language::Tr) => "Tümü",
            (PackageSource::All, Language::En) => "All",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackageState {
    #[default]
    All,
    Enabled,
    Frozen,
}

impl PackageState {
    pub const ALL: [PackageState; 3] = [
        PackageState::All,
        PackageState::Enabled,
        PackageState::Frozen,
    ];

    pub fn flag(&self) -> Option<&'static str> {
        match self {
            PackageState::Enabled => Some("-e"),
            PackageState::Frozen => Some("-d"),
            PackageState::All => None,
        }
    }

    pub fn label(&self, lang: crate::config::Language) -> &'static str {
        use crate::config::Language;
        match (self, lang) {
            (PackageState::All, Language::Tr) => "Tümü",
            (PackageState::All, Language::En) => "All",
            (PackageState::Enabled, Language::Tr) => "Aktif",
            (PackageState::Enabled, Language::En) => "Enabled",
            (PackageState::Frozen, Language::Tr) => "Donmuş",
            (PackageState::Frozen, Language::En) => "Frozen",
        }
    }
}

pub fn list_packages_combined(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    source: PackageSource,
    state: PackageState,
) -> Result<Vec<String>, String> {
    let mut args = vec!["-s", serial, "shell", "pm", "list", "packages"];
    if let Some(f) = source.flag() {
        args.push(f);
    }
    if let Some(f) = state.flag() {
        args.push(f);
    }
    let raw = run_adb_output(cfg, base_dir, &args)?;
    let mut pkgs: Vec<String> = raw
        .lines()
        .filter_map(|l| l.trim().strip_prefix("package:"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    pkgs.sort();
    Ok(pkgs)
}

pub fn install_apk(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    apk_path: &Path,
) -> Result<String, String> {
    if !apk_path.exists() {
        return Err(format!("APK dosyası bulunamadı: {}", apk_path.display()));
    }
    let apk_str = apk_path.to_string_lossy();
    run_adb_output(cfg, base_dir, &["-s", serial, "install", "-r", &apk_str])
}

pub fn uninstall_package(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    package: &str,
) -> Result<String, String> {
    run_adb_output(cfg, base_dir, &["-s", serial, "uninstall", package])
}

pub fn force_stop_package(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    package: &str,
) -> Result<String, String> {
    run_adb_output(
        cfg,
        base_dir,
        &["-s", serial, "shell", "am", "force-stop", package],
    )
}

pub fn clear_package_data(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    package: &str,
) -> Result<String, String> {
    run_adb_output(
        cfg,
        base_dir,
        &["-s", serial, "shell", "pm", "clear", package],
    )
}

pub fn launch_package(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    package: &str,
) -> Result<String, String> {
    // Prefer resolving the launcher component and running `am start -n` (clean, no `monkey` spam).
    if let Ok(resolved) = run_adb_output(
        cfg,
        base_dir,
        &[
            "-s",
            serial,
            "shell",
            "cmd",
            "package",
            "resolve-activity",
            "--brief",
            package,
        ],
    ) {
        if let Some(component) = resolved
            .lines()
            .rev()
            .map(|l| l.trim())
            .find(|l| l.contains('/') && !l.starts_with("priority="))
        {
            if let Ok(msg) = run_adb_output(
                cfg,
                base_dir,
                &["-s", serial, "shell", "am", "start", "-n", component],
            ) {
                return Ok(if msg.is_empty() {
                    format!("Açıldı: {}", package)
                } else {
                    format!("Açıldı: {} ({})", package, component)
                });
            }
        }
    }

    // Fallback to monkey if resolve-activity didn't return a direct activity component.
    let out = run_adb_output(
        cfg,
        base_dir,
        &[
            "-s",
            serial,
            "shell",
            "monkey",
            "-p",
            package,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ],
    );
    match out {
        Ok(_) => Ok(format!("Açıldı: {}", package)),
        Err(e) if e.contains("Events injected: 1") => Ok(format!("Açıldı: {}", package)),
        Err(e) if e.contains("No activities found") => {
            Err(format!("{} uygulamasının açılabilir ekranı yok (dondurulmuş veya arka plan servisi olabilir).", package))
        }
        Err(e) => Err(e),
    }
}

pub fn freeze_package(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    package: &str,
) -> Result<String, String> {
    run_adb_output(
        cfg,
        base_dir,
        &[
            "-s",
            serial,
            "shell",
            "pm",
            "disable-user",
            "--user",
            "0",
            package,
        ],
    )
}

pub fn unfreeze_package(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    package: &str,
) -> Result<String, String> {
    // Try multiple Android unfreeze paths so apps disabled by Settings, OEMs, or other tools work too.
    let attempts: &[&[&str]] = &[
        &["-s", serial, "shell", "pm", "enable", "--user", "0", package],
        &["-s", serial, "shell", "pm", "enable", package],
        &["-s", serial, "shell", "pm", "unhide", "--user", "0", package],
        &["-s", serial, "shell", "cmd", "package", "unsuspend", "--user", "0", package],
        &["-s", serial, "shell", "pm", "default-state", "--user", "0", package],
    ];
    let mut last_err = String::new();
    for args in attempts {
        match run_adb_output(cfg, base_dir, args) {
            Ok(msg) => return Ok(msg),
            Err(e) => last_err = e,
        }
    }
    if last_err.contains("SecurityException") && last_err.contains("Shell cannot change component state") {
        // Open the app's Settings page on the phone so the user can tap Enable once.
        let uri = format!("package:{}", package);
        let _ = run_adb_output(
            cfg,
            base_dir,
            &[
                "-s",
                serial,
                "shell",
                "am",
                "start",
                "-a",
                "android.settings.APPLICATION_DETAILS_SETTINGS",
                "-d",
                &uri,
            ],
        );
        return Err(
            "Android güvenlik kuralı: Bu uygulama 'enabled=2' (sistem/ayarlar/root) ile dondurulduğu için root'suz ADB çözemez. Telefon ekranında Uygulama Bilgileri sayfası açıldı; bir kez 'Etkinleştir' dedikten sonra buradan serbestçe dondurup çözebilirsiniz."
                .to_string(),
        );
    }
    Err(last_err)
}

/// Captures a PNG screenshot from the target ADB device into `main/screenshots/`.
pub fn capture_screenshot(
    cfg: &AppConfig,
    base_dir: &Path,
    target_args: &[String],
) -> Result<std::path::PathBuf, String> {
    let mut cmd = adb_cmd(cfg, base_dir)?;
    cmd.args(target_args);
    cmd.args(["exec-out", "screencap", "-p"]);
    let out = cmd
        .output()
        .map_err(|e| format!("Ekran görüntüsü alınamadı: {}", e))?;
    if !out.status.success() || out.stdout.len() < 8 || &out.stdout[..8] != b"\x89PNG\r\n\x1a\n" {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Geçerli PNG ekran görüntüsü alınamadı (cihaz bağlı ve açık mı?).".to_string()
        } else {
            err
        });
    }
    let dir = base_dir.join("screenshots");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("screenshots klasörü oluşturulamadı: {}", e))?;
    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let path = dir.join(format!("ekran_{}.png", stamp));
    std::fs::write(&path, &out.stdout)
        .map_err(|e| format!("Ekran görüntüsü kaydedilemedi: {}", e))?;
    Ok(path)
}

#[derive(Debug, Clone, Default)]
pub struct ProcessEntry {
    pub pid: String,
    pub cpu: String,
    pub mem: String,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct DeviceSnapshot {
    pub model: String,
    pub brand: String,
    pub android_version: String,
    pub sdk: String,
    pub cpu_abi: String,
    pub battery_level: String,
    pub battery_temp: String,
    pub ram_total_mb: u64,
    pub ram_avail_mb: u64,
    pub foreground_app: String,
    pub gpu_info: String,
    pub storage_info: String,
    pub display_info: String,
    pub uptime_info: String,
    pub processes: Vec<ProcessEntry>,
}

fn parse_meminfo_kb(raw: &str, key: &str) -> u64 {
    raw.lines()
        .find(|l| l.starts_with(key))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|n| n.parse::<u64>().ok())
        .unwrap_or(0)
}

pub fn get_device_snapshot(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
) -> Result<DeviceSnapshot, String> {
    let prop = |name: &str| {
        run_adb_output(cfg, base_dir, &["-s", serial, "shell", "getprop", name])
            .unwrap_or_default()
    };
    let model = prop("ro.product.model");
    let brand = prop("ro.product.brand");
    let android_version = prop("ro.build.version.release");
    let sdk = prop("ro.build.version.sdk");
    let cpu_abi = prop("ro.product.cpu.abi");

    let mem_raw = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "cat", "/proc/meminfo"])
        .unwrap_or_default();
    let ram_total_mb = parse_meminfo_kb(&mem_raw, "MemTotal:") / 1024;
    let ram_avail_mb = parse_meminfo_kb(&mem_raw, "MemAvailable:") / 1024;

    let bat_raw =
        run_adb_output(cfg, base_dir, &["-s", serial, "shell", "dumpsys", "battery"])
            .unwrap_or_default();
    let mut battery_level = String::from("—");
    let mut battery_temp = String::from("—");
    for line in bat_raw.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("level:") {
            battery_level = format!("{}%", v.trim());
        } else if let Some(v) = t.strip_prefix("temperature:") {
            if let Ok(raw_t) = v.trim().parse::<f32>() {
                battery_temp = format!("{:.1} °C", raw_t / 10.0);
            }
        }
    }

    let act_raw = run_adb_output(
        cfg,
        base_dir,
        &["-s", serial, "shell", "dumpsys", "activity", "activities"],
    )
    .unwrap_or_default();
    let foreground_app = act_raw
        .lines()
        .find(|l| {
            l.contains("topResumedActivity=")
                || l.contains("mResumedActivity:")
                || l.contains("ResumedActivity:")
        })
        .map(|l| l.trim().to_string())
        .unwrap_or_else(|| "—".to_string());

    let read_gpu = |use_su: bool| -> String {
        let busy = if use_su {
            run_adb_output(
                cfg,
                base_dir,
                &[
                    "-s",
                    serial,
                    "shell",
                    "su",
                    "-c",
                    "cat /sys/class/kgsl/kgsl-3d0/gpu_busy_percentage",
                ],
            )
        } else {
            run_adb_output(
                cfg,
                base_dir,
                &[
                    "-s",
                    serial,
                    "shell",
                    "cat",
                    "/sys/class/kgsl/kgsl-3d0/gpu_busy_percentage",
                ],
            )
        }
        .unwrap_or_default();
        let b = busy.trim();
        if b.is_empty() || b.to_lowercase().contains("denied") || b.to_lowercase().contains("no such") {
            return String::new();
        }
        let freq_raw = if use_su {
            run_adb_output(
                cfg,
                base_dir,
                &[
                    "-s",
                    serial,
                    "shell",
                    "su",
                    "-c",
                    "cat /sys/class/kgsl/kgsl-3d0/devfreq/cur_freq",
                ],
            )
            .unwrap_or_default()
        } else {
            String::new()
        };
        if let Ok(hz) = freq_raw.trim().parse::<u64>() {
            if hz > 0 {
                let mhz = hz / 1_000_000;
                let max_raw = if use_su {
                    run_adb_output(
                        cfg,
                        base_dir,
                        &[
                            "-s",
                            serial,
                            "shell",
                            "su",
                            "-c",
                            "cat /sys/class/kgsl/kgsl-3d0/devfreq/max_freq",
                        ],
                    )
                    .unwrap_or_default()
                } else {
                    String::new()
                };
                if let Ok(max_hz) = max_raw.trim().parse::<u64>() {
                    if max_hz > 0 {
                        let max_mhz = max_hz / 1_000_000;
                        let pct_num: f32 = b.trim_end_matches('%').trim().parse().unwrap_or(0.0);
                        let peak_pct = pct_num * (hz as f32 / max_hz as f32);
                        return format!(
                            "{} @ {}/{} MHz (~{:.0}% max)",
                            b, mhz, max_mhz, peak_pct
                        );
                    }
                }
                return format!("{} ({} MHz)", b, mhz);
            }
        }
        b.to_string()
    };

    let mut gpu_info = read_gpu(false);
    if gpu_info.is_empty() {
        gpu_info = read_gpu(true);
    }
    if gpu_info.is_empty() {
        gpu_info = "Root/vendor erişimi gerektirir".to_string();
    }

    let top_raw = run_adb_output(
        cfg,
        base_dir,
        &["-s", serial, "shell", "top", "-b", "-n", "1", "-m", "18"],
    )
    .unwrap_or_default();
    let mut processes = Vec::new();
    let mut in_table = false;
    for line in top_raw.lines() {
        let t = line.trim();
        if t.starts_with("PID ") {
            in_table = true;
            continue;
        }
        if !in_table || t.is_empty() {
            continue;
        }
        let cols: Vec<&str> = t.split_whitespace().collect();
        if cols.len() >= 12 {
            processes.push(ProcessEntry {
                pid: cols[0].to_string(),
                cpu: cols[8].to_string(),
                mem: cols[9].to_string(),
                name: cols[11..].join(" "),
            });
        }
    }

    let storage_raw = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "df", "-h", "/data"])
        .unwrap_or_default();
    let storage_info = storage_raw
        .lines()
        .nth(1)
        .map(|l| {
            let c: Vec<&str> = l.split_whitespace().collect();
            if c.len() >= 5 {
                format!("{} / {} ({})", c[2], c[1], c[4])
            } else {
                l.trim().to_string()
            }
        })
        .unwrap_or_else(|| "—".to_string());

    let size_raw = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "wm", "size"])
        .unwrap_or_default();
    let dens_raw = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "wm", "density"])
        .unwrap_or_default();
    let sz = size_raw.lines().last().unwrap_or("").trim().replace("Physical size: ", "").replace("Override size: ", "");
    let dn = dens_raw.lines().last().unwrap_or("").trim().replace("Physical density: ", "").replace("Override density: ", "");
    let display_info = if sz.is_empty() {
        "—".to_string()
    } else if dn.is_empty() {
        sz
    } else {
        format!("{} @ {} dpi", sz, dn)
    };

    let uptime_raw = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "uptime", "-p"])
        .unwrap_or_default();
    let uptime_info = if uptime_raw.trim().is_empty() {
        "—".to_string()
    } else {
        uptime_raw.trim().to_string()
    };

    Ok(DeviceSnapshot {
        model,
        brand,
        android_version,
        sdk,
        cpu_abi,
        battery_level,
        battery_temp,
        ram_total_mb,
        ram_avail_mb,
        foreground_app,
        gpu_info,
        storage_info,
        display_info,
        uptime_info,
        processes,
    })
}

pub fn pull_package_apk(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    package: &str,
    dest_file: &Path,
) -> Result<String, String> {
    let raw = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "pm", "path", package])?;
    let remote = raw
        .lines()
        .find_map(|l| l.trim().strip_prefix("package:"))
        .ok_or_else(|| format!("APK yolu bulunamadı: {}", package))?
        .trim();
    let dest = dest_file.to_string_lossy();
    run_adb_output(cfg, base_dir, &["-s", serial, "pull", remote, &dest])
        .map(|_| format!("APK yedeklendi: {}", dest))
}

pub fn push_file_to_device(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    local_file: &Path,
    remote_dir: &str,
) -> Result<String, String> {
    let target = if remote_dir.trim().is_empty() {
        "/sdcard/Download/"
    } else {
        remote_dir.trim()
    };
    let local_s = local_file.to_string_lossy();
    run_adb_output(cfg, base_dir, &["-s", serial, "push", &local_s, target])
        .map(|_| format!("Gönderildi: {} -> {}", local_file.display(), target))
}

pub fn read_logcat_tail(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    lines: u32,
) -> Result<String, String> {
    let n = lines.to_string();
    run_adb_output(cfg, base_dir, &["-s", serial, "logcat", "-d", "-t", &n])
}

pub fn run_device_toggle(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    cmd: &str,
) -> Result<String, String> {
    let args: Vec<&str> = match cmd {
        "wifi_on" => vec!["-s", serial, "shell", "svc", "wifi", "enable"],
        "wifi_off" => vec!["-s", serial, "shell", "svc", "wifi", "disable"],
        "bt_on" => vec!["-s", serial, "shell", "svc", "bluetooth", "enable"],
        "bt_off" => vec!["-s", serial, "shell", "svc", "bluetooth", "disable"],
        "airplane_on" => vec!["-s", serial, "shell", "cmd", "connectivity", "airplane-mode", "enable"],
        "airplane_off" => vec!["-s", serial, "shell", "cmd", "connectivity", "airplane-mode", "disable"],
        _ => return Err(format!("Bilinmeyen anahtar: {}", cmd)),
    };
    run_adb_output(cfg, base_dir, &args).map(|_| format!("Uygulandı: {}", cmd))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ProfileKind;

    #[test]
    fn resolves_adb_target_for_profile_kinds() {
        assert_eq!(profile_adb_target(&ProfileKind::Usb, "", 0, ""), vec!["-d"]);
        assert_eq!(
            profile_adb_target(&ProfileKind::TcpIp, "192.168.1.21", 0, ""),
            vec!["-s", "192.168.1.21:5555"]
        );
        assert_eq!(
            profile_adb_target(&ProfileKind::TcpIp, "192.168.1.5", 8899, ""),
            vec!["-s", "192.168.1.5:8899"]
        );
        assert_eq!(
            profile_adb_target(&ProfileKind::Serial, "", 0, "2f069f5f"),
            vec!["-s", "2f069f5f"]
        );
    }

    #[test]
    fn package_source_and_state_flags() {
        assert_eq!(PackageSource::User.flag(), Some("-3"));
        assert_eq!(PackageSource::System.flag(), Some("-s"));
        assert_eq!(PackageSource::All.flag(), None);
        assert_eq!(PackageState::Enabled.flag(), Some("-e"));
        assert_eq!(PackageState::Frozen.flag(), Some("-d"));
        assert_eq!(PackageState::All.flag(), None);
    }
}

/// Resolves the ADB target flag argument (`-d`, `-s <serial>`, or `-s <ip:port>`) for a profile.
pub fn profile_adb_target(kind: &crate::config::ProfileKind, ip: &str, port: u16, serial: &str) -> Vec<String> {
    match kind {
        crate::config::ProfileKind::Usb => vec!["-d".to_string()],
        crate::config::ProfileKind::TcpIp => {
            let ip = ip.trim();
            if ip.is_empty() {
                vec![]
            } else if ip.contains(':') {
                vec!["-s".to_string(), ip.to_string()]
            } else {
                let p = if port == 0 { 5555 } else { port };
                vec!["-s".to_string(), format!("{}:{}", ip, p)]
            }
        }
        crate::config::ProfileKind::Serial => {
            let s = serial.trim();
            if s.is_empty() {
                vec![]
            } else {
                vec!["-s".to_string(), s.to_string()]
            }
        }
        _ => vec![],
    }
}

pub fn connect_tcpip(
    cfg: &AppConfig,
    base_dir: &Path,
    ip: &str,
    port: u16,
) -> Result<String, String> {
    let ip = ip.trim();
    if ip.is_empty() {
        return Err("IP adresi boş.".to_string());
    }
    let target = if ip.contains(':') {
        ip.to_string()
    } else {
        let p = if port == 0 { 5555 } else { port };
        format!("{}:{}", ip, p)
    };
    run_adb_output(cfg, base_dir, &["connect", &target])
}

pub fn run_device_power_action(
    cfg: &AppConfig,
    base_dir: &Path,
    target_args: &[String],
    action: &str,
) -> Result<String, String> {
    let mut args: Vec<&str> = target_args.iter().map(|s| s.as_str()).collect();
    match action {
        "wake" => args.extend_from_slice(&["shell", "input", "keyevent", "224"]),
        "reboot" => args.extend_from_slice(&["reboot"]),
        "recovery" => args.extend_from_slice(&["reboot", "recovery"]),
        "bootloader" => args.extend_from_slice(&["reboot", "bootloader"]),
        "power_off" => args.extend_from_slice(&["shell", "reboot", "-p"]),
        "screen_toggle" => args.extend_from_slice(&["shell", "input", "keyevent", "26"]),
        "disconnect" => {
            if target_args.len() == 2 && target_args[0] == "-s" {
                return run_adb_output(cfg, base_dir, &["disconnect", &target_args[1]]);
            }
            return run_adb_output(cfg, base_dir, &["disconnect"]);
        }
        _ => return Err(format!("Bilinmeyen cihaz komutu: {}", action)),
    }
    run_adb_output(cfg, base_dir, &args).map(|msg| {
        if msg.is_empty() {
            format!("Komut gönderildi: {}", action)
        } else {
            msg
        }
    })
}

fn is_valid_package_name(pkg: &str) -> bool {
    !pkg.is_empty()
        && pkg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

/// Installs a Magisk/KernelSU `/data/adb/service.d/` script that keeps Wi-Fi ADB enabled
/// on the given port after every reboot (requires root).
pub fn install_wifi_adb_boot_script(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    port: u16,
) -> Result<String, String> {
    if port < 1024 {
        return Err("Port 1024–65535 arasında olmalıdır (örn. 5555 veya 8899).".to_string());
    }
    let check = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "command -v su"])
        .unwrap_or_default();
    if check.trim().is_empty() {
        return Err(
            "Bu cihazda root (su) bulunamadı. Root'suz TV için tvQuickActions / Launch on Boot, telefon için MacroDroid / Tasker kullanın."
                .to_string(),
        );
    }
    let path = format!("/data/adb/service.d/adb_wifi_{}_BOOT.sh", port);
    let script = format!(
        "mkdir -p /data/adb/service.d && printf '#!/system/bin/sh\\nsetprop service.adb.tcp.port {}\\nstop adbd\\nstart adbd\\n' > {} && chmod 755 {}",
        port, path, path
    );
    let cmd = format!("su -c \"{}\"", script);
    let _ = run_adb_output(cfg, base_dir, &["-s", serial, "shell", &cmd])?;
    Ok(format!("Kalıcı Wi-Fi ADB ({}) kuruldu: {}", port, path))
}

/// Removes the persistent Wi-Fi ADB boot script for `port` (requires root).
pub fn remove_wifi_adb_boot_script(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    port: u16,
) -> Result<String, String> {
    let check = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "command -v su"])
        .unwrap_or_default();
    if check.trim().is_empty() {
        return Err(
            "Bu cihazda root (su) bulunamadı. Root'suz TV için tvQuickActions / Launch on Boot, telefon için MacroDroid / Tasker kullanın."
                .to_string(),
        );
    }
    let path = format!("/data/adb/service.d/adb_wifi_{}_BOOT.sh", port);
    let cmd = format!("su -c \"rm -f {}\"", path);
    let _ = run_adb_output(cfg, base_dir, &["-s", serial, "shell", &cmd])?;
    Ok(format!("Kalıcı Wi-Fi ADB ({}) kaldırıldı.", port))
}

/// Installs a Magisk/KernelSU `/data/adb/service.d/` script that auto-launches `pkg`
/// after Android finishes booting (requires root).
/// Runs in the background so Magisk `service.d` is never blocked, waits for `sys.boot_completed`
/// plus launcher settle time, resolves the main activity for `am start --user 0`,
/// and writes a tiny diagnostic line to `/data/local/tmp/haytool_autostart.log`.
pub fn install_app_boot_script(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    pkg: &str,
) -> Result<String, String> {
    if !is_valid_package_name(pkg) {
        return Err(format!("Geçersiz paket adı: {}", pkg));
    }
    let check = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "command -v su"])
        .unwrap_or_default();
    if check.trim().is_empty() {
        return Err(
            "Bu cihazda root (su) bulunamadı. Root'suz TV için tvQuickActions / Launch on Boot, telefon için MacroDroid / Tasker kullanın."
                .to_string(),
        );
    }
    let path = format!("/data/adb/service.d/haytool_autostart_{}.sh", pkg);
    let script_body = format!(
        "#!/system/bin/sh\n\
        (\n\
          while [ \"$(getprop sys.boot_completed)\" != \"1\" ]; do sleep 2; done\n\
          # Wait until user unlocks screen (FBE CE storage ready) so user apps are visible\n\
          TRIES=0\n\
          while [ \"$TRIES\" -lt 120 ]; do\n\
            ACT=$(cmd package resolve-activity --brief {pkg} 2>/dev/null | tail -n 1)\n\
            if [ -n \"$ACT\" ] && echo \"$ACT\" | grep -q \"/\"; then\n\
              sleep 2\n\
              am start --user 0 -n \"$ACT\" >>/data/local/tmp/haytool_autostart.log 2>&1\n\
              echo \"$(date): started {pkg} ($ACT)\" >>/data/local/tmp/haytool_autostart.log\n\
              exit 0\n\
            fi\n\
            TRIES=$((TRIES + 1))\n\
            sleep 3\n\
          done\n\
          echo \"$(date): timeout waiting for {pkg} unlock/activity\" >>/data/local/tmp/haytool_autostart.log\n\
        ) &\n",
        pkg = pkg
    );
    // Write safely via base64 so no shell quoting issues ever corrupt the script
    let cmd = format!(
        "mkdir -p /data/adb/service.d && cat <<'HAYTOOL_EOF' > {path}\n{body}HAYTOOL_EOF\nchmod 755 {path}",
        path = path,
        body = script_body
    );
    let su_cmd = format!("su -c '{}'", cmd.replace('\'', "'\\''"));
    let _ = run_adb_output(cfg, base_dir, &["-s", serial, "shell", &su_cmd])?;
    Ok(format!("Açılışta otomatik başlatma kuruldu: {}", pkg))
}

/// Removes the auto-launch boot script for `pkg` (requires root).
pub fn remove_app_boot_script(
    cfg: &AppConfig,
    base_dir: &Path,
    serial: &str,
    pkg: &str,
) -> Result<String, String> {
    if !is_valid_package_name(pkg) {
        return Err(format!("Geçersiz paket adı: {}", pkg));
    }
    let check = run_adb_output(cfg, base_dir, &["-s", serial, "shell", "command -v su"])
        .unwrap_or_default();
    if check.trim().is_empty() {
        return Err(
            "Bu cihazda root (su) bulunamadı. Root'suz TV için tvQuickActions / Launch on Boot, telefon için MacroDroid / Tasker kullanın."
                .to_string(),
        );
    }
    let path = format!("/data/adb/service.d/haytool_autostart_{}.sh", pkg);
    let cmd = format!("su -c \"rm -f {}\"", path);
    let _ = run_adb_output(cfg, base_dir, &["-s", serial, "shell", &cmd])?;
    Ok(format!("Açılışta otomatik başlatma kaldırıldı: {}", pkg))
}
