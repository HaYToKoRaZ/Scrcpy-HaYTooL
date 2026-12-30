use crate::config::{AppConfig, Profile};
use crate::i18n::Texts;
use std::collections::BTreeMap;
use std::path::Path;
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, PROPERTYKEY};
use windows::Win32::UI::Shell::{
    DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW,
    SetCurrentProcessExplicitAppUserModelID, ShellLink,
};
use windows_core::PROPVARIANT;

const PKEY_TITLE: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0xF29F85E0_4FF9_1068_AB91_08002B27B3D9),
    pid: 2,
};
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
    pid: 5,
};
const PKEY_APP_IS_SEPARATOR: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
    pid: 6,
};
const PKEY_APP_RELAUNCH_COMMAND: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
    pid: 2,
};
const PKEY_APP_RELAUNCH_ICON: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
    pid: 3,
};
const PKEY_APP_RELAUNCH_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
    pid: 4,
};

pub fn apply_window_aumid_for_child(child: &mut std::process::Child, app_id: &str, base_dir: &Path) {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowThreadProcessId, IsWindowVisible, GW_OWNER,
    };

    let pid = child.id();

    struct SearchCtx {
        target_pid: u32,
        hwnds: Vec<HWND>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut SearchCtx);
        let mut wpid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut wpid));
        if wpid == ctx.target_pid {
            let owner = GetWindow(hwnd, GW_OWNER);
            if owner.is_err() && IsWindowVisible(hwnd).as_bool() {
                ctx.hwnds.push(hwnd);
            }
        }
        BOOL(1)
    }

    let launcher_exe = base_dir.join("Scrcpy-HaYTooL.exe");
    let relaunch_cmd = format!("\"{}\"", launcher_exe.to_string_lossy());
    let icon_path = base_dir.join("icons").join("icons8.ico");
    let icon_res = if icon_path.exists() {
        format!("{},0", icon_path.to_string_lossy())
    } else {
        format!("{},0", launcher_exe.to_string_lossy())
    };

    let mut stamped = false;
    for attempt in 0..150 {
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        let mut ctx = SearchCtx {
            target_pid: pid,
            hwnds: Vec::new(),
        };
        unsafe {
            let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut SearchCtx as isize));
            for hwnd in &ctx.hwnds {
                if let Ok(store) = SHGetPropertyStoreForWindow::<HWND, IPropertyStore>(*hwnd) {
                    let _ = store.SetValue(&PKEY_APP_USER_MODEL_ID, &PROPVARIANT::from(app_id));
                    let _ = store.SetValue(
                        &PKEY_APP_RELAUNCH_COMMAND,
                        &PROPVARIANT::from(relaunch_cmd.as_str()),
                    );
                    let _ = store.SetValue(
                        &PKEY_APP_RELAUNCH_NAME,
                        &PROPVARIANT::from("Scrcpy HaYTooL"),
                    );
                    let _ = store.SetValue(
                        &PKEY_APP_RELAUNCH_ICON,
                        &PROPVARIANT::from(icon_res.as_str()),
                    );
                    let _ = store.Commit();
                    stamped = true;
                }
            }
        }
        if stamped && attempt > 15 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

pub fn set_app_user_model_id(app_id: &str) {
    let h = HSTRING::from(app_id);
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(h.as_ptr()));
    }
}

unsafe fn create_shell_link(
    exe_path: &Path,
    args: &str,
    title: &str,
    description: &str,
    icon_path: Option<&Path>,
    working_dir: &Path,
) -> windows::core::Result<IShellLinkW> {
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    let exe_h = HSTRING::from(exe_path.to_string_lossy().as_ref());
    let args_h = HSTRING::from(args);
    let desc_h = HSTRING::from(description);
    let wd_h = HSTRING::from(working_dir.to_string_lossy().as_ref());

    link.SetPath(PCWSTR(exe_h.as_ptr()))?;
    link.SetArguments(PCWSTR(args_h.as_ptr()))?;
    link.SetDescription(PCWSTR(desc_h.as_ptr()))?;
    link.SetWorkingDirectory(PCWSTR(wd_h.as_ptr()))?;

    let icon_file = icon_path.filter(|p| p.exists()).unwrap_or(exe_path);
    let icon_h = HSTRING::from(icon_file.to_string_lossy().as_ref());
    link.SetIconLocation(PCWSTR(icon_h.as_ptr()), 0)?;

    let store: IPropertyStore = link.cast()?;
    let pv_title = PROPVARIANT::from(title);
    store.SetValue(&PKEY_TITLE, &pv_title)?;
    store.Commit()?;

    Ok(link)
}

unsafe fn create_separator_link() -> windows::core::Result<IShellLinkW> {
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    let store: IPropertyStore = link.cast()?;
    let pv_sep = PROPVARIANT::from(true);
    store.SetValue(&PKEY_APP_IS_SEPARATOR, &pv_sep)?;
    store.Commit()?;
    Ok(link)
}

