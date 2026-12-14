//! Setup shared by the real fork adapter checks.
use std::fs;
use std::path::{Path, PathBuf};
use super::{install_fake_fork, wait_until};

/// The fork adapter, as the harness runs it.
pub(super) fn adapter() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tool.sh")
}

/// A fake fork with its state and home folders under `root`, and the environment a fork adapter runs in.
pub(super) fn fork_setup(root: &Path) -> (PathBuf, PathBuf, Vec<(String, String)>) {
    let fork = root.join("fork");
    let state = root.join("state");
    let home = root.join("home");
    install_fake_fork(&fork);
    fs::create_dir_all(&state).unwrap();
    fs::create_dir_all(&home).unwrap();
    let env = vec![
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
        ("PARITY_FORK".to_string(), fork.display().to_string()),
        ("PARITY_STATE".to_string(), state.display().to_string()),
        ("PARITY_HOME".to_string(), home.display().to_string()),
    ];
    (fork, state, env)
}

/// Whether the fake process under `role` has written its pid file.
pub(super) fn started(state: &Path, role: &str) -> bool {
    wait_until(60, || state.join(format!("{role}.pid")).exists())
}
