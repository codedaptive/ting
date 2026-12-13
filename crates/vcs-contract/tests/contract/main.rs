//! The same checkout steps and assertions run against both clients.
mod history;
mod layout;
mod tree;
mod errors;
use ccvcslib::{ChangesSince, GitVcs, Revision, Vcs, VcsError};
use shared::test_repo::{add_worktree, git, TempDir};
use std::fs;
use std::path::Path;
use vcs_fake::{Repository, Step};

fn disk(root: &Path, step: Step<'_>) {
    match step {
        Step::Write(p, text) => {
            let file = root.join(p);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        Step::Remove(p) => fs::remove_file(root.join(p)).unwrap(),
        Step::Ignore(p) => fs::write(root.join(".git/test-repo-excludes"), format!("{p}/\n")).unwrap(),
        Step::LeaveOut(p) => {
            git(root, &["update-index", "--skip-worktree", p]);
            fs::remove_file(root.join(p)).unwrap();
        }
        Step::Link(path) => add_worktree(root, path),
        Step::BrokenMarker => fs::write(root.join(".git"), "broken").unwrap(),
    }
}

fn commit(vcs: &impl ccvcslib::VcsWrites, dir: &Path) -> Revision {
    let id = vcs.commit_index(dir, "test", "test@example.org", "snapshot").unwrap();
    assert!(matches!(id.0.len(), 40 | 64) && id.0.bytes().all(|b| b.is_ascii_hexdigit()));
    id
}

fn contract(vcs: &impl Vcs, init: impl Fn(&Path), apply: impl Fn(&Path, Step<'_>)) {
    let tmp = TempDir::new("vcs-contract");
    let main = tmp.join("main");
    let linked = tmp.join("linked");
    let inner = main.join("inner");
    let broken = tmp.join("broken");
    fs::create_dir(&broken).unwrap();
    init(&main);
    apply(&main, Step::Write("README.md", "first\n"));
    apply(&main, Step::Write("src/deep/sub/leaf.ts", "leaf\n"));
    ccvcslib::VcsWrites::stage_all(vcs, &main).unwrap();
    let first = commit(vcs, &main);
    assert_eq!(vcs.changes(&main, &ChangesSince::LastRevision), Ok(None));
    tree::clean_tree(vcs, &main);
    tree::outside_tree(vcs, &tmp);
    assert_eq!(vcs.revision(&tmp), Err(VcsError::NotAWorkingCopy));
    assert_eq!(vcs.resolve_revision(&tmp, "HEAD"), Err(VcsError::NotAWorkingCopy));
    apply(&main, Step::Link(&linked));
    apply(&broken, Step::BrokenMarker);
    layout::paths(vcs, &tmp);
    tree::linked_tree(vcs, &linked, &main);
    apply(&linked, Step::Write("new.ts", "new\n"));
    assert!(!vcs.tracked_changes(&linked).unwrap());
    ccvcslib::VcsWrites::stage_all(vcs, &linked).unwrap();
    assert!(vcs.tracked_changes(&linked).unwrap());
    let next = commit(vcs, &linked);
    history::history(vcs, &linked, &first, &next);
    layout::worktrees(vcs, &tmp, &first, &next);
    apply(&linked, Step::LeaveOut("src/deep/sub/leaf.ts"));
    tree::sparse_tree(vcs, &linked);
    let nested = main.join("nested");
    init(&nested);
    let pin = commit(vcs, &nested);
    vcs.record_nested_repository(&main, "nested", &pin).unwrap();
    commit(vcs, &main);
    commit(vcs, &nested);
    tree::nested_tree(vcs, &main);
    init(&inner);
    layout::layout(vcs, &tmp);
    let inside = main.join("inside");
    apply(&main, Step::Link(&inside));
    assert_eq!(repo_state_worktrees::classify_nested_repository_vcs(vcs, &inside, &main),
        repo_state_worktrees::NestedVerdict::NotNested);
    init(&broken.join("inner"));
    layout::index_failure(vcs, &broken);
    apply(&nested, Step::Ignore("build"));
    apply(&nested, Step::Write("README.md", "tracked"));
    vcs.stage_all(&nested).unwrap();
    commit(vcs, &nested);
    apply(&nested, Step::Write("build/a", "ignored"));
    apply(&nested, Step::Write("new.ts", "new"));
    apply(&nested, Step::Remove("README.md"));
    tree::dirty_tree(vcs, &nested);
}

#[test]
fn real_git() {
    contract(&GitVcs::default(), |root| {
        fs::create_dir_all(root).unwrap();
        git(root, &["init", "-q", "-b", "main"]);
    }, disk);
}

#[test]
fn in_memory() {
    let repo = Repository::default();
    contract(&repo, |root| {
        fs::create_dir_all(root).unwrap();
        Vcs::make_repository(&repo, root).unwrap();
    }, |root, step| {
        if let Step::Link(path) = &step { fs::create_dir_all(path).unwrap(); }
        repo.apply(root, step).unwrap();
    });
}
