// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::EnsureOutcome;
use ::index::{index_repo, NoSearchSink, INDEXED_AT_COMMIT_KEY, SCOPE_DIGEST_KEY};
use ::repo_state::GitVcs;
use ::store::{location::database_path, IndexCompletion, Store, StoreBatch};

use crate::builder_process_support::{client_options, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, options, temp_tree, write};
use crate::test_client::TestClient;

#[derive(Clone, Copy)]
enum Case {
    Plain,
    Overlay,
    OldScope,
    Incomplete,
    Replaced,
}

fn zit_sync_root_behind_head_records_head(name: &str, case: Case) {
    let tree = temp_tree(name);
    let root = tree.root.join("root");
    let state = tree.root.join("state");
    write(&root, "src/lib.rs", "pub fn first() {}\n");
    write(&root, ".gitignore", ".ccting/\n");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "src/lib.rs", ".gitignore"]);
    git(&root, &["commit", "-q", "-m", "C1"]);
    let c1 = git(&root, &["rev-parse", "HEAD"]);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    assert!(index_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success, "{name}");
    store.close().unwrap();
    let staged = tree.root.join("staged.db");
    if matches!(case, Case::Replaced) {
        let store = Store::open_writer(&staged).unwrap();
        assert!(index_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success, "{name}");
        store.close().unwrap();
    }
    if matches!(case, Case::Overlay | Case::OldScope) {
        let layer = tree.root.join("layer");
        git(&root, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        register_project_over(&state, &layer, &RegisterOptions {
            base: Some(root.to_str().unwrap().into()),
            kind: Some(ProjectKind::Overlay),
            ..Default::default()
        }, &vcs).unwrap();
    }
    let mut client_opts = client_options(&state, LIMIT);
    client_opts.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    let guard = TestClient::start(client_opts);
    let client = guard.client.as_ref().unwrap();
    let root_str = root.to_str().unwrap();
    assert_eq!(client.ensure(root_str, None), EnsureOutcome::Ready { root: root_str.into() }, "{name}");
    client.caught_up(root_str);
    if matches!(case, Case::OldScope) {
        let store = Store::open_writer(&db).unwrap();
        store.finish_index_job_removing(&StoreBatch::default(), &[], &[SCOPE_DIGEST_KEY], 1).unwrap();
        assert_eq!(store.metadata(SCOPE_DIGEST_KEY).unwrap(), None, "{name}");
        store.close().unwrap();
    }
    if matches!(case, Case::Incomplete) {
        let store = Store::open_writer(&db).unwrap();
        store.begin_index_job(1).unwrap();
        assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete, "{name}");
        store.close().unwrap();
    }
    if matches!(case, Case::Replaced) {
        std::fs::rename(&staged, &db).unwrap();
    }
    let before = Store::open_reader(&db).unwrap();
    assert_eq!(before.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(c1), "{name}: setup revision");
    let writes = before.write_count().unwrap();
    drop(before);
    write(&root, "src/lib.rs", "pub fn first() {}\npub fn added_in_c2() {}\n");
    git(&root, &["add", "src/lib.rs"]);
    git(&root, &["commit", "-q", "-m", "C2"]);
    let c2 = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(git(&root, &["status", "--porcelain"]), "", "{name}: worktree must be clean");
    let answer = client.sync_result_in(root_str, None).unwrap();
    assert!(answer.success, "{name}: {answer:?}");
    assert_eq!(answer.modified, vec!["src/lib.rs".to_string()], "{name}: changed files");
    let fresh = Store::open_reader(&db).unwrap();
    assert_eq!(fresh.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(c2), "{name}: recorded revision");
    assert!(!fresh.nodes_by_name("added_in_c2").unwrap().is_empty(), "{name}: C2 symbol missing");
    assert_eq!(fresh.write_count().unwrap(), writes + 1, "{name}: write count");
    if matches!(case, Case::Incomplete) {
        assert_eq!(fresh.own_completion().unwrap(), IndexCompletion::Complete, "{name}: completion");
    }
}

#[test]
fn zit_sync_root_behind_plain() {
    zit_sync_root_behind_head_records_head("zit_sync_root_behind_plain", Case::Plain);
}

#[test]
fn zit_sync_root_behind_overlay() {
    zit_sync_root_behind_head_records_head("zit_sync_root_behind_overlay", Case::Overlay);
}

#[test]
fn zit_sync_root_behind_old_scope() {
    zit_sync_root_behind_head_records_head("zit_sync_root_behind_old_scope", Case::OldScope);
}

#[test]
fn zit_sync_root_behind_incomplete() {
    zit_sync_root_behind_head_records_head("zit_sync_root_behind_incomplete", Case::Incomplete);
}

#[test]
fn zit_sync_root_behind_replaced() {
    zit_sync_root_behind_head_records_head("zit_sync_root_behind_replaced", Case::Replaced);
}
