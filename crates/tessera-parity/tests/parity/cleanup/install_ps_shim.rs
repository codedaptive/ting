//! Installs the test's `ps` stand-in under `root/shim`: a shell wrapper that execs `/bin/ps` directly for free lookups
//! and starts the Node script beside it only for held lookups. The returned environment puts the stand-in first on PATH,
//! so only commands given that environment see it.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::set_var::set_var;

pub fn install_ps_shim(root: &Path, mode: &str, env: &[(String, String)]) -> Vec<(String, String)> {
    let dir = root.join("shim");
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("ps_shim.mjs");
    fs::write(&script, include_str!("fixtures/ps_shim.mjs")).unwrap();
    let ps = dir.join("ps");
    fs::write(&ps, include_str!("fixtures/ps_wrapper.sh")).unwrap();
    fs::set_permissions(&ps, fs::Permissions::from_mode(0o755)).unwrap();
    let mut shim_env = env.to_vec();
    let path = std::env::var("PATH").unwrap_or_default();
    set_var(&mut shim_env, "PATH", &format!("{}:{path}", dir.display()));
    set_var(&mut shim_env, "PS_SHIM_DIR", &dir.display().to_string());
    set_var(&mut shim_env, "PS_SHIM_MODE", mode);
    shim_env
}
