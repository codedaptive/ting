//! The environment the harness gives the tessera adapter: PATH (for node and sh), TMPDIR, the run's state and home
//! folders, and TESSERA_BIN naming the fake. Later entries of the same key win, so a test appends its knobs.
use std::path::Path;

use super::side_path::side_path;

pub fn side_env(root: &Path) -> Vec<(String, String)> {
    vec![
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
        ("PARITY_STATE".to_string(), side_path(root, "state")),
        ("PARITY_HOME".to_string(), side_path(root, "home")),
        ("TESSERA_BIN".to_string(), side_path(root, "fake/tessera")),
    ]
}
