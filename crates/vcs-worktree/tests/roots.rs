use shared::test_repo::TempDir;
use vcs_worktree::root_by_stat;

#[test]
fn finds_the_nearest_git_directory_or_file_and_keeps_a_missing_tail() {
    let tmp = TempDir::new("git-stat-roots");
    assert_eq!(root_by_stat(&ccvcslib::GitVcs::default(), &tmp.join("missing/tail")), None);
    let outer = tmp.join("outer");
    let inner = outer.join("inner");
    std::fs::create_dir_all(outer.join(".git")).unwrap();
    assert_eq!(root_by_stat(&ccvcslib::GitVcs::default(), &inner.join("missing")), Some(outer.clone()));
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::write(inner.join(".git"), b"gitdir: elsewhere").unwrap();
    assert_eq!(root_by_stat(&ccvcslib::GitVcs::default(), &inner.join("missing")), Some(inner.clone()));
    let worktree = inner.join("wt");
    std::fs::create_dir_all(&worktree).unwrap();
    std::fs::write(worktree.join(".git"), b"gitdir: /repos/main/.git/worktrees/wt").unwrap();
    assert_eq!(root_by_stat(&ccvcslib::GitVcs::default(), &worktree.join("missing/tail")), Some(worktree));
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
    assert_eq!(root_by_stat(&ccvcslib::GitVcs::default(), &alias.join("new/tail")), Some(root));
}

#[cfg(unix)]
#[test]
fn a_git_fifo_is_not_a_root() {
    let tmp = TempDir::new("gs");
    std::fs::create_dir_all(tmp.join(".git")).unwrap();
    let below = tmp.join("s");
    std::fs::create_dir_all(&below).unwrap();
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(below.join(".git").as_os_str().as_bytes()).unwrap();
    // SAFETY: the NUL-terminated path stays alive for the call.
    let result = unsafe { libc::mkfifo(path.as_ptr(), 0o600) };
    assert_eq!(result, 0, "{}", std::io::Error::last_os_error());
    assert_eq!(root_by_stat(&ccvcslib::GitVcs::default(), &below.join("missing")), Some(tmp.path.clone()));
}

#[test]
fn containment_compares_whole_components() {
    use vcs_worktree::is_same_or_below;
    let base = std::path::Path::new("project");
    assert!(is_same_or_below(base, base));
    assert!(is_same_or_below(base, &base.join("src")));
    assert!(!is_same_or_below(base, std::path::Path::new("project-old")));
}

#[test]
fn files_resolve_to_their_parent_and_unavailable_reads_have_no_root() {
    use vcs_worktree::{common_dir, nearest_existing_directory, working_copy_root};
    let dir = TempDir::new("path-parent");
    let file = dir.join("file");
    std::fs::write(&file, "").unwrap();
    assert_eq!(nearest_existing_directory(&file).as_ref(), Some(&dir.path));
    let client = vcs_fake::Repository::default();
    assert_eq!(working_copy_root(&client, &file), None);
    assert_eq!(common_dir(&client, &file), None);
}
