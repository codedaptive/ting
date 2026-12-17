// codechi:test zut
//! `WslSharedIndexError`: the fork's message, line for line.

use std::path::PathBuf;

use super::WslSharedIndexError;

#[test]
fn the_message_is_the_forks() {
    let err = WslSharedIndexError {
        reason: "disk I/O error".to_string(),
        data_dir: PathBuf::from("/mnt/c/src/app/.ccting"),
    };
    let expected = "disk I/O error on the Ting index at /mnt/c/src/app/.ccting\n\
        This project is on a Windows drive, where SQLite's file locking doesn't work across the Windows/WSL \
        boundary, so this usually means Ting on Windows is using the same index. Windows and WSL can't share \
        one index on a Windows drive; give WSL its own:\n  \
        1. Set CCTING_DIR=.ccting-wsl in the WSL environment (your shell profile, or the env of the MCP \
        server your agent starts).\n  \
        2. Run \"ccting init\" in WSL to build that index. Windows keeps using .ccting.";
    assert_eq!(err.to_string(), expected);
}
