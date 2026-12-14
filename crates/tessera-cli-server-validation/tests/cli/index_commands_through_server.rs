//! Unlocking a stale lock permits indexing, and initialization follows a symlinked data folder without a Windows-drive notice.
//! Init and index run through the CLI and the machine server; unlock runs in the CLI process.

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use graph_data::DEFAULT_INDEX_DIR;
use ::store::location::{DATABASE_FILENAME};

pub(crate) fn zit_unlock_then_index_through_server() {
    let _slot = process_slot(false);
    let fixture = Repo::new("unlock-then-index");
    let root = fixture.repo();
    let server = Server::outside_root();

    let init = server.command(&root)
        .env_remove("CCTING_DIR")
        .args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let lock = root.join(DEFAULT_INDEX_DIR).join("ccting.lock");
    std::fs::write(&lock, "stale\n").unwrap();
    let unlock = server.command(&root)
        .env_remove("CCTING_DIR")
        .arg("unlock").arg(&root).output().unwrap();
    assert_eq!(unlock.status.code(), Some(0), "unlock: {}", String::from_utf8_lossy(&unlock.stderr));
    assert!(!lock.exists());

    let index = server.command(&root)
        .env_remove("CCTING_DIR")
        .arg("index").arg(&root).output().unwrap();
    let stdout = String::from_utf8_lossy(&index.stdout);
    assert_eq!(index.status.code(), Some(0), "index: {}", String::from_utf8_lossy(&index.stderr));
    assert!(stdout.contains("Done"), "index: {stdout}");
}

#[cfg(unix)]
pub(crate) fn zit_init_through_symlinked_folder_has_no_windows_notice() {
    let _slot = process_slot(false);
    let fixture = Repo::new("init-symlinked-folder");
    let root = fixture.repo();
    std::fs::create_dir(root.join("selected")).unwrap();
    std::os::unix::fs::symlink(root.join("selected"), root.join(DEFAULT_INDEX_DIR)).unwrap();
    let server = Server::outside_root();

    let init = server.command(&root)
        .env_remove("CCTING_DIR")
        .env("CCTING_ASCII", "1").env("NO_COLOR", "1")
        .args(["init", "-y"]).arg(&root).output().unwrap();
    let stdout = String::from_utf8_lossy(&init.stdout);
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    assert!(root.join("selected").join(DATABASE_FILENAME).is_file());
    assert!(stdout.contains("Initialized in"), "init: {stdout}");
    assert!(!stdout.contains("is on a Windows drive"), "init: {stdout}");
}
