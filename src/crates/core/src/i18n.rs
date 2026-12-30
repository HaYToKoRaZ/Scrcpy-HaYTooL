use crate::config::Language;

/// Centralized UI & Jump List strings for Turkish (TR) and English (EN).
pub struct Texts {
    pub lang: Language,
}

impl Texts {
    pub const fn new(lang: Language) -> Self {
        Self { lang }
    }

    pub const fn pick(&self, tr: &'static str, en: &'static str) -> &'static str {
        match self.lang {
            Language::Tr => tr,
            Language::En => en,
        }
    }

    pub fn app_title(&self) -> &'static str {
        self.pick("Scrcpy HaYTooL Ayarları", "Scrcpy HaYTooL Settings")
    }

    // Tabs
    pub fn tab_profile(&self) -> &'static str {
        self.pick("⚙ Profil ve scrcpy", "⚙ Profile & scrcpy")
    }
    pub fn tab_apps(&self) -> &'static str {
        self.pick("📦 APK ve Uygulamalar (ADB)", "📦 APK & Apps (ADB)")
    }

    // Jump List
    pub fn jumplist_settings_title(&self) -> &'static str {
        self.pick("Ayarlar (Scrcpy HaYTooL)", "Settings (Scrcpy HaYTooL)")
    }
    pub fn jumplist_settings_desc(&self) -> &'static str {
        self.pick(
            "Cihaz IP, port, dil ve scrcpy başlatma seçeneklerini düzenle",
            "Edit device IP, port, language, and scrcpy launch options",
        )
    }
    pub fn jumplist_adb_reset_title(&self) -> &'static str {
        self.pick("ADB Yeniden Başlat", "Restart ADB")
    }
    pub fn jumplist_adb_reset_desc(&self) -> &'static str {
        self.pick(
            "adb disconnect ve adb kill-server çalıştır",
            "Run adb disconnect and adb kill-server",
        )
    }

    // Top bar
    pub fn btn_save(&self) -> &'static str {
        self.pick("Kaydet + Jump List", "Save + Jump List")
    }
    pub fn btn_save_dirty(&self) -> &'static str {
        self.pick("Kaydet + Jump List *", "Save + Jump List *")
    }
    pub fn tip_save(&self) -> &'static str {
        self.pick(
            "Ayarları config.json dosyasına kaydeder ve görev çubuğu sağ tık menüsünü günceller. (Ctrl+S)",
            "Saves changes to config.json and refreshes the taskbar right-click Jump List. (Ctrl+S)",
        )
    }
    pub fn btn_test_launch(&self) -> &'static str {
        self.pick("▶ Başlat", "▶ Launch")
    }
    pub fn tip_test_launch(&self) -> &'static str {
        self.pick(
            "Seçili profili mevcut ayarlarla hemen başlatır.",
            "Launches the selected profile immediately with current settings.",
        )
    }
    pub fn btn_adb_reset(&self) -> &'static str {
        self.pick("ADB Sıfırla", "Restart ADB")
    }
    pub fn tip_adb_reset(&self) -> &'static str {
        self.pick(
            "adb disconnect ve adb kill-server çalıştırarak takılı bağlantıları temizler.",
            "Runs adb disconnect and adb kill-server to clear stuck device connections.",
        )
    }
    pub fn btn_update(&self) -> &'static str {
        self.pick("scrcpy Güncelle", "Update scrcpy")
    }
    pub fn tip_update(&self) -> &'static str {
        self.pick(
            "Betik (.ps1) olmadan doğrudan GitHub Releases üzerinden en güncel scrcpy sürümünü indirip kurar.",
            "Downloads and installs the latest scrcpy release directly from GitHub without any .ps1 script.",
        )
    }
    pub fn btn_folder(&self) -> &'static str {
        self.pick("Klasör", "Folder")
    }
    pub fn tip_folder(&self) -> &'static str {
        self.pick(
            "Uygulamanın main klasörünü Dosya Gezgini'nde açar.",
            "Opens the application main folder in File Explorer.",
        )
    }
    pub fn tip_theme(&self) -> &'static str {
        self.pick(
            "Arayüz temasını Sistem ayarına, Koyu veya Açık moda ayarlar.",
            "Switches the UI theme between System preference, Dark, or Light.",
        )
    }
    pub fn tip_lang_tr(&self) -> &'static str {
        self.pick("Dili Türkçe yap.", "Switch language to Turkish.")
    }
    pub fn tip_lang_en(&self) -> &'static str {
        self.pick("Dili İngilizce yap.", "Switch language to English.")
    }

    // Sidebar
    pub fn sidebar_heading(&self) -> &'static str {
        self.pick("Cihazlar ve Profiller", "Devices & Profiles")
    }
    pub fn sidebar_pin_hint(&self) -> &'static str {
        self.pick(
            "İpucu: main\\Scrcpy-HaYTooL.exe dosyasını görev çubuğuna sabitleyin. Çift tıkla cihaz açılır.",
            "Tip: Pin main\\Scrcpy-HaYTooL.exe to the taskbar. Double-click a profile to launch.",
        )
    }
    pub fn search_hint(&self) -> &'static str {
        self.pick("Profil ara...", "Search profiles...")
    }
    pub fn tip_search(&self) -> &'static str {
        self.pick(
            "Ad, ID veya gruba göre filtreler.",
            "Filters by name, ID, or group.",
        )
    }
    pub fn btn_add(&self) -> &'static str {
        self.pick("+ Ekle", "+ Add")
    }
    pub fn tip_add(&self) -> &'static str {
        self.pick("Yeni profil ekler.", "Adds a new profile.")
    }
    pub fn btn_duplicate(&self) -> &'static str {
        self.pick("Kopyala", "Duplicate")
    }
    pub fn tip_duplicate(&self) -> &'static str {
        self.pick("Seçili profili kopyalar.", "Duplicates the selected profile.")
    }
    pub fn btn_delete(&self) -> &'static str {
        self.pick("Sil", "Delete")
    }
    pub fn tip_delete(&self) -> &'static str {
        self.pick(
            "Seçili profili onay alarak siler.",
            "Deletes the selected profile after confirmation.",
        )
    }
    pub fn btn_move_up(&self) -> &'static str {
        self.pick("▲ Yukarı", "▲ Up")
    }
    pub fn tip_move_up(&self) -> &'static str {
        self.pick("Listede yukarı taşır.", "Moves profile up.")
    }
    pub fn btn_move_down(&self) -> &'static str {
        self.pick("▼ Aşağı", "▼ Down")
    }
    pub fn tip_move_down(&self) -> &'static str {
        self.pick("Listede aşağı taşır.", "Moves profile down.")
    }
    pub fn tip_sidebar_visibility(&self) -> &'static str {
        self.pick(
            "İşaretliyse görev çubuğu sağ tık menüsünde (Jump List) görünür.",
            "When checked, appears in the taskbar right-click Jump List.",
        )
    }
    pub fn tag_hidden(&self) -> &'static str {
        self.pick("(gizli)", "(hidden)")
    }
    pub fn empty_state(&self) -> &'static str {
        self.pick(
            "Profil yok. Sol üstten '+ Ekle' ile yeni cihaz ekleyin.",
            "No profiles yet. Click '+ Add' to create one.",
        )
    }

    // Editor sections
    pub fn section_identity(&self) -> &'static str {
        self.pick("Bağlantı ve Profil", "Connection & Profile")
    }
    pub fn section_video(&self) -> &'static str {
        self.pick("Video", "Video")
    }
    pub fn section_audio(&self) -> &'static str {
        self.pick("Ses", "Audio")
    }
    pub fn section_control(&self) -> &'static str {
        self.pick("Pencere, Kontrol ve Kayıt", "Window, Control & Recording")
    }
    pub fn section_preview(&self) -> &'static str {
        self.pick("Komut Önizleme", "Command Preview")
    }
    pub fn btn_copy_cmd(&self) -> &'static str {
        self.pick("Kopyala", "Copy")
    }
    pub fn tip_copy_cmd(&self) -> &'static str {
        self.pick("Komutu panoya kopyalar.", "Copies command to clipboard.")
    }

    // Delete modal
    pub fn confirm_delete_title(&self) -> &'static str {
        self.pick("Profili Sil", "Delete Profile")
    }
    pub fn confirm_delete_btn(&self) -> &'static str {
        self.pick("Evet, Sil", "Delete")
    }
    pub fn cancel_btn(&self) -> &'static str {
        self.pick("Vazgeç", "Cancel")
    }

    // Status helpers
    pub fn status_ready(&self) -> &'static str {
        self.pick("Hazır.", "Ready.")
    }
    pub fn status_copied(&self) -> &'static str {
        self.pick("Komut panoya kopyalandı.", "Command copied to clipboard.")
    }
    pub fn status_saved_jumplist(&self, count: usize) -> String {
        match self.lang {
            Language::Tr => format!("Kaydedildi ve Jump List güncellendi ({} öğe).", count),
            Language::En => format!("Saved and Jump List updated ({} items).", count),
        }
    }
    pub fn status_saved_jumplist_warn(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("Kaydedildi ama Jump List uyarısı: {}", err),
            Language::En => format!("Saved, Jump List warning: {}", err),
        }
    }
    pub fn status_launched(&self, name: &str) -> String {
        match self.lang {
            Language::Tr => format!("Başlatıldı: {}", name),
            Language::En => format!("Launched: {}", name),
        }
    }
    pub fn status_profile_count(&self, visible: usize, total: usize) -> String {
        format!("Jump List: {}/{} | ", visible, total)
    }

    // APK / ADB manager strings
    pub fn adb_refresh_devices(&self) -> &'static str {
        self.pick("↻ Cihazları Yenile", "↻ Refresh Devices")
    }
    pub fn adb_load_pkgs(&self) -> &'static str {
        self.pick("Uygulamaları Getir", "Load Apps")
    }
    pub fn adb_install_apk(&self) -> &'static str {
        self.pick("APK Yükle...", "Install APK...")
    }
    pub fn adb_show_system(&self) -> &'static str {
        self.pick("Sistem uygulamaları", "System apps")
    }
    pub fn adb_filter_hint(&self) -> &'static str {
        self.pick("Paket adı ara (örn. whatsapp)...", "Search package (e.g. whatsapp)...")
    }
    pub fn adb_no_device(&self) -> &'static str {
        self.pick(
            "Bağlı ADB cihazı bulunamadı. USB hata ayıklamayı açıp 'Cihazları Yenile'ye tıklayın.",
            "No connected ADB device found. Enable USB debugging and click 'Refresh Devices'.",
        )
    }
    pub fn adb_uninstall(&self) -> &'static str {
        self.pick("Kaldır", "Uninstall")
    }
    pub fn adb_force_stop(&self) -> &'static str {
        self.pick("Durdur", "Force Stop")
    }
    pub fn adb_clear_data(&self) -> &'static str {
        self.pick("Veriyi Sil", "Clear Data")
    }
    pub fn adb_launch(&self) -> &'static str {
        self.pick("Aç", "Open")
    }
}
