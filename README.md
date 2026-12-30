<p align="center">
  <img src="icons/icons8.ico" alt="HaYTooL Scrcpy" width="72" />
</p>

<h1 align="center">Scrcpy HaYTooL</h1>

<p align="center">
  <img src="assets/badges/version.svg" alt="Version v1.1.0" />
  <img src="assets/badges/platform.svg" alt="Windows 10/11" />
  <img src="assets/badges/rust.svg" alt="Built with Rust" />
  <img src="assets/badges/license.svg" alt="Apache-2.0 License" />
</p>

<p align="center">
  <a href="#english"><img src="assets/badges/flag-en.svg" alt="EN" /> <strong>English</strong></a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <a href="#türkçe"><img src="assets/badges/flag-tr.svg" alt="TR" /> <strong>Türkçe</strong></a>
</p>

![Scrcpy HaYTooL Animated Preview (EN)](./assets/badges/demo-en.svg)

---

## <a id="english"></a><img src="assets/badges/flag-en.svg" alt="EN" /> English

A lightweight Rust launcher and settings manager for **scrcpy** on Windows 10/11.

### What It Solves
- **Single taskbar icon grouping (`AppUserModelID`):** Pin `Scrcpy-HaYTooL.exe` once. Left-click opens your default device, right-click opens your selected device profiles, `Settings (Scrcpy HaYTooL)`, and `Restart ADB` — all grouped cleanly under the same taskbar icon instead of spawning separate ungrouped apps.
- **Zero CMD windows:** Launches `scrcpy.exe` completely silently (`CREATE_NO_WINDOW`). Enable **Debug CMD Window** per profile when you want live console logs.
- **Choose visible Jump List profiles:** Toggle any profile on or off directly from the sidebar checkbox.
- **Native Rust scrcpy updater:** No `.ps1` required at runtime. Downloads the latest `Genymobile/scrcpy` Windows release directly from GitHub into `main/bin/scrcpy/`.
- **6 themes & modern rounded UI (`Segoe UI`):** `System`, `Dark`, `Light`, `YouTube`, `Discord`, and `Matrix` with segmented pill tabs, toggle chips, icon profile cards, and automatic state persistence in `HaYTooL-Scrcpy.json`.
- **Monitor & Audio Output Automation (Zero external tools required):**
  - Built-in Windows monitor detector (`EnumDisplayMonitors`) — click a monitor button to auto-fill `Window X`, `Window Y`, and `--fullscreen`.
  - Pre-launch / post-exit automation hooks (`DisplaySwitch.exe` extend/keep-open presets built in, plus optional `MultiMonitorTool.exe` support for 3+ monitors).
  - **Native per-app audio output routing:** Uses Microsoft's official `windows` crate (`IMMDeviceEnumerator` + `AudioPolicyConfig`) to list all playback devices and route **only `scrcpy.exe`'s audio** to your chosen monitor/headset without changing Windows default (optional `SoundVolumeView.exe` advanced hooks also supported).
- **Local network ADB scanner & auto-connect:** Scans your `/24` LAN for open ADB ports (`5555` + custom port), auto-connects listed Wi-Fi profiles on startup, and enables `--kill-adb-on-close` by default for new profiles.
- **Built-in APK, Task Manager & Hardware Monitor (ADB):** Equal-width KPI cards (`Device`, `RAM`, `Battery & Uptime`, `GPU`, `Storage & Display`), running process list (`top`), install/backup APKs (`adb pull`), push files (`adb push`), `Logcat` viewer, quick `Wi-Fi / BT / Airplane` toggles, combined Source + State filters, freeze/unfreeze, uninstall, and PNG screenshots.
- **Root Boot Scripts (`service.d` — Root Required):** Keep a fixed Wi-Fi ADB port active across reboots (`adb_wifi_<port>_BOOT.sh`) and auto-launch any selected app on boot (`am start --user 0`, waits for first unlock on FBE-encrypted phones).
  > **Note for unrooted devices (Phones & Android TVs):** Android restricts `/data/adb/service.d/` to rooted devices (`Magisk` / `KernelSU`). On unrooted devices, boot auto-launch cannot be added directly over ADB — use apps like **tvQuickActions** / **Launch on Boot** on Android TV, or **MacroDroid** / **Tasker** on phones.
- **Bilingual UI (EN / TR)** with flag buttons and hover tooltips on every control.

> **Note on Jump List grouping:** Windows 11 restricts `ICustomDestinationList::AppendCategory` for non-file-handler executables (`0x80070005`). Items are registered via `AddUserTasks` and sorted by group name under **Tasks**.

> **Note on scrcpy binaries:** This repository does **not** bundle `scrcpy` binaries or personal `HaYTooL-Scrcpy.json` configs. Click **Update scrcpy** inside `settings.exe` to fetch the latest official build.

### Repository Structure
- `src/` — Rust Cargo workspace (`crates/core`, `crates/launcher`, `crates/settings`).
- `icons/` — Application & device profile icons.
- `assets/badges/` — Self-hosted SVG badges, flag icons, and animated previews.
- Releases provide Windows portable ZIP, Windows Setup installer (`.exe`), Linux `.AppImage` (with latest `scrcpy` bundled), and `SHA256SUMS.txt`.

### Build
```powershell
cd src
cargo build --release
```

