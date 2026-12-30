//! Native, zero-external-tool Windows audio playback device discovery & routing.
//!
//! Uses only Microsoft's official `windows` crate:
//! - Device enumeration: official `IMMDeviceEnumerator` + `PKEY_Device_FriendlyName`
//! - System default switch: `IPolicyConfig` (stable since Windows Vista -> Win11)
//! - Per-app routing (`Sadece scrcpy`): `Windows.Media.Internal.AudioPolicyConfig`
//!   (same internal interface used by Windows Settings & EarTrumpet, with graceful fallback).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioOutputDevice {
    pub id: String,
    pub name: String,
}

#[cfg(windows)]
mod win_impl {
    use super::AudioOutputDevice;
    use windows::core::{Interface, GUID, HSTRING, PCWSTR};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::{
        eConsole, eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
        DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
        STGM_READ,
    };

    const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const IID_IPOLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

    // IPolicyConfig vtable layout (stable Win7..Win11).
    #[repr(C)]
    struct IPolicyConfigVtbl {
        base: windows::core::IUnknown_Vtbl,
        _get_mix_format: *const core::ffi::c_void,
        _get_device_format: *const core::ffi::c_void,
        _reset_device_format: *const core::ffi::c_void,
        _set_device_format: *const core::ffi::c_void,
        _get_processing_period: *const core::ffi::c_void,
        _set_processing_period: *const core::ffi::c_void,
        _get_share_mode: *const core::ffi::c_void,
        _set_share_mode: *const core::ffi::c_void,
        _get_property_value: *const core::ffi::c_void,
        _set_property_value: *const core::ffi::c_void,
        set_default_endpoint: unsafe extern "system" fn(
            this: *mut core::ffi::c_void,
            device_id: PCWSTR,
            role: i32,
        ) -> windows::core::HRESULT,
        _set_endpoint_visibility: *const core::ffi::c_void,
    }

