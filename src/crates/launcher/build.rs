fn main() {
    #[cfg(target_os = "windows")]
    {
        let ico = std::path::Path::new("../../../icons/icons8.ico");
        if ico.exists() {
            let ver = env!("CARGO_PKG_VERSION");
            let mut res = winres::WindowsResource::new();
            res.set_icon(ico.to_str().unwrap());
            res.set("ProductName", "Scrcpy HaYTooL");
            res.set("FileDescription", "Scrcpy HaYTooL Launcher — Windows Taskbar Jump List");
            res.set("CompanyName", "HaYTooL");
            res.set("LegalCopyright", "Copyright (c) 2026 HaYTooL (Apache-2.0)");
            res.set("OriginalFilename", "Scrcpy-HaYTooL.exe");
            res.set("InternalName", "Scrcpy-HaYTooL");
            res.set("FileVersion", ver);
            res.set("ProductVersion", ver);
            let _ = res.compile();
        }
    }
}
