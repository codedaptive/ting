use super::{command_state_dir, ServeEnv};
use std::io::Write;
use std::path::PathBuf;

impl ServeEnv {
    pub fn state_dir_for_serve(&self, err: &mut dyn Write) -> Result<PathBuf, String> {
        let env = |name: &str| match name {
            "CCTING_NO_DAEMON" => self.no_daemon.clone(),
            "CCTING_STATE_DIR" => self.state_dir.clone(),
            "XDG_STATE_HOME" => self.xdg_state_home.clone(),
            _ => None,
        };
        command_state_dir(&env, self.home.as_deref(), err)
    }
}
