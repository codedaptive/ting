// codechi:test rit
//! A builder cold build of a git root supports a registered worktree overlay.

use ::builder::registry::ProjectKind;
use ::builder::{EnsureOutcome, InitAnswer};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::store::location::database_path;
use ::store::{LayeredStore, Store};

use crate::builder_process_support::{client_options, wait_for, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, temp_tree, write};
use crate::test_client::TestClient;

#[test]
fn zit_init_and_index_record_git_head_for_worktree_overlay() {
    let tree = temp_tree("builder-init-git-root");
    let repo = tree.root.join("repo");
    write(&repo, "a.rs", "pub fn base_marker() {}\n");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "a.rs"]);
    git(&repo, &["commit", "-q", "-m", "initial"]);
    let root = repo.to_str().unwrap();
    let mut options = client_options(&tree.root.join("state"), LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();

    let answer = client.init(root).unwrap();
    let InitAnswer::Built { build, .. } = answer else {
        panic!("expected a completed build: {answer:?}")
    };
    assert!(build.success);
    let initial_head = git(&repo, &["rev-parse", "HEAD"]);
    assert_eq!(
        Store::open_reader(&database_path(&repo)).unwrap().metadata(INDEXED_AT_COMMIT_KEY).unwrap(),
        Some(initial_head.clone()),
        "init must record HEAD"
    );

    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.into() });
    client.caught_up(root);
    write(&repo, "b.rs", "pub fn second_marker() {}\n");
    git(&repo, &["add", "b.rs"]);
    git(&repo, &["commit", "-q", "-m", "second"]);
    let second_head = git(&repo, &["rev-parse", "HEAD"]);
    assert_ne!(initial_head, second_head);
    assert!(client.index(root, false).unwrap().success);
    assert_eq!(
        Store::open_reader(&database_path(&repo)).unwrap().metadata(INDEXED_AT_COMMIT_KEY).unwrap(),
        Some(second_head),
        "index must record the new HEAD"
    );

    git(&repo, &["worktree", "add", "-q", "--detach", "../worktree", "HEAD"]);
    let worktree = std::fs::canonicalize(tree.root.join("worktree")).unwrap();
    write(&worktree, "worktree.rs", "pub fn worktree_only_marker() {}\n");
    let worktree_root = worktree.to_str().unwrap();
    let record = client.register(worktree_root, root, ProjectKind::Overlay).unwrap();
    assert_eq!(record.root, worktree_root);
    assert!(wait_for(|| client.ensure(worktree_root, None) == EnsureOutcome::Ready { root: worktree_root.into() }), "spec 70: layer did not become ready");
    client.caught_up(worktree_root);
    let base = Store::open_reader(&database_path(&repo)).unwrap();
    let overlay = LayeredStore::open_reader(&database_path(&worktree), Box::new(base)).unwrap().into_store();
    assert!(!overlay.nodes_by_name("worktree_only_marker").unwrap().is_empty());
}
