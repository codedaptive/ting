//! `GitVcs` against real git, questions 3 to 6: the dirty paths, the files listing, what is ignored and the
//! ignore-rule files, the nested repositories and the untracked folders. Each fixture starts from `init_repo`
//! (README.md and src/deep/sub/leaf.ts committed); expected lists are written out by hand.

use std::path::Path;

use shared::{test_repo::{git, init_repo}, test_support::TempDir};
use ccvcslib::{GitVcs, Vcs, VcsError, WorkingCopyFiles};

use shared::test_repo::commit_all;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn dirty_paths_from_a_subfolder_name_both_ends_of_a_rename_and_an_untracked_file() {
    let tmp = TempDir::new("vcs-dirty");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["mv", "src/deep/sub/leaf.ts", "src/deep/sub/moved.ts"]);
    std::fs::write(repo.join("src/untracked.ts"), "u\n").unwrap();
    std::fs::write(repo.join("outside.ts"), "o\n").unwrap();
    assert_eq!(
        GitVcs::default().dirty_paths(&repo.join("src")),
        Ok(strings(&["deep/sub/leaf.ts", "deep/sub/moved.ts", "untracked.ts"])),
        "relative to src/, outside.ts left out"
    );
}

#[test]
fn files_lists_tracked_nested_and_untracked_but_not_ignored() {
    let tmp = TempDir::new("vcs-files");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\n").unwrap();
    commit_all(&repo, "ignore logs");
    assert_eq!(GitVcs::default().nested_repositories(&repo), Ok(vec![]));
    init_repo(&repo.join("vendor/nested"));
    git(&repo, &["add", "vendor/nested"]);
    std::fs::write(repo.join("debug.log"), "ignored\n").unwrap();
    std::fs::create_dir_all(repo.join("newdir")).unwrap();
    std::fs::write(repo.join("newdir/f.txt"), "f\n").unwrap();
    let expected = WorkingCopyFiles {
        tracked: strings(&[".gitignore", "README.md", "src/deep/sub/leaf.ts"]),
        nested: strings(&["vendor/nested"]),
        untracked: strings(&["newdir/f.txt"]),
    };
    assert_eq!(GitVcs::default().nested_repositories(&repo), Ok(expected.nested.clone()));
    assert_eq!(GitVcs::default().files(&repo), Ok(expected));
}

#[test]
fn is_ignored_reads_the_working_copys_rules() {
    let tmp = TempDir::new("vcs-is-ignored");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(repo.join("debug.log"), "x\n").unwrap();
    let vcs = GitVcs::default();
    assert_eq!(vcs.is_ignored(&repo, Path::new("debug.log")), Ok(true));
    assert_eq!(vcs.is_ignored(&repo, &repo.join("debug.log")), Ok(true), "an absolute path");
    assert_eq!(vcs.is_ignored(&repo, Path::new("README.md")), Ok(false));
    assert_eq!(vcs.is_ignored(&tmp.path, Path::new("debug.log")), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn ignored_folders_collapse_a_wholly_ignored_folder() {
    let tmp = TempDir::new("vcs-ignored-folders");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\nbuild/\n").unwrap();
    commit_all(&repo, "ignore rules");
    std::fs::create_dir_all(repo.join("build/deep")).unwrap();
    std::fs::write(repo.join("build/deep/out.bin"), "b\n").unwrap();
    std::fs::write(repo.join("build/top.bin"), "b\n").unwrap();
    std::fs::write(repo.join("debug.log"), "l\n").unwrap();
    std::fs::write(repo.join("src/trace.log"), "l\n").unwrap();
    assert_eq!(GitVcs::default().ignored_folders(&repo), Ok(strings(&["build/", "debug.log", "src/trace.log"])));
}

#[test]
fn untracked_folders_list_an_untracked_clone_as_one_entry() {
    let tmp = TempDir::new("vcs-untracked-clone");
    let repo = init_repo(&tmp.join("repo"));
    // A clone inside the working copy, never added: its own .git stops git at its top folder.
    std::fs::create_dir_all(repo.join("newdir/inner")).unwrap();
    std::fs::write(repo.join("newdir/inner/f.txt"), "f\n").unwrap();
    init_repo(&repo.join("clone"));
    std::fs::write(repo.join("loose.ts"), "l\n").unwrap();
    assert_eq!(GitVcs::default().untracked_folders(&repo), Ok(strings(&["clone/", "loose.ts", "newdir/"])));
}
