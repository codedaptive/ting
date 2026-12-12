use super::install_env::InstallEnv;
use super::process_install_system::ProcessInstallSystem;
use std::path::PathBuf;

impl InstallEnv {
    pub fn from_process(
        env: &dyn Fn(&str) -> Option<String>,
        home: Option<PathBuf>,
        current_exe: Option<PathBuf>,
        cwd: Option<PathBuf>,
        interactive: bool,
    ) -> Result<InstallEnv, String> {
        Ok(InstallEnv {
            home: home.ok_or("cannot find the home directory")?,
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
