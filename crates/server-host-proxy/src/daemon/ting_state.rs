//! ccsrvlib's state-dir and log-line helpers with Ting's identity filled in.

use super::TING;
use std::path::{Path, PathBuf};

/// The state dir for a raw `CCTING_STATE_DIR`, `XDG_STATE_HOME` and the home directory (`ccsrv_daemon::state_dir`).
pub fn state_dir(raw: Option<&str>, xdg_state_home: Option<&str>, home: Option<&Path>) -> Result<PathBuf, String> {
    ccsrv_daemon::state_dir(&TING, raw, xdg_state_home, home)
}

/// `<xdg_state_home>/ccting` or `<home>/.local/state/ccting` (`ccsrv_daemon::default_state_dir`).
pub fn default_state_dir(xdg_state_home: Option<&str>, home: &Path) -> PathBuf {
    ccsrv_daemon::default_state_dir(&TING, xdg_state_home, home)
}

/// The install-change log line (`ccsrv_daemon::install_changed_line`).
pub fn install_changed_line(reason: &str) -> String {
    ccsrv_daemon::install_changed_line(&TING, reason)
}
