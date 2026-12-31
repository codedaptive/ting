//! Puts the test-only Node startup proxy (fixtures/node_startup_proxy.sh) first on the PATH of a `ps` stand-in's
//! environment, so held lookups run the proxy before Node; free lookups never start it. Returns its readiness file.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::set_var::set_var;

pub fn install_node_proxy(root: &Path, env: &mut Vec<(String, String)>) -> PathBuf {
    let dir = root.join("proxy");
    fs::create_dir_all(&dir).unwrap();
    let proxy = dir.join("node");
    fs::write(&proxy, include_str!("fixtures/node_startup_proxy.sh")).unwrap();
    fs::set_permissions(&proxy, fs::Permissions::from_mode(0o755)).unwrap();
    let path = env
        .iter()
        .find(|(key, _)| key.as_str() == "PATH")
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    let node = path
        .split(':')
        .map(|entry| Path::new(entry).join("node"))
        .find(|candidate| candidate.is_file())
        .expect("a node on the PATH");
    let ready = dir.join("ready");
    set_var(env, "PS_PROXY_READY", &ready.display().to_string());
    set_var(env, "PS_PROXY_NODE", &node.display().to_string());
    set_var(env, "PATH", &format!("{}:{path}", dir.display()));
    ready
}
