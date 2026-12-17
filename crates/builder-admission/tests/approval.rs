use std::path::{Path, PathBuf};

use builder_admission::{admit_cold_build, ColdBuildRefusal};

use shared::test_support::TempDir;
use ccvcslib::Vcs;
use vcs_fake::Repository;

// Fork seed.ts:798-809 (4fdda779): moved, then git for a plain root, then unsafe index root, then the
// project-path check. Admission only reads, so the filesystem root is asked about directly; no row writes to `/`
// or to the real home.
#[test]
fn admit_cold_build_refuses_a_moved_root_a_plain_root_now_in_git_an_unsafe_root_and_admits_a_plain_directory() {
    let home = TempDir::new("admit-home");
    let other_home = TempDir::new("admit-other-home");
    let plain = TempDir::new("admit-plain");
    let gained_git = TempDir::new("admit-gained-git");
    let vcs = Repository::default();
    vcs.make_repository(&gained_git).unwrap();
    let in_git = format!("{} is now inside a git repository", gained_git.display());
    let (home, other_home) = (home.as_path(), other_home.as_path());
    // A refusal for any reason but git, and one for git (the fork's `why === 'git'`, seed.ts:802).
    let other = |reason: &str| Err(ColdBuildRefusal { git: false, reason: reason.into() });
    let git = |reason: &str| Err(ColdBuildRefusal { git: true, reason: reason.into() });
    // (row, root, plain, home, the answer)
    let rows: [(&str, PathBuf, bool, &Path, Result<(), ColdBuildRefusal>); 7] = [
        ("the home directory", home.to_path_buf(), false, home, other("your home directory")),
        (
            "a parent of home",
            home.parent().unwrap().to_path_buf(),
            false,
            home,
            other("a parent of your home directory"),
        ),
        ("the filesystem root", PathBuf::from("/"), false, home, other("the filesystem root")),
        ("a plain directory", plain.to_path_buf(), true, other_home, Ok(())),
        ("a plain root now inside git", gained_git.to_path_buf(), true, other_home, git(&in_git)),
        ("a worktree root", gained_git.to_path_buf(), false, other_home, Ok(())),
        (
            "a plain home now inside git: git comes first",
            gained_git.to_path_buf(),
            true,
            gained_git.as_path(),
            git(&in_git),
        ),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(row, root, plain, home, expected)| {
            let got = admit_cold_build(&vcs, &root, plain, Some(home));
            (got != expected).then(|| format!("{row}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// A plain root that is a link to another directory has moved since approval: refused, not for git.
#[cfg(unix)]
#[test]
fn admit_cold_build_refuses_a_link_to_another_directory_as_moved() {
    let other_home = TempDir::new("admit-link-other-home");
    let target = TempDir::new("admit-link-target");
    let holder = TempDir::new("admit-link-holder");
    let link = holder.join("link");
    std::os::unix::fs::symlink(&*target, &link).unwrap();
    let moved = format!(
        "{} now resolves to {}, not {} as when the build was approved",
        link.display(),
        target.display(),
        link.display()
    );
    assert_eq!(
        admit_cold_build(&Repository::default(), &link, true, Some(other_home.as_path())),
        Err(ColdBuildRefusal { git: false, reason: moved })
    );
}

#[test]
fn repository_ancestor() {
    let vcs = Repository::default();
    let root = TempDir::new("ancestor");
    let child = root.join("child");
    std::fs::create_dir(&child).unwrap();
    vcs.make_repository(&root).unwrap();
    assert!(admit_cold_build(&vcs, &child, true, None).unwrap_err().git);
    vcs.calls.borrow_mut().clear();
    assert!(admit_cold_build(&vcs, &child, false, None).is_ok());
    assert!(vcs.calls.borrow().is_empty());
    assert!(!admit_cold_build(&vcs, &root.join("missing"), false, None).unwrap_err().git);
}
