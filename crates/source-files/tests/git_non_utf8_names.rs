// codechi:test zit
#![cfg(unix)]

use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;
use std::process::Command;

use ccvcslib::GitVcs;
use shared::test_repo::{git, git_stdin, TempDir};
use source_files::{scan_directory_with, DiskFileSource, ScanConfig, ScanSkipStats};

fn init_repo(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["config", "user.name", "test"]);
    git(root, &["config", "user.email", "test@example.invalid"]);
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/main.rs"), b"fn main() {}\n").unwrap();
    git(root, &["add", "src/main.rs"]);
    git(root, &["commit", "-q", "-m", "initial"]);
}

fn scan(root: &Path) -> (Vec<String>, ScanSkipStats) {
    let mut stats = ScanSkipStats::default();
    let listing = scan_directory_with(
        &GitVcs::default(),
        &DiskFileSource,
        root,
        &ScanConfig::default(),
        None,
        Some(&mut stats),
    );
    (listing, stats)
}

#[test]
#[cfg(not(target_os = "macos"))]
fn untracked_invalid_names_are_counted_separately() {
    let tree = TempDir::new("git-untracked-invalid-names");
    init_repo(&tree.path);
    for name in [b"\xff.rs".as_slice(), b"\xfe.rs".as_slice()] {
        fs::write(tree.path.join("src").join(OsString::from_vec(name.to_vec())), b"fn f() {}\n").unwrap();
    }

    let (listing, stats) = scan(&tree.path);
    assert_eq!(listing, ["src/main.rs"]);
    assert_eq!(stats.not_indexed_unnamed, 2);
}

#[test]
fn tracked_invalid_names_absent_from_disk_are_counted_separately() {
    let tree = TempDir::new("git-tracked-invalid-names");
    init_repo(&tree.path);
    let blob = git_stdin(&tree.path, &["hash-object", "-w", "--stdin"], b"fn f() {}\n");
    let blob = std::str::from_utf8(&blob).unwrap().trim();
    for name in [b"src/\xff.rs".as_slice(), b"src/\xfe.rs".as_slice()] {
        let mut entry = format!("100644,{blob},").into_bytes();
        entry.extend_from_slice(name);
        let status = Command::new("git")
            .current_dir(&tree.path)
            .env("GIT_CONFIG_GLOBAL", "/nonexistent/tessera-test-repo-gitconfig")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_COMMON_DIR")
            .args(["update-index", "--add", "--cacheinfo"])
            .arg(OsString::from_vec(entry))
            .status()
            .unwrap();
        assert!(status.success());
    }
    git(&tree.path, &["commit", "-q", "-m", "track invalid names"]);

    let (listing, stats) = scan(&tree.path);
    assert_eq!(listing, ["src/main.rs"]);
    assert!(listing.iter().all(|path| !path.contains('\u{fffd}')));
    assert_eq!(stats.not_indexed_unnamed, 2);
}

#[test]
#[cfg(not(target_os = "macos"))]
fn untracked_invalid_file_and_embedded_folder_are_counted_without_descent() {
    let tree = TempDir::new("git-invalid-embedded-folder");
    init_repo(&tree.path);
    let folder = tree.path.join("src").join(OsString::from_vec(b"twin\xff.rs-dir".to_vec()));
    fs::create_dir(&folder).unwrap();
    git(&folder, &["init", "-q"]);
    git(&folder, &["config", "user.name", "test"]);
    git(&folder, &["config", "user.email", "test@example.invalid"]);
    fs::write(folder.join("inside.rs"), b"fn inside() {}\n").unwrap();
    git(&folder, &["add", "inside.rs"]);
    git(&folder, &["commit", "-q", "-m", "embedded"]);
    fs::write(
        tree.path.join("src").join(OsString::from_vec(b"twin\xff.rs".to_vec())),
        b"fn sibling() {}\n",
    ).unwrap();

    let (listing, stats) = scan(&tree.path);
    assert_eq!(listing, ["src/main.rs"]);
    assert_eq!(stats.not_indexed_unnamed, 2);
}
