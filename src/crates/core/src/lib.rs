pub mod adb;
pub mod audio;
pub mod config;
pub mod i18n;
pub mod netscan;
pub mod runner;
pub mod updater;

#[cfg(windows)]
pub mod jumplist;

pub use config::{exe_base_dir, AppConfig, Language, Profile, ProfileKind, ThemeMode};
pub use i18n::Texts;
pub use runner::{
    adb_exe_path, build_scrcpy_args, get_scrcpy_version, launch_profile, launch_profile_bg,
    list_audio_outputs_svv, list_monitors, run_adb_reset, scrcpy_exe_path, stop_scrcpy,
    MonitorInfo,
};
