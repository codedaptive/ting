//! `GitVcs` against real git, the questions blast and orphans ask: the revision a name refers to (1), the
//! changes since a revision or in the last one (2), whether tracked content differs from the checked-out revision
//! (3) and the common ancestor with the checked-out revision (9). Expected answers come from plain git on the same
//! fixture (`init_repo`: README.md and src/deep/sub/leaf.ts) or are written out by hand.

use std::fs;
use std::path::Path;

use shared::{test_repo::{git, init_repo}, test_support::TempDir};
use ccvcslib::{GitVcs, Revision, Vcs, VcsError};

use shared::test_repo::{commit_all, git_out};

fn head(repo: &Path) -> Revision {
    Revision(git_out(repo, &["rev-parse", "HEAD"]))
}

#[test]
fn resolve_revision_names_the_commit_of_a_branch_tag_head_or_id() {
    let tmp = TempDir::new("vcs-resolve");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "feature"]);
    git(&repo, &["tag", "-a", "v1", "-m", "v1"]);
    let id = git_out(&repo, &["rev-parse", "HEAD"]);
    for name in ["feature", "v1", "HEAD", id.as_str()] {
        let expected = git_out(&repo, &["rev-parse", &format!("{name}^{{commit}}")]);
        assert_eq!(GitVcs::default().resolve_revision(&repo, name), Ok(Some(Revision(expected))), "{name}");
    }
}

#[test]
fn resolve_revision_is_none_for_an_unknown_or_option_like_name() {
    let tmp = TempDir::new("vcs-resolve-none");
    let repo = init_repo(&tmp.join("repo"));
    let out = tmp.join("out");
    assert_eq!(GitVcs::default().resolve_revision(&repo, "no-such-branch"), Ok(None));
    for name in [format!("--output={}", out.display()), "-h".to_string()] {
        assert_eq!(GitVcs::default().resolve_revision(&repo, &name), Ok(None), "{name}");
    }
    assert!(!out.exists(), "an option-like name never reaches git");
    assert_eq!(GitVcs::default().resolve_revision(&tmp.path, "HEAD"), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn common_ancestor_is_where_a_branch_was_cut() {
    let tmp = TempDir::new("vcs-ancestor");
    let repo = init_repo(&tmp.join("repo"));
    let cut = head(&repo);
    git(&repo, &["checkout", "-q", "-b", "side"]);
    fs::write(repo.join("side.ts"), "s\n").unwrap();
    commit_all(&repo, "side");
    git(&repo, &["checkout", "-q", "-"]);
    fs::write(repo.join("main.ts"), "m\n").unwrap();
    commit_all(&repo, "main");
    assert_eq!(GitVcs::default().common_ancestor(&repo, "side"), Ok(Some(cut)));
    for name in ["--all", "-h"] {
        assert_eq!(GitVcs::default().common_ancestor(&repo, name), Ok(None), "{name}");
    }
    assert!(matches!(GitVcs::default().common_ancestor(&repo, "no-such-branch"), Err(VcsError::Failed(_))));
}

#[test]
fn common_ancestor_is_none_without_shared_history() {
    let tmp = TempDir::new("vcs-ancestor-orphan");
    let repo = init_repo(&tmp.join("repo"));
    let first_branch = git_out(&repo, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&repo, &["checkout", "-q", "--orphan", "other"]);
    git(&repo, &["rm", "-rfq", "."]);
    fs::write(repo.join("other.ts"), "o\n").unwrap();
    commit_all(&repo, "other root");
    assert_eq!(GitVcs::default().common_ancestor(&repo, &first_branch), Ok(None));
}

#[test]
fn tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only() {
    let tmp = TempDir::new("vcs-tracked");
    let repo = init_repo(&tmp.join("repo"));
    let tracked = |dir: &Path| GitVcs::default().tracked_changes(dir);
    assert_eq!(tracked(&repo), Ok(false), "clean");
    fs::write(repo.join("untracked.ts"), "u\n").unwrap();
    assert_eq!(tracked(&repo), Ok(false), "only an untracked file");
    fs::write(repo.join("README.md"), "# edited\n").unwrap();
    assert_eq!(tracked(&repo), Ok(true), "unstaged edit");
    assert_eq!(tracked(&repo.join("src")), Ok(false), "the edit is outside src/");
    git(&repo, &["add", "README.md"]);
    assert_eq!(tracked(&repo), Ok(true), "staged edit only");
    commit_all(&repo, "edit");
    assert_eq!(tracked(&repo), Ok(false), "committed");
}
