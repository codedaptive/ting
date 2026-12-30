use super::TING;
use std::path::{Path, PathBuf};

pub fn default_state_dir(xdg_state_home: Option<&str>, home: &Path) -> PathBuf {
    ccsrv_daemon::default_state_dir(&TING, xdg_state_home, home)
}
