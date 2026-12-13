//! `detect_wsl`: whether this process runs under WSL (the fork's `detectWsl` in `src/sync/watch-policy.ts`).

use std::sync::OnceLock;

/// True when this process runs under WSL. Off Linux it is false without touching the disk. On Linux the
/// WSL-specific variables `WSL_DISTRO_NAME` and `WSL_INTEROP` are checked first, then `/proc/version`. The answer is
/// cached for the life of the process, as the fork caches it.
pub(super) fn detect_wsl() -> bool {
    static WSL: OnceLock<bool> = OnceLock::new();
    *WSL.get_or_init(|| {
        if !cfg!(target_os = "linux") {
            return false;
        }
        let set = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());
        let env_says_wsl = set("WSL_DISTRO_NAME") || set("WSL_INTEROP");
        let proc_version = std::fs::read_to_string("/proc/version").ok();
        wsl_from(env_says_wsl, proc_version.as_deref())
    })
}

/// The Linux half of the decision: a WSL variable is set, or `/proc/version` (when readable) names Microsoft or WSL
/// in any case.
pub(super) fn wsl_from(env_says_wsl: bool, proc_version: Option<&str>) -> bool {
    if env_says_wsl {
        return true;
    }
    proc_version.is_some_and(|text| {
        let lower = text.to_lowercase();
        lower.contains("microsoft") || lower.contains("wsl")
    })
}
