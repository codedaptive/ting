//! Install the stop scripts in one isolated module tree. The compiler tracks every
//! script as an input, including the ones loaded by a dynamic Node import.
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn install_stop(root: &Path) -> PathBuf {
    let tool = root.join("tool");
    fs::create_dir_all(&tool).unwrap();
    fs::create_dir_all(root.join("bin")).unwrap();
    for (file, source) in [
        ("../bin/safe_path.mjs", include_str!("../bin/safe_path.mjs")),
        ("stop_owned.mjs", include_str!("../tool/stop_owned.mjs")),
        ("stop_budget.mjs", include_str!("../tool/stop_budget.mjs")),
        ("process_identity.mjs", include_str!("../tool/process_identity.mjs")),
        ("process_snapshot.mjs", include_str!("../tool/process_snapshot.mjs")),
        ("process_row.mjs", include_str!("../tool/process_row.mjs")),
        ("snapshot_trace.mjs", include_str!("../tool/snapshot_trace.mjs")),
        ("system_processes.mjs", include_str!("../tool/system_processes.mjs")),
    ] {
        fs::write(tool.join(file), source).unwrap();
    }
    tool
}
