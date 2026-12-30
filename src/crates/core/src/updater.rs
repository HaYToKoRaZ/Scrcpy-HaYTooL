use crate::config::AppConfig;
use crate::runner::{get_scrcpy_version, scrcpy_dir_path};
use serde::Deserialize;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use zip::ZipArchive;

const GITHUB_LATEST_URL: &str = "https://api.github.com/repos/Genymobile/scrcpy/releases/latest";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct AppUpdateInfo {
    pub current: String,
    pub latest: String,
    pub url: String,
    pub has_update: bool,
}

#[derive(Debug, Deserialize)]
struct ReleaseInfo {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    assets: Vec<ReleaseAsset>,
}

/// Checks GitHub Releases for a newer version of HaYTooL-Scrcpy itself.
pub fn check_app_update(repo: &str) -> Result<AppUpdateInfo, String> {
    let repo = repo.trim().trim_matches('/');
    if repo.is_empty() || !repo.contains('/') {
        return Err("Geçersiz GitHub repo adı.".to_string());
    }
    let url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let resp = ureq::get(&url)
        .set("User-Agent", "HaYTooL-Scrcpy-Updater")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Uygulama sürümü kontrol edilemedi: {}", e))?;
    let rel: ReleaseInfo = resp
        .into_json()
        .map_err(|e| format!("Release JSON ayrıştırılamadı: {}", e))?;
    let latest = rel.tag_name.trim().trim_start_matches('v').to_string();
    let has_update = !latest.is_empty() && latest != APP_VERSION;
    Ok(AppUpdateInfo {
        current: APP_VERSION.to_string(),
        latest,
        url: rel.html_url,
        has_update,
    })
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Clone)]
pub enum UpdateResult {
    AlreadyUpToDate(String),
    Updated { from: String, to: String },
}

/// Checks GitHub Releases for `Genymobile/scrcpy`, downloads the Windows 64-bit
/// zip archive if a newer version exists, and extracts it into `scrcpy_dir`.
/// Replaces the external `update-scrcpy.ps1` script natively in Rust.
pub fn update_scrcpy_native(
    cfg: &AppConfig,
    base_dir: &Path,
    on_progress: impl Fn(&str),
) -> Result<UpdateResult, String> {
    on_progress("GitHub sürümü kontrol ediliyor...");

    let resp = ureq::get(GITHUB_LATEST_URL)
        .set("User-Agent", "HaYTooL-Scrcpy-Updater")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub bağlantısı başarısız: {}", e))?;

    let release: ReleaseInfo = resp
        .into_json()
        .map_err(|e| format!("Sürüm bilgisi ayrıştırılamadı: {}", e))?;

    let latest_tag = release.tag_name.trim().to_string();
    let latest_num = latest_tag.trim_start_matches('v');
    let current_raw = get_scrcpy_version(cfg, base_dir);
    if current_raw.contains(latest_num) {
        return Ok(UpdateResult::AlreadyUpToDate(latest_tag));
    }

    let asset = release
        .assets
        .iter()
        .find(|a| a.name.starts_with("scrcpy-win64-") && a.name.ends_with(".zip"))
        .ok_or_else(|| "Windows 64-bit zip paketi release içinde bulunamadı.".to_string())?;

    on_progress(&format!("İndiriliyor: {} ...", asset.name));

    let dl_resp = ureq::get(&asset.browser_download_url)
        .set("User-Agent", "HaYTooL-Scrcpy-Updater")
        .call()
        .map_err(|e| format!("İndirme hatası: {}", e))?;

    const MAX_ZIP_BYTES: u64 = 150 * 1024 * 1024;
    let mut bytes = Vec::new();
    dl_resp
        .into_reader()
        .take(MAX_ZIP_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("İndirilen veri okunamadı: {}", e))?;
    if bytes.len() as u64 >= MAX_ZIP_BYTES {
        return Err("İndirilen arşiv güvenlik sınırını (150 MB) aştı.".to_string());
    }

    let target_dir = scrcpy_dir_path(cfg, base_dir);
    let temp_dir = target_dir.with_file_name("scrcpy_update_tmp");
    if temp_dir.exists() {
        let _ = fs::remove_dir_all(&temp_dir);
    }
    fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Geçici klasör oluşturulamadı: {}", e))?;

    on_progress("Arşiv çıkartılıyor...");

    let cursor = io::Cursor::new(bytes);
    let mut archive =
        ZipArchive::new(cursor).map_err(|e| format!("Zip arşivi açılamadı: {}", e))?;

    // Extract stripping the top-level `scrcpy-win64-vX.Y.Z/` directory.
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Zip girdisi okunamadı: {}", e))?;
        let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let mut comps = enclosed.components();
        // Drop top-level folder component
        comps.next();
        let rel = comps.as_path();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let out_path = temp_dir.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)
                .map_err(|e| format!("Klasör oluşturulamadı: {}", e))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Alt klasör oluşturulamadı: {}", e))?;
            }
            let mut outfile = File::create(&out_path)
                .map_err(|e| format!("Dosya yazılamadı ({}): {}", out_path.display(), e))?;
            io::copy(&mut entry, &mut outfile)
                .map_err(|e| format!("Dosya çıkartılamadı: {}", e))?;
        }
    }

    on_progress("Dosyalar güncelleniyor...");
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Hedef klasör oluşturulamadı: {}", e))?;
    copy_dir_recursive(&temp_dir, &target_dir)?;
    let _ = fs::remove_dir_all(&temp_dir);

    Ok(UpdateResult::Updated {
        from: current_raw,
        to: latest_tag,
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    for entry in fs::read_dir(src).map_err(|e| format!("Klasör okunamadı: {}", e))? {
        let entry = entry.map_err(|e| format!("Girdi hatası: {}", e))?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            fs::create_dir_all(&dst_path)
                .map_err(|e| format!("Hedef alt klasör oluşturulamadı: {}", e))?;
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path).map_err(|e| {
                format!(
                    "Dosya kopyalanamadı ({} — açık scrcpy penceresi varsa kapatın): {}",
                    dst_path.display(),
                    e
                )
            })?;
        }
    }
    Ok(())
}
