//! `GitVcs` against real git: the paths `git status` lists as uncommitted under a folder, each with what the working
//! tree holds there, as the fork's computeUncommittedHash collects them before hashing (4fdda779
//! src/extensions/host/fresh/checkpoint.ts:196-230). Expected ids come from plain `git hash-object`; expected orders
//! are the fork's sort as node prints it.

use std::fs;

use shared::{test_repo::{git, init_repo}, test_support::TempDir};
use ccvcslib::{GitVcs, PathContent, UncommittedPath, Vcs};

use shared::test_repo::{commit_all, git_out};

fn entry(path: &str, content: PathContent) -> UncommittedPath {
    UncommittedPath { path: path.as_bytes().to_vec(), content }
}

#[test]
fn uncommitted_paths_in_a_repository_whose_folder_name_ends_in_a_space_hashes_the_files() {
    let tmp = TempDir::new("vcs-uncommitted-space-top");
    let repo = init_repo(&tmp.join("repo "));
    fs::write(repo.join("README.md"), "# changed\n").unwrap();
    fs::write(repo.join("new.ts"), "export const n = 1;\n").unwrap();
    let readme = PathContent::Id(git_out(&repo, &["hash-object", "README.md"]));
    let new = PathContent::Id(git_out(&repo, &["hash-object", "new.ts"]));
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo),
        Ok(vec![entry("README.md", readme), entry("new.ts", new)])
    );
}

#[test]
fn uncommitted_paths_from_a_subfolder_lists_only_its_paths_relative_to_the_top() {
    let tmp = TempDir::new("vcs-uncommitted-subfolder");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "# changed\n").unwrap();
    fs::write(repo.join("src/deep/sub/leaf.ts"), "export const leaf = 2;\n").unwrap();
    fs::write(repo.join("src/deep/x.ts"), "export const x = 1;\n").unwrap();
    let leaf = PathContent::Id(git_out(&repo, &["hash-object", "src/deep/sub/leaf.ts"]));
    let x = PathContent::Id(git_out(&repo, &["hash-object", "src/deep/x.ts"]));
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo.join("src/deep")),
        Ok(vec![entry("src/deep/sub/leaf.ts", leaf), entry("src/deep/x.ts", x)])
    );
}

#[test]
fn uncommitted_paths_answers_a_deleted_file_as_missing() {
    let tmp = TempDir::new("vcs-uncommitted-deleted");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(GitVcs::default().uncommitted_paths(&repo), Ok(vec![]));
    fs::remove_file(repo.join("README.md")).unwrap();
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo),
        Ok(vec![entry("README.md", PathContent::Missing)])
    );
}

#[test]
fn uncommitted_paths_answers_a_changed_nested_repository_as_a_folder() {
    let tmp = TempDir::new("vcs-uncommitted-nested");
    let repo = init_repo(&tmp.join("repo"));
    let nested = init_repo(&repo.join("nested"));
    git(&repo, &["add", "nested"]);
    git(&repo, &["commit", "-q", "-m", "gitlink"]);
    fs::write(nested.join("README.md"), "# moved on\n").unwrap();
    commit_all(&nested, "nested moves on");
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo),
        Ok(vec![entry("nested", PathContent::Folder)])
    );
}

#[test]
fn uncommitted_paths_come_back_in_the_fork_order() {
    let tmp = TempDir::new("vcs-uncommitted-order");
    let repo = init_repo(&tmp.join("repo"));
    for name in ["\u{FF61}.ts", "\u{10000}.ts", "a.ts"] {
        fs::write(repo.join(name), "x\n").unwrap();
    }
    // Every file holds "x\n", whose blob id plain git prints for each.
    let id = PathContent::Id(git_out(&repo, &["hash-object", "a.ts"]));
    // node sorts the decoded names "a.ts", "\u{10000}.ts", "｡.ts" (JS `<` compares UTF-16 code units).
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo),
        Ok(vec![
            entry("a.ts", id.clone()),
            entry("\u{10000}.ts", id.clone()),
            entry("\u{FF61}.ts", id),
        ])
    );
}
