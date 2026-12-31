// codechi:test rit
//! Unlocking a stale lock permits indexing, and initialization follows a symlinked data folder without a Windows-drive notice.
//! Init and index run through the CLI and the machine server; unlock runs in the CLI process.

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

const COMMAND_LIMIT: Duration = Duration::from_secs(60);

fn bounded_output(server: &Server, command: &mut Command) -> Output {
    command.stdin(Stdio::null());
    crate::bounded_child::bounded_run(command, None, COMMAND_LIMIT, &mut || {
        let log = std::fs::read_to_string(server.state.join("server.log")).unwrap_or_default();
        let builder = std::fs::read_to_string(server.state.join("builder.log")).unwrap_or_default();
        let lines: Vec<_> = builder.lines().collect();
        let tail = lines[lines.len().saturating_sub(20)..].join("\n");
        format!("server.log:\n{log}\nbuilder.log tail:\n{tail}")
    })
    .unwrap_or_else(|evidence| panic!("{evidence}"))
}

#[test]
fn zit_unlock_then_index_through_server() {
    let _slot = process_slot(false);
    let fixture = Repo::new("unlock-then-index");
    let root = fixture.repo();
    let server = Server::outside_root();

    let init = bounded_output(&server, server.command(&root)
        .env_remove("CCTING_DIR")
        .args(["init", "-y"]).arg(&root));
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let lock = root.join(DEFAULT_INDEX_DIR).join("ccting.lock");
    std::fs::write(&lock, "stale\n").unwrap();
    let unlock = bounded_output(&server, server.command(&root)
        .env_remove("CCTING_DIR")
        .arg("unlock").arg(&root));
    assert_eq!(unlock.status.code(), Some(0), "unlock: {}", String::from_utf8_lossy(&unlock.stderr));
    assert!(!lock.exists());

    let index = bounded_output(&server, server.command(&root)
        .env_remove("CCTING_DIR")
        .arg("index").arg(&root));
    let stdout = String::from_utf8_lossy(&index.stdout);
    assert_eq!(index.status.code(), Some(0), "index: {}", String::from_utf8_lossy(&index.stderr));
    assert!(stdout.contains("Done"), "index: {stdout}");
}

#[cfg(unix)]
#[test]
fn zit_init_through_symlinked_folder_has_no_windows_notice() {
    let _slot = process_slot(false);
    let fixture = Repo::new("init-symlinked-folder");
    let root = fixture.repo();
    std::fs::create_dir(root.join("selected")).unwrap();
    std::os::unix::fs::symlink(root.join("selected"), root.join(DEFAULT_INDEX_DIR)).unwrap();
    let server = Server::outside_root();

    let init = bounded_output(&server, server.command(&root)
        .env_remove("CCTING_DIR")
        .env("CCTING_ASCII", "1").env("NO_COLOR", "1")
        .args(["init", "-y"]).arg(&root));
    let stdout = String::from_utf8_lossy(&init.stdout);
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    assert!(root.join("selected").join(DATABASE_FILENAME).is_file());
    assert!(stdout.contains("Initialized in"), "init: {stdout}");
    assert!(!stdout.contains("is on a Windows drive"), "init: {stdout}");
}