### Credits
Special thanks to **[Genymobile/scrcpy](https://github.com/Genymobile/scrcpy)** for the amazing open-source Android screen mirroring tool.
- Official repo: https://github.com/Genymobile/scrcpy
- Official documentation: https://github.com/Genymobile/scrcpy/tree/master/doc
- More apps by HaYTooL: https://haytokoraz.github.io/

---

## <a id="türkçe"></a><img src="assets/badges/flag-tr.svg" alt="TR" /> Türkçe

![Scrcpy HaYTooL Animasyonlu Önizleme (TR)](./assets/badges/demo-tr.svg)

Windows 10/11 için hafif, Rust ile geliştirilmiş **scrcpy** başlatıcısı ve ayar yöneticisi.

### Uygulamanın Amacı
- **Tek görev çubuğu simgesiyle gruplama (`AppUserModelID`):** `Scrcpy-HaYTooL.exe` dosyasını görev çubuğuna bir kez sabitleyin. Sol tık varsayılan cihazı açar; sağ tık seçili cihaz profillerini, `Ayarlar (Scrcpy HaYTooL)` ve `ADB Yeniden Başlat` araçlarını aynı simge altında toplar.
- **CMD penceresi yok:** `scrcpy.exe` varsayılan olarak konsolsuz (`CREATE_NO_WINDOW`) açılır. Hata ayıklamak için profil ayarlarından **Debug CMD Penceresi** seçeneğini açabilirsiniz.
- **Sağ tık profil seçimi:** Sol paneldeki kutucuklarla hangi cihazların Jump List'te görüneceğini tek tıkla belirleyin.
- **PS1'siz yerel scrcpy güncelleyici:** Çalışma zamanında `.ps1` gerektirmez; en güncel `Genymobile/scrcpy` Windows sürümünü doğrudan GitHub'dan `main/bin/scrcpy/` içine indirir.
- **6 tema ve modern yuvarlatılmış arayüz (`Segoe UI`):** `Sistem`, `Koyu`, `Açık`, `YouTube`, `Discord` ve `Matrix` temaları; segmented pill sekmeler, toggle chip'ler, ikonlu profil kartları ve `HaYTooL-Scrcpy.json` içinde otomatik ayar kaydı.
- **Monitör ve Ses Çıkışı Otomasyonu (Ek araç gerektirmez):**
  - Yerleşik Windows monitör algılayıcı (`EnumDisplayMonitors`) — bir monitöre tıklayınca `Window X`, `Window Y` ve `--fullscreen` otomatik dolar.
  - Açılış öncesi / kapanış sonrası otomasyon (`DisplaySwitch.exe` **Ekranı Genişlet + Kapat** ve **Açık Kalsın** hazır butonları; 3+ monitör için `MultiMonitorTool.exe` desteği).
  - **Ek araçsız sadece `scrcpy` ses yönlendirme:** Microsoft'un resmi `windows` kütüphanesiyle tüm ses çıkışlarını listeler ve Windows varsayılanına dokunmadan **yalnızca `scrcpy.exe` sesini** seçtiğiniz monitöre/kulaklığa gönderir (isteğe bağlı `SoundVolumeView.exe` gelişmiş komutları da desteklenir).
- **Yerel ağ ADB taraması ve otomatik bağlantı:** Aynı ağdaki açık ADB portlarını (`5555` + seçili port) tarar, kayıtlı Wi-Fi profillerine açılışta otomatik bağlanır ve yeni profillerde `--kill-adb-on-close` varsayılan olarak açıktır.
- **ADB APK, Görev Yöneticisi ve Donanım İzleme:** Eşit boyutlu KPI kartları (`Cihaz`, `RAM`, `Pil & Uptime`, `GPU`, `Depolama & Ekran`), çalışan süreç listesi (`top`), APK yükleme/yedekleme (`adb pull`), dosya gönderme (`adb push`), `Logcat` görüntüleyici, `Wi-Fi / BT / Uçak` hızlı kontrolleri, Kaynak + Durum birleşik filtre, **dondurma/çözme**, onaylı kaldırma ve ekran görüntüsü alma.
- **Root Başlangıç Betikleri (`service.d` — Root Gerektirir):** Yeniden başlatma sonrasında sabit Wi-Fi ADB portunu korur (`adb_wifi_<port>_BOOT.sh`) ve seçtiğiniz uygulamayı açılışta otomatik başlatır (ekran kilidi olan telefonlarda kilidi açtığınız an `am start --user 0` ile açılır).
  > **Root'suz cihazlar (Telefon ve Android TV) için not:** `/data/adb/service.d/` klasörü yalnızca root'lu (`Magisk` / `KernelSU`) cihazlarda çalışır. Root'suz telefon veya Android TV'lere doğrudan ADB üzerinden açılış uygulaması eklenemez; TV için **tvQuickActions** / **Launch on Boot**, telefon için **MacroDroid** / **Tasker** kullanın.
- **Türkçe / İngilizce bayraklı dil desteği** ve tüm kontrollerde hover ipuçları.

> **Jump List gruplama notu:** Windows 11, dosya ilişkilendirmesi olmayan uygulamalarda `AppendCategory` çağrısını `0x80070005` ile engellediği için profiller `AddUserTasks` altında **Grup** adına göre bir arada sıralanır.

> **scrcpy dosyaları hakkında:** Bu repoda `scrcpy` ikili dosyaları ve kişisel `HaYTooL-Scrcpy.json` ayarlarınız **tutulmaz**. `settings.exe` içindeki **scrcpy Güncelle** düğmesi son sürümü otomatik indirir.

### Derleme
```powershell
cd src
cargo build --release
```

### Teşekkürler
Harika açık kaynak Android ekran yansıtma aracı için **[Genymobile/scrcpy](https://github.com/Genymobile/scrcpy)** ekibine teşekkürler.
- Resmi repo: https://github.com/Genymobile/scrcpy
- Resmi belgeler: https://github.com/Genymobile/scrcpy/tree/master/doc
- Diğer HaYTooL uygulamaları: https://haytokoraz.github.io/
