use ccvcslib::{Vcs, VcsError};
use vcs_fake::Repository;
use vcs_steps::Step;
use shared::test_support::TempDir;
use vcs_worktree::root_by_stat;

#[test]
fn finds_the_nearest_git_directory_or_file_and_keeps_a_missing_tail() {
    let vcs = Repository::default();
    let tmp = TempDir::new("git-stat-roots");
    assert_eq!(root_by_stat(&vcs, &tmp.join("missing/tail")), None);
    let outer = tmp.join("outer");
    let inner = outer.join("inner");
    vcs.make_repository(&outer).unwrap();
    assert_eq!(root_by_stat(&vcs, &inner.join("missing")), Some(outer.clone()));
    std::fs::create_dir_all(&inner).unwrap();
    vcs.apply(&outer, Step::Link(&inner)).unwrap();
    assert_eq!(root_by_stat(&vcs, &inner.join("missing")), Some(inner.clone()));
    let worktree = inner.join("wt");
    std::fs::create_dir_all(&worktree).unwrap();
    vcs.apply(&outer, Step::Link(&worktree)).unwrap();
    assert_eq!(root_by_stat(&vcs, &worktree.join("missing/tail")), Some(worktree));
}

#[cfg(unix)]
#[test]
fn resolves_a_symlink_before_walking_a_missing_tail() {
    let vcs = Repository::default();
    let tmp = TempDir::new("git-stat-symlink");
    let root = tmp.join("real");
    vcs.make_repository(&root).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    let alias = tmp.join("alias");
    std::os::unix::fs::symlink(root.join("src"), &alias).unwrap();
    assert_eq!(root_by_stat(&vcs, &alias.join("new/tail")), Some(root));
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
    let client = Repository::default();
    for method in ["working_copy_root", "shared_store"] {
        client.apply(&dir, Step::Fail(method, VcsError::Unavailable)).unwrap();
    }
    assert_eq!(working_copy_root(&client, &file), None);
    assert_eq!(common_dir(&client, &file), None);
}

#[test]
fn a_linked_worktree_has_its_own_root_and_shares_the_repository_store() {
    use vcs_worktree::{common_dir, is_common_store, working_copy_root};
    let tmp = TempDir::new("git-linked");
    let repo = tmp.join("main");
    let wt = tmp.join("linked");
    std::fs::create_dir(&repo).unwrap();
    std::fs::create_dir(&wt).unwrap();
    let file = repo.join("README.md");
    std::fs::write(&file, "").unwrap();
    let vcs = Repository::default();
    vcs.make_repository(&repo).unwrap();
    vcs.apply(&repo, Step::Link(&wt)).unwrap();
    for (path, expected) in [(file, &repo), (wt.join("src/missing/file"), &wt)] {
        assert_eq!(working_copy_root(&vcs, &path).as_ref(), Some(expected));
        assert_eq!(root_by_stat(&vcs, &path).as_ref(), Some(expected));
        assert_eq!(common_dir(&vcs, &path), Some(repo.join(".git")));
    }
    assert_eq!(working_copy_root(&vcs, &tmp), None);
    assert_eq!(common_dir(&vcs, &tmp), None);
    assert!(is_common_store(&vcs, &repo.join(".git")));
    assert!(!is_common_store(&vcs, &repo.join("src")));
    assert!(!is_common_store(&vcs, &tmp));
}
