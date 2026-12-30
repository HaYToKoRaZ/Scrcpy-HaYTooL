fn main() {
    #[cfg(target_os = "windows")]
    {
        let ico = std::path::Path::new("../../../icons/settings.ico");
        let fallback = std::path::Path::new("../../../icons/icons8.ico");
        let chosen = if ico.exists() { ico } else { fallback };
        if chosen.exists() {
            let ver = env!("CARGO_PKG_VERSION");
            let mut res = winres::WindowsResource::new();
            res.set_icon(chosen.to_str().unwrap());
            res.set("ProductName", "Scrcpy HaYTooL Settings");
            res.set("FileDescription", "Scrcpy HaYTooL Device, Jump List & ADB Manager");
            res.set("CompanyName", "HaYTooL");
            res.set("LegalCopyright", "Copyright (c) 2026 HaYTooL (Apache-2.0)");
            res.set("OriginalFilename", "Scrcpy-HaYTooL-Settings.exe");
            res.set("InternalName", "Scrcpy-HaYTooL-Settings");
            res.set("FileVersion", ver);
            res.set("ProductVersion", ver);
            let _ = res.compile();
        }
    }
}
