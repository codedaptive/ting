// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{count_changes_since_index, ChangesSinceIndexOptions, GitVcs, PendingChangeCounts};
use ::store::{location::database_path, LayeredStore, NodeReads, Store};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

#[test]
fn zit_overlay_clean_at_the_commit_over_a_base_with_an_uncommitted_change_is_fresh() {
    let tree = temp_tree("overlay-over-dirty-base");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "src/a.rs", "pub fn a() -> u8 { 1 }\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    write(&base, "src/a.rs", "pub fn a() -> u8 { 2 }\npub fn dirty_only() {}\n");
    git(&base, &["add", "src/a.rs"]);

    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let options = IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(index_repo(&base, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();

    let root = layer.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(&state);
    let answer = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(answer["result"]["kind"], "building", "rule 11: {answer}");
    assert!(jobs.wait_ended_ok("open", root), "rule 11: {:?}", jobs.all());
    let answer = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(answer["result"]["kind"], "ready", "rule 11: {answer}");
    let base_reader = Store::open_reader(&database_path(&base)).unwrap();
    assert!(base_reader.nodes_by_file("src/a.rs").unwrap().iter().any(|node| node.name == "dirty_only"), "rule 11: base must retain its dirty content");
    let reader = LayeredStore::open_reader(&database_path(&layer), Box::new(base_reader)).unwrap();
    let scan = ChangesSinceIndexOptions::default().scan;
    assert_eq!(count_changes_since_index(&layer, &reader, &scan).unwrap(), PendingChangeCounts {
        added: 0, modified: 0, removed: 0
    }, "rule 11: overlay must be fresh after its build");
    let nodes = reader.nodes_by_file("src/a.rs").unwrap();
    assert!(nodes.iter().any(|node| node.name == "a"), "rule 11: overlay must contain its committed file");
    assert!(!nodes.iter().any(|node| node.name == "dirty_only"), "rule 11: overlay must not expose the dirty base version");
    drop(reader);

    let answer = wire.request("sync", json!({"root": root}));
    assert_eq!(answer["ok"], true, "rule 11: {answer}");
    for kind in ["added", "modified", "removed"] {
        assert_eq!(answer["result"]["sync"][kind], json!([]), "rule 11: {answer}");
    }
    wire.close();
    serving.join().unwrap();
}
