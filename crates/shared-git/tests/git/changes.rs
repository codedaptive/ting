//! Changes since a revision, including the patch when Git can read the blobs.

use std::fs;
use std::path::Path;
use std::process::Command;

use shared::{test_repo::{git, init_repo}, test_support::TempDir};
use ccvcslib::{ChangeKind, ChangedPath, Changes, ChangesSince, GitVcs, Revision, Vcs, VcsError};

use shared::test_repo::{commit_all, git_out};

fn changed(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.into(), kind }
}

fn head(repo: &Path) -> Revision {
    Revision(git_out(repo, &["rev-parse", "HEAD"]))
}

fn since(revision: &Revision) -> ChangesSince {
    ChangesSince::Revision(revision.clone())
}

#[test]
fn changes_since_refuses_anything_but_a_revision_id() {
    let tmp = TempDir::new("vcs-changes-id");
    let repo = init_repo(&tmp.join("repo"));
    for name in ["HEAD", "--all"] {
        assert_eq!(
            GitVcs::default().changes(&repo, &since(&Revision(name.into()))),
            Err(VcsError::Failed("not a revision id".into())),
            "{name}"
        );
    }
}

#[test]
fn changes_since_a_revision_reach_the_working_tree_but_not_untracked_files() {
    let tmp = TempDir::new("vcs-changes-tree");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    assert_eq!(GitVcs::default().changes(&repo, &since(&base)), Ok(Some(Changes { paths: vec![], patch: Some(String::new()) })));
    fs::write(repo.join("committed.ts"), "c\n").unwrap();
    commit_all(&repo, "committed");
    fs::write(repo.join("staged.ts"), "s\n").unwrap();
    git(&repo, &["add", "staged.ts"]);
    fs::write(repo.join("README.md"), "# unstaged\n").unwrap();
    fs::write(repo.join("untracked.ts"), "u\n").unwrap();
    let found = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap();
    assert_eq!(
        found.paths,
        [
            changed("README.md", ChangeKind::Changed),
            changed("committed.ts", ChangeKind::Added),
            changed("staged.ts", ChangeKind::Added),
        ]
    );
}

#[test]
fn changes_report_a_move_as_renamed_from_the_old_path() {
    let tmp = TempDir::new("vcs-changes-rename");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    git(&repo, &["mv", "src/deep/sub/leaf.ts", "src/moved.ts"]);
    let found = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap();
    assert_eq!(found.paths, [changed("src/moved.ts", ChangeKind::Renamed { from: "src/deep/sub/leaf.ts".into() })]);
}

#[test]
fn changes_patch_has_no_context_lines() {
    let tmp = TempDir::new("vcs-changes-patch");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "one\ntwo\nthree\n").unwrap();
    let base = Revision(commit_all(&repo, "three lines"));
    fs::write(repo.join("README.md"), "ONE\ntwo\nthree\n").unwrap();
    let patch = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap().patch.unwrap();
    assert!(patch.contains("+++ b/README.md"), "{patch}");
    let hunk = &patch[patch.find("@@ -1 +1 @@").expect("a one-line hunk")..];
    assert_eq!(hunk.lines().skip(1).collect::<Vec<_>>(), ["-one", "+ONE"], "{patch}");
}

#[test]
fn changes_asked_from_a_subfolder_are_relative_to_it_and_stay_inside_it() {
    let tmp = TempDir::new("vcs-changes-sub");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    fs::write(repo.join("README.md"), "# edited\n").unwrap();
    fs::write(repo.join("src/deep/sub/leaf.ts"), "export const leaf = 2;\n").unwrap();
    let found = GitVcs::default().changes(&repo.join("src"), &since(&base)).unwrap().unwrap();
    assert_eq!(found.paths, [changed("deep/sub/leaf.ts", ChangeKind::Changed)]);
    let patch = found.patch.unwrap();
    assert!(patch.contains("+++ b/deep/sub/leaf.ts"), "{patch}");
    assert!(!patch.contains("README"), "{patch}");
}

#[test]
fn changes_keep_the_paths_with_no_patch_when_only_the_patch_pass_fails() {
    let tmp = TempDir::new("vcs-changes-no-patch");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    // A deleted file's status line needs only the ids git already has; its patch must read the old content. With
    // that blob gone, the patch pass alone fails.
    let blob = git_out(&repo, &["rev-parse", &format!("{}:README.md", base.0)]);
    let object = repo.join(".git/objects").join(&blob[..2]).join(&blob[2..]);
    let mut writable = fs::metadata(&object).unwrap().permissions();
    writable.set_readonly(false);
    fs::set_permissions(&object, writable).unwrap();
    fs::remove_file(object).unwrap();
    fs::remove_file(repo.join("README.md")).unwrap();
    let plain_git =
        |args: &[&str]| Command::new("git").args(args).current_dir(&repo).output().unwrap().status.success();
    assert!(plain_git(&["diff", "--name-status", &base.0, "--"]), "the status pass still succeeds");
    assert!(!plain_git(&["diff", &base.0, "--"]), "the patch pass fails");
    assert_eq!(
        GitVcs::default().changes(&repo, &since(&base)),
        Ok(Some(Changes { paths: vec![changed("README.md", ChangeKind::Deleted)], patch: None }))
    );
}

#[test]
fn changes_in_the_last_revision_are_its_own_and_none_without_a_parent() {
    let tmp = TempDir::new("vcs-changes-last");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(GitVcs::default().changes(&repo, &ChangesSince::LastRevision), Ok(None), "single commit");
    fs::write(repo.join("second.ts"), "2\n").unwrap();
    commit_all(&repo, "second");
    fs::write(repo.join("README.md"), "# after the last commit\n").unwrap();
    let found = GitVcs::default().changes(&repo, &ChangesSince::LastRevision).unwrap().unwrap();
    assert_eq!(found.paths, [changed("second.ts", ChangeKind::Added)]);
    let patch = found.patch.unwrap();
    assert!(patch.contains("+++ b/second.ts"), "{patch}");
    assert!(!patch.contains("README"), "{patch}");
}