    pub fn list_playback_devices() -> Result<Vec<AudioOutputDevice>, String> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("MMDeviceEnumerator hatası: {}", e))?;
            let collection = enumerator
                .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
                .map_err(|e| format!("EnumAudioEndpoints hatası: {}", e))?;
            let count = collection
                .GetCount()
                .map_err(|e| format!("GetCount hatası: {}", e))?;

            let mut out = Vec::with_capacity(count as usize);
            for i in 0..count {
                let Ok(dev) = collection.Item(i) else {
                    continue;
                };
                let Ok(id_pwstr) = dev.GetId() else {
                    continue;
                };
                let id = id_pwstr.to_string().unwrap_or_default();
                CoTaskMemFree(Some(id_pwstr.0 as *const _));

                let mut name = id.clone();
                if let Ok(store) = dev.OpenPropertyStore(STGM_READ) {
                    if let Ok(val) = store.GetValue(&PKEY_Device_FriendlyName) {
                        if let Ok(p) = PropVariantToStringAlloc(&val) {
                            if let Ok(s) = p.to_string() {
                                if !s.trim().is_empty() {
                                    name = s;
                                }
                            }
                            CoTaskMemFree(Some(p.0 as *const _));
                        }
                    }
                }
                if !id.is_empty() {
                    out.push(AudioOutputDevice { id, name });
                }
            }
            out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
            Ok(out)
        }
    }

    pub fn set_system_default_audio_endpoint(device_id: &str) -> Result<(), String> {
        if device_id.trim().is_empty() {
            return Ok(());
        }
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let hr = windows::Win32::System::Com::CoCreateInstance(
                &CLSID_POLICY_CONFIG_CLIENT,
                None,
                CLSCTX_ALL,
            );
            // Query via raw IUnknown pointer
            let unk: windows::core::IUnknown =
                hr.map_err(|e| format!("IPolicyConfig oluşturulamadı: {}", e))?;
            let qhr = unk.query(&IID_IPOLICY_CONFIG, &mut ptr);
            if qhr.is_err() || ptr.is_null() {
                return Err(format!("IPolicyConfig QueryInterface hatası: {:?}", qhr));
            }
            let vtbl = *(ptr as *const *const IPolicyConfigVtbl);
            let wid = HSTRING::from(device_id.trim());
            let mut last_err = None;
            for role in [eConsole.0, eMultimedia.0] {
                let res = ((*vtbl).set_default_endpoint)(ptr, PCWSTR(wid.as_ptr()), role);
                if res.is_err() {
                    last_err = Some(res);
                }
            }
            // Release queried interface
            ((*vtbl).base.Release)(ptr);
            if let Some(e) = last_err {
                return Err(format!("Varsayılan ses cihazı değiştirilemedi: {:?}", e));
            }
            Ok(())
        }
    }

    // IAudioPolicyConfigFactory vtable (Windows 10 22H2 / Windows 11).
    const IID_AUDIO_POLICY_CONFIG_WIN11: GUID =
        GUID::from_u128(0xab3d4648_e242_459f_b02f_541c70306324);
    const IID_AUDIO_POLICY_CONFIG_WIN10: GUID =
        GUID::from_u128(0x2a59116d_6c4f_45e0_a74f_707e3fef9258);

    #[repr(C)]
    struct IAudioPolicyConfigFactoryVtbl {
        // IInspectable (6 methods: QI, AddRef, Release, GetIids, GetRuntimeClassName, GetTrustLevel)
        _qi: unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *const GUID,
            *mut *mut core::ffi::c_void,
        ) -> windows::core::HRESULT,
        _add_ref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        _get_iids: *const core::ffi::c_void,
        _get_runtime_class_name: *const core::ffi::c_void,
        _get_trust_level: *const core::ffi::c_void,
        // 19 internal methods precede SetPersistedDefaultAudioEndpoint
        _pad: [*const core::ffi::c_void; 19],
        set_persisted_default_audio_endpoint: unsafe extern "system" fn(
            this: *mut core::ffi::c_void,
            process_id: u32,
            flow: i32,
            role: i32,
            device_id: *mut core::ffi::c_void, // HSTRING handle
        ) -> windows::core::HRESULT,
    }

    /// Removes any Windows persisted per-app audio endpoint override for executables matching
    /// `exe_suffix` (e.g. `"scrcpy.exe"` under `main\bin\scrcpy\`).
    /// Prevents a monitor-audio profile from permanently hijacking other profiles.
    pub fn clear_persisted_app_audio_for_exe(exe_suffix: &str) {
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteKeyW, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY,
            HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
        };
        let suffix_lower = exe_suffix.trim().to_ascii_lowercase();
        if suffix_lower.is_empty() {
            return;
        }
        let base_sub = HSTRING::from(r"Software\Microsoft\Multimedia\Audio\DefaultEndpoint");
        unsafe {
            let mut root = HKEY::default();
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(base_sub.as_ptr()),
                0,
                KEY_READ | KEY_WRITE,
                &mut root,
            )
            .is_err()
            {
                return;
            }

            let mut to_delete: Vec<String> = Vec::new();
            let mut idx = 0u32;
            loop {
                let mut name_buf = [0u16; 256];
                let mut name_len = name_buf.len() as u32;
                let res = RegEnumKeyExW(
                    root,
                    idx,
                    windows::core::PWSTR(name_buf.as_mut_ptr()),
                    &mut name_len,
                    None,
                    windows::core::PWSTR::null(),
                    None,
                    None,
                );
                if res.is_err() {
                    break;
                }
                idx += 1;
                let sub_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                let sub_hs = HSTRING::from(sub_name.as_str());
                let mut sub_key = HKEY::default();
                if RegOpenKeyExW(root, PCWSTR(sub_hs.as_ptr()), 0, KEY_READ, &mut sub_key).is_ok() {
                    let mut val_buf = [0u8; 2048];
                    let mut val_len = val_buf.len() as u32;
                    let mut val_type = REG_SZ;
                    let q = RegQueryValueExW(
                        sub_key,
                        PCWSTR::null(),
                        None,
                        Some(&mut val_type),
                        Some(val_buf.as_mut_ptr()),
                        Some(&mut val_len),
                    );
                    let _ = RegCloseKey(sub_key);
                    if q.is_ok() && val_type == REG_SZ && val_len >= 2 {
                        let u16_slice: &[u16] = std::slice::from_raw_parts(
                            val_buf.as_ptr() as *const u16,
                            (val_len as usize) / 2,
                        );
                        let end = u16_slice.iter().position(|&c| c == 0).unwrap_or(u16_slice.len());
                        let s = String::from_utf16_lossy(&u16_slice[..end]).to_ascii_lowercase();
                        if s.ends_with(&suffix_lower) {
                            to_delete.push(sub_name);
                        }
                    }
                }
            }

            for name in to_delete {
                let name_hs = HSTRING::from(name.as_str());
                let _ = RegDeleteKeyW(root, PCWSTR(name_hs.as_ptr()));
            }
            let _ = RegCloseKey(root);
        }
    }

    /// Converts a bare MMDevice ID (`{0.0.0.00000000}.{guid}`) to the full SWD render
    /// interface path expected by Windows 10/11 `IAudioPolicyConfigFactory`.
    pub fn to_swd_render_path(device_id: &str) -> String {
        let trimmed = device_id.trim();
        if trimmed.is_empty() || trimmed.starts_with(r"\\?\SWD#") {
            return trimmed.to_string();
        }
        format!(
            r"\\?\SWD#MMDEVAPI#{}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}",
            trimmed
        )
    }

    /// Routes a specific running process (by PID) to `device_id` without changing Windows default.
    pub fn set_app_default_audio_endpoint(pid: u32, device_id: &str) -> Result<(), String> {
        if device_id.trim().is_empty() || pid == 0 {
            return Ok(());
        }
        unsafe {
            let _ = windows::Win32::System::WinRT::RoInitialize(
                windows::Win32::System::WinRT::RO_INIT_MULTITHREADED,
            );
            let class_name = HSTRING::from("Windows.Media.Internal.AudioPolicyConfig");
            let factory: windows::core::IUnknown =
                windows::Win32::System::WinRT::RoGetActivationFactory(&class_name)
                    .map_err(|e| format!("AudioPolicyConfig oluşturulamadı: {}", e))?;

            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut hr = factory.query(&IID_AUDIO_POLICY_CONFIG_WIN11, &mut ptr);
            if hr.is_err() || ptr.is_null() {
                hr = factory.query(&IID_AUDIO_POLICY_CONFIG_WIN10, &mut ptr);
            }
            if hr.is_err() || ptr.is_null() {
                return Err(format!(
                    "Windows AudioPolicyConfig kullanılamadı (desteklenmeyen derleme): {:?}",
                    hr
                ));
            }

            let vtbl = *(ptr as *const *const IAudioPolicyConfigFactoryVtbl);
            let full_id = to_swd_render_path(device_id);
            let dev_hs = HSTRING::from(full_id.as_str());
            // Pass underlying HSTRING raw handle (windows::core::HSTRING is repr(transparent) around *mut c_void)
            let raw_hs: *mut core::ffi::c_void = std::mem::transmute_copy(&dev_hs);
            let mut last_err = None;
            for role in [eConsole.0, eMultimedia.0] {
                let res = ((*vtbl).set_persisted_default_audio_endpoint)(
                    ptr,
                    pid,
                    eRender.0,
                    role,
                    raw_hs,
                );
                if res.is_err() {
                    last_err = Some(res);
                }
            }
            ((*vtbl).release)(ptr);
            if let Some(e) = last_err {
                return Err(format!(
                    "Uygulama ses çıkışı ayarlanamadı (PID {}, {}): {:?}",
                    pid, full_id, e
                ));
            }
            Ok(())
        }
    }
}

