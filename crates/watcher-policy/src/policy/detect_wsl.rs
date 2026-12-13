//! `detect_wsl`: whether this process runs under the Windows Subsystem for Linux.

use std::sync::OnceLock;

/// The fork's `detectWsl`, cached after the first call. Only Linux can be WSL; the WSL variables are checked first
/// (no I/O), then `/proc/version`, which names Microsoft on WSL kernels.
pub fn detect_wsl() -> bool {
    static WSL: OnceLock<bool> = OnceLock::new();
    *WSL.get_or_init(|| {
        cfg!(target_os = "linux") && {
            let env_says = std::env::var_os("WSL_DISTRO_NAME").is_some() || std::env::var_os("WSL_INTEROP").is_some();
            wsl_from(env_says, std::fs::read_to_string("/proc/version").ok().as_deref())
        }
    })
}

/// The decision on a Linux host: a WSL variable is set, or the kernel version mentions Microsoft or WSL.
pub(super) fn wsl_from(env_says: bool, proc_version: Option<&str>) -> bool {
    env_says || proc_version.is_some_and(|v| {
        let v = v.to_lowercase();
        v.contains("microsoft") || v.contains("wsl")
    })
}
