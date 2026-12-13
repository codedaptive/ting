//! `InstallEnv::from_process`: the process facts, each passed in.

use super::install_env::InstallEnv;
use super::process_install_system::ProcessInstallSystem;
use std::path::PathBuf;

impl InstallEnv {
    /// The environment `env` describes (one variable's value by name), with the running executable, the working
    /// directory and whether stdin is a terminal as given. The binary passes `&|name| std::env::var(name).ok()`,
    /// `std::env::current_exe().ok()`, `std::env::current_dir().ok()` and `std::io::stdin().is_terminal()`; this
    /// reads no variable or path from the process itself. `HOME` missing or empty is an error (the placed binary and
    /// the global harness files are under it), as are a missing executable or working directory. `PATH`,
    /// `XDG_STATE_HOME`, `CCTING_STATE_DIR` and `XDG_CONFIG_HOME` are kept as given. `os` is this build's
    /// `std::env::consts::OS` and `system` is `ProcessInstallSystem`, the real port pick, server stop and commands.
    pub fn from_process(
        env: &dyn Fn(&str) -> Option<String>,
        current_exe: Option<PathBuf>,
        cwd: Option<PathBuf>,
        interactive: bool,
    ) -> Result<InstallEnv, String> {
        let home = env("HOME").filter(|home| !home.is_empty()).ok_or("HOME is not set")?;
        Ok(InstallEnv {
            home: PathBuf::from(home),
            path: env("PATH"),
            xdg_state_home: env("XDG_STATE_HOME"),
            state_dir_var: env("CCTING_STATE_DIR"),
            xdg_config_home: env("XDG_CONFIG_HOME"),
            current_exe: current_exe.ok_or("cannot find the running executable")?,
            cwd: cwd.ok_or("cannot read the working directory")?,
            interactive,
            os: std::env::consts::OS,
            system: Box::new(ProcessInstallSystem),
        })
    }
}
