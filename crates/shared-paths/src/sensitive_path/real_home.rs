//! Home lookup without changing the process environment.

use std::path::PathBuf;

/// Fork src/utils.ts:311 uses os.homedir(). On unix: nonempty HOME, then the account's home.
/// On Windows: std's home_dir, which is libuv's order there (nonempty USERPROFILE, then the
/// account's profile directory); HOME is ignored.
#[cfg(unix)]
pub fn real_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .or_else(std::env::home_dir)
}

/// Fork src/utils.ts:311 uses os.homedir(); see the unix twin above for each platform's order.
#[cfg(not(unix))]
pub fn real_home() -> Option<PathBuf> {
    std::env::home_dir()
}
