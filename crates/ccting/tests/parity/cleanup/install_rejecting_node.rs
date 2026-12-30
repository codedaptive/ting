//! Puts a test-only `node` first on the PATH of a `ps` stand-in's environment. It records each start in a log and exits
//! nonzero, so any lookup that starts Node fails at once. Returns the log path, which exists only once a start happened.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::set_var::set_var;

pub fn install_rejecting_node(root: &Path, env: &mut Vec<(String, String)>) -> PathBuf {
    let dir = root.join("reject");
    fs::create_dir_all(&dir).unwrap();
    let node = dir.join("node");
    fs::write(
        &node,
        "#!/bin/sh\nprintf 'node-start\\n' >> \"$PS_REJECT_LOG\"\nexit 99\n",
    )
    .unwrap();
    fs::set_permissions(&node, fs::Permissions::from_mode(0o755)).unwrap();
    let log = dir.join("node-start.log");
    set_var(env, "PS_REJECT_LOG", &log.display().to_string());
    let path = env
        .iter()
        .find(|(key, _)| key.as_str() == "PATH")
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    set_var(env, "PATH", &format!("{}:{path}", dir.display()));
    log
}
