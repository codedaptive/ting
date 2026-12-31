// codechi:test zit
use super::git_root_by_stat::git_root_by_stat;
use crate::test_repo::TempDir;

#[test]
fn finds_the_nearest_git_directory_or_file_and_keeps_a_missing_tail() {
    let tmp = TempDir::new("git-stat-roots");
    assert_eq!(git_root_by_stat(&tmp.join("missing/tail")), None);
    let outer = tmp.join("outer");
    let inner = outer.join("inner");
    std::fs::create_dir_all(outer.join(".git")).unwrap();
    assert_eq!(git_root_by_stat(&inner.join("missing")), Some(outer.clone()));
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::write(inner.join(".git"), b"gitdir: elsewhere").unwrap();
    assert_eq!(git_root_by_stat(&inner.join("missing")), Some(inner.clone()));
    let worktree = inner.join("wt");
    std::fs::create_dir_all(&worktree).unwrap();
    std::fs::write(worktree.join(".git"), b"gitdir: /repos/main/.git/worktrees/wt").unwrap();
    assert_eq!(git_root_by_stat(&worktree.join("missing/tail")), Some(worktree));
}

#[cfg(unix)]
#[test]
fn resolves_a_symlink_before_walking_a_missing_tail() {
    let tmp = TempDir::new("git-stat-symlink");
    let root = tmp.join("real");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    let alias = tmp.join("alias");
    std::os::unix::fs::symlink(root.join("src"), &alias).unwrap();
    assert_eq!(git_root_by_stat(&alias.join("new/tail")), Some(root));
}

#[cfg(unix)]
#[test]
fn a_git_fifo_is_not_a_root() {
    let tmp = TempDir::new("gs-fifo");
    std::fs::create_dir_all(tmp.join(".git")).unwrap();
    let below = tmp.join("s");
    std::fs::create_dir_all(&below).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(below.join(".git")).status().unwrap().success());
    assert_eq!(git_root_by_stat(&below.join("missing")), Some(tmp.path.clone()));
}

#[cfg(unix)]
#[test]
fn a_git_socket_is_not_a_root() {
    // A short tag and folder name keep the socket path under the platform's limit.
    let tmp = TempDir::new("gs-sock");
    std::fs::create_dir_all(tmp.join(".git")).unwrap();
    let below = tmp.join("s");
    std::fs::create_dir_all(&below).unwrap();
    let _socket = std::os::unix::net::UnixListener::bind(below.join(".git")).unwrap();
    assert_eq!(git_root_by_stat(&below.join("missing")), Some(tmp.path.clone()));
}
