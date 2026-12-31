use super::TING;
use std::path::{Path, PathBuf};

pub fn state_dir(
    raw: Option<&str>,
    xdg_state_home: Option<&str>,
    home: Option<&Path>,
) -> Result<PathBuf, String> {
    ccsrv_daemon::state_dir(&TING, raw, xdg_state_home, home)
}
