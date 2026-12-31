// codechi:test zit
//! A new data folder and its contents stay out of git's untracked files.

use std::process::Command;

use crate::temp_dir::TempDir;

#[test]
fn index_folder_git_status_is_empty() {
    let root = TempDir::new("index-git-status");
    let project = root.join(".");
    let init = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&project)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));

    store::location::create_directory_in(&project, None).unwrap();
    let folder = store::location::index_dir_in(&project, None);
    std::fs::write(folder.join("ccting.db"), b"placeholder").unwrap();

    let status = Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=all"])
        .current_dir(&project)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(status.status.success(), "{}", String::from_utf8_lossy(&status.stderr));
    assert_eq!(status.stdout, b"", "{}", String::from_utf8_lossy(&status.stdout));
}
