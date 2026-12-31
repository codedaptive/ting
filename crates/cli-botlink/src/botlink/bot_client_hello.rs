use ::cli_support::ServeEnv;
use ::server_host::daemon::ClientHello;
use std::path::Path;

pub fn bot_client_hello(env: &ServeEnv, launch_dir: &Path) -> ClientHello {
    ClientHello {
        ccting_client: 1,
        session: env.session.clone().unwrap_or_default(),
        tokens_saved: env.tokens_saved.clone().unwrap_or_default(),
        pid: std::process::id(),
        host_pid: None,
        launch_dir: Some(launch_dir.to_string_lossy().into_owned()),
        focus: Vec::new(),
        tools: env.tools.clone().unwrap_or_default(),
    }
}
