//! `server_state_dir`: the state dir of this user's server, as install sees it.

use cli_host_harness::InstallEnv;
use ::ccsrv_daemon::state_dir;
use std::path::PathBuf;

/// The state dir the server of this user uses, resolved as the server resolves it (`state_dir`): `CCTING_STATE_DIR`
/// when set (absolute, else Err), otherwise `default_state_dir`. Creates nothing.
pub(super) fn server_state_dir(env: &InstallEnv) -> Result<PathBuf, String> {
    state_dir(&::server_host_proxy::daemon::TING, env.state_dir_var.as_deref(), env.xdg_state_home.as_deref(), Some(&env.home))
}
