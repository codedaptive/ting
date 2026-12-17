//! The index builder a serving process uses.

use ::cli_support_server::ServeEnv;
use ::server_host_builder::BuilderOnDemand;
use ::server_builder_api::ProjectBuilder;
use ::ccsrv_daemon::state_dir;
use std::sync::Arc;

/// The builder of the machine server, the one process that serves projects: `env.builder_program`
/// run as `<program> builder` for the state dir `env` names (`CCTING_STATE_DIR`, else `$XDG_STATE_HOME/ccting`
/// when it is absolute, else `~/.local/state/ccting`), not started until a call needs it (`BuilderOnDemand`). None when `env` has no builder program (a test's session
/// builds nothing) or the state dir cannot be named; the process then answers from whatever indexes exist.
pub fn serve_builder(env: &ServeEnv) -> Option<Arc<dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>> {
    let program = env.builder_program.as_deref()?;
    let state = state_dir(&::server_host_proxy::daemon::TING, env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()).ok()?;
    Some(Arc::new(BuilderOnDemand::new(program, &state)))
}
