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
            let dev_hs = HSTRING::from(device_id.trim());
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
                    "Uygulama ses çıkışı ayarlanamadı (PID {}): {:?}",
                    pid, e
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