/// Registers the Windows taskbar Jump List via `AddUserTasks`.
/// Lists visible profiles cleanly by `p.name` in exact sidebar order,
/// followed by Settings (settings.exe) and Restart ADB.
pub fn update_jumplist(cfg: &AppConfig, base_dir: &Path) -> Result<usize, String> {
    let launcher_exe = base_dir.join("Scrcpy-HaYTooL.exe");
    if !launcher_exe.exists() {
        return Err(format!(
            "Scrcpy-HaYTooL.exe bulunamadı: {}",
            launcher_exe.display()
        ));
    }

    let settings_exe = base_dir.join("Scrcpy-HaYTooL-Settings.exe");
    let default_ico = base_dir.join("icons").join("icons8.ico");
    let settings_ico = base_dir.join("icons").join("settings.ico");
    let adb_reset_ico = base_dir.join("icons").join("adb_reset.ico");
    let default_icon_opt = default_ico.exists().then_some(default_ico.as_path());
    let settings_icon_opt = settings_ico
        .exists()
        .then_some(settings_ico.as_path())
        .or(default_icon_opt);
    let adb_icon_opt = adb_reset_ico
        .exists()
        .then_some(adb_reset_ico.as_path())
        .or(default_icon_opt);
    let txt = Texts::new(cfg.language);

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| -> windows::core::Result<usize> {
            let dest_list: ICustomDestinationList =
                CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
            let app_id_h = HSTRING::from(cfg.app_user_model_id.as_str());
            dest_list.SetAppID(PCWSTR(app_id_h.as_ptr()))?;

            let mut max_slots: u32 = 0;
            let _removed: IObjectArray = dest_list.BeginList(&mut max_slots)?;

            let tasks: IObjectCollection =
                CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;

            let mut count = 0usize;

            let add_utility_tasks = |tasks: &IObjectCollection, count: &mut usize| -> windows::core::Result<()> {
                if cfg.jumplist_show_settings {
                    let settings_target = if settings_exe.exists() {
                        settings_exe.as_path()
                    } else {
                        launcher_exe.as_path()
                    };
                    let settings_args = if settings_exe.exists() { "" } else { "--settings" };
                    let settings_link = create_shell_link(
                        settings_target,
                        settings_args,
                        txt.jumplist_settings_title(),
                        txt.jumplist_settings_desc(),
                        settings_icon_opt,
                        base_dir,
                    )?;
                    tasks.AddObject(&settings_link)?;
                    *count += 1;
                }
                if cfg.jumplist_show_adb_reset {
                    let reset_link = create_shell_link(
                        &launcher_exe,
                        "--adb-reset",
                        txt.jumplist_adb_reset_title(),
                        txt.jumplist_adb_reset_desc(),
                        adb_icon_opt,
                        base_dir,
                    )?;
                    tasks.AddObject(&reset_link)?;
                    *count += 1;
                }
                Ok(())
            };

            if cfg.jumplist_tasks_on_top {
                add_utility_tasks(&tasks, &mut count)?;
            }

            // Cluster visible non-default profiles by `p.group` (default opens on left-click).
            let mut groups: BTreeMap<String, Vec<&Profile>> = BTreeMap::new();
            for p in &cfg.profiles {
                if p.show_in_jumplist && !p.is_default {
                    let g = p.group.trim().to_string();
                    groups.entry(g).or_default().push(p);
                }
            }

            for (_group_name, profiles) in groups {
                for p in profiles {
                    let icon_candidate = if p.icon_path.trim().is_empty() {
                        None
                    } else {
                        let ip = Path::new(&p.icon_path);
                        if ip.is_absolute() {
                            Some(ip.to_path_buf())
                        } else {
                            Some(base_dir.join(ip))
                        }
                    };
                    let icon_ref = icon_candidate
                        .as_deref()
                        .filter(|x| x.exists())
                        .or(default_icon_opt);

                    let link = create_shell_link(
                        &launcher_exe,
                        &format!("--profile \"{}\"", p.id),
                        &p.name,
                        &p.name,
                        icon_ref,
                        base_dir,
                    )?;
                    tasks.AddObject(&link)?;
                    count += 1;
                }
            }

            if !cfg.jumplist_tasks_on_top {
                if count > 0 {
                    if let Ok(sep) = create_separator_link() {
                        let _ = tasks.AddObject(&sep);
                    }
                }
                add_utility_tasks(&tasks, &mut count)?;
            }

            let tasks_arr: IObjectArray = tasks.cast()?;
            dest_list.AddUserTasks(&tasks_arr)?;

            dest_list.CommitList()?;
            Ok(count)
        })();

        CoUninitialize();
        result.map_err(|e| format!("Windows Jump List güncellenemedi: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn updates_jumplist_without_access_denied() {
        let base_dir = PathBuf::from(r"D:\Program Files\HaYTooL-Scrcpy\main");
        if !base_dir.join("Scrcpy-HaYTooL.exe").exists() {
            return;
        }
        let cfg = AppConfig::load_or_create(&base_dir).expect("load config");
        let res = update_jumplist(&cfg, &base_dir);
        assert!(res.is_ok(), "update_jumplist failed: {:?}", res);
        assert!(res.unwrap() >= 2);
    }
}