pub fn list_playback_devices() -> Result<Vec<AudioOutputDevice>, String> {
    #[cfg(windows)]
    {
        win_impl::list_playback_devices()
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

pub fn set_system_default_audio_endpoint(device_id: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        win_impl::set_system_default_audio_endpoint(device_id)
    }
    #[cfg(not(windows))]
    {
        let _ = device_id;
        Ok(())
    }
}

pub fn clear_persisted_app_audio_for_exe(exe_suffix: &str) {
    #[cfg(windows)]
    win_impl::clear_persisted_app_audio_for_exe(exe_suffix);
    #[cfg(not(windows))]
    let _ = exe_suffix;
}

pub fn set_app_default_audio_endpoint(pid: u32, device_id: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        win_impl::set_app_default_audio_endpoint(pid, device_id)
    }
    #[cfg(not(windows))]
    {
        let _ = (pid, device_id);
        Ok(())
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::win_impl::to_swd_render_path;

    #[test]
    fn formats_swd_render_device_path() {
        let id = "{0.0.0.00000000}.{6bb8ee5c-c359-4ce6-ac34-1d41a088f06e}";
        assert_eq!(
            to_swd_render_path(id),
            r"\\?\SWD#MMDEVAPI#{0.0.0.00000000}.{6bb8ee5c-c359-4ce6-ac34-1d41a088f06e}#{e6327cad-dcec-4949-ae8a-991e976a79d2}"
        );
    }
}
