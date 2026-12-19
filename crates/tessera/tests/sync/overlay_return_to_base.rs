// codechi:test zit
use ::index::overlay::{catch_up_overlay, sync_current_overlay};
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::shared::EdgeKind;
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::Store;
use crate::support::{git, temp_tree, write};

#[test]
fn zit_a_path_reverted_to_base_content_leaves_the_layer_and_its_referrer_binds_the_base_symbol() {
    let tree = temp_tree("overlay-return-to-base");
    let root = tree.root.join("base");
    write(&root, "src/lib.rs", "#[path = \"../p.rs\"] mod p;\n#[path = \"../r.rs\"] mod r;\n");
    write(&root, "p.rs", "pub fn target() {}\n");
    write(&root, "r.rs", "pub fn caller() {}\n");
    git(&root, &["init", "-q"]);
    write(&root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let opts = IndexOptions {
        indexed_at: Some(1_000),
        threads: 1,
        files_per_batch: 1,
        resolve: true,
        git: Some(&vcs),
        ..IndexOptions::default()
    };
    let base = Store::open_writer(&database_path(&root)).unwrap();
    assert!(index_repo(&root, &base, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap(), "HEAD"]);
    write(&worktree, "r.rs", "use crate::p::target;\npub fn caller() { target(); }\n");
    let (handle, _) = catch_up_overlay(
        &database_path(&worktree),
        Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs,
        &worktree,
        false,
        &opts,
        &mut |_| {},
        None,
    )
    .unwrap();
    let base_reader = Store::open_reader(base.path()).unwrap();
    let base_hash = base.file_by_path("p.rs").unwrap().unwrap().content_hash;
    write(&worktree, "p.rs", "pub fn other() {}\npub fn target() {}\n");
    assert!(sync_current_overlay(&handle, &base_reader, &vcs, &worktree, None, &opts).unwrap().success);
    assert!(handle.held_paths().unwrap().contains("p.rs"));
    assert_ne!(handle.file_by_path("p.rs").unwrap().unwrap().content_hash, base_hash);

    git(&worktree, &["checkout", "--", "p.rs"]);
    assert!(sync_current_overlay(&handle, &base_reader, &vcs, &worktree, None, &opts).unwrap().success);
    let held = handle.held_paths().unwrap();
    assert!(!held.contains("p.rs"));
    assert!(held.contains("r.rs"));
    assert_eq!(handle.file_by_path("p.rs").unwrap().unwrap().content_hash, base_hash);
    let base_nodes = base.nodes_by_file("p.rs").unwrap();
    let merged_nodes = handle.nodes_by_file("p.rs").unwrap();
    assert_eq!(
        merged_nodes.iter().map(|n| &n.id).collect::<Vec<_>>(),
        base_nodes.iter().map(|n| &n.id).collect::<Vec<_>>()
    );
    let target = base_nodes.iter().find(|n| n.name == "target").unwrap();
    let caller = handle.nodes_by_file("r.rs").unwrap().into_iter().find(|n| n.name == "caller").unwrap();
    assert!(handle.edges_out_of(&[&caller.id], &[]).unwrap().iter().any(|edge| {
        edge.kind == EdgeKind::Calls && edge.target == target.id
    }));
}
