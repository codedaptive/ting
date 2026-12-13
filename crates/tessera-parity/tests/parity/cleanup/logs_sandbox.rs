//! The sandbox of a tool-log regression: build_sandbox's harness and stand-in adapter, with the log wrapper installed as
//! the adapter and the stand-in beside it, a cleanup-only I/O fault preload, and a victim outside the run for link cases.
use std::fs;
use std::path::Path;

use crate::cleanup::build_sandbox;

pub fn logs_sandbox(root: &Path) -> String {
    let commit = build_sandbox(root, &[]);
    let tool = root.join("crates/tessera-parity/tests/parity/tool");
    fs::write(
        tool.join("logs_stand_in.sh"),
        include_str!("fixtures/fake_tool.sh"),
    )
    .unwrap();
    fs::write(
        tool.join("tool.sh"),
        include_str!("fixtures/logs_tool_wrapper.sh"),
    )
    .unwrap();
    fs::write(
        tool.join("logs_archive_fault.cjs"),
        include_str!("fixtures/logs_archive_fault.cjs"),
    )
    .unwrap();
    fs::create_dir_all(root.join("outside")).unwrap();
    fs::write(root.join("outside/victim.log"), "victim\n").unwrap();
    commit
}
