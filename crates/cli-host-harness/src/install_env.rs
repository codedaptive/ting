//! `InstallEnv`: what `install` and `uninstall` read from the process, passed in so tests use a fake home.

use cli_install_api::InstallSystem;
use std::path::PathBuf;

/// The process facts install and uninstall act on. `path` is `$PATH` (for Grok detection and the PATH note), `xdg_state_home` places
/// the manifest, `current_exe` is the binary being installed, `cwd` is the project for `--location local`, and
/// `interactive` is whether stdin is a terminal: install shows its picker only then; uninstall never asks and does
/// not read it. `state_dir_var` is the raw `CCTING_STATE_DIR`, resolved with `xdg_state_home` and `home` as the
/// server resolves its state dir; `xdg_config_home` is where the systemd user unit goes; `os` is the
/// `std::env::consts::OS` name that picks the service manager; `system` is what install does outside its files
/// (the port pick, stopping the server, the service manager's commands).
pub struct InstallEnv {
    pub home: PathBuf,
    pub path: Option<String>,
    pub xdg_state_home: Option<String>,
    pub state_dir_var: Option<String>,
    pub xdg_config_home: Option<String>,
    pub current_exe: PathBuf,
    pub cwd: PathBuf,
    pub interactive: bool,
    pub os: &'static str,
    pub system: Box<dyn InstallSystem>,
}
