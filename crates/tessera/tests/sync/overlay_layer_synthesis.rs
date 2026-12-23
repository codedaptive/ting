// codechi:test zit
use ::index::overlay::{catch_up_overlay, sync_current_overlay};
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::shared::EdgeKind;
use ::store::Store;

use crate::support::{git, temp_tree, write};

#[test]
fn zit_one_file_overlay_sync_refreshes_held_file_synthesis() {
    let tree = temp_tree("overlay-layer-synthesis");
    let root = tree.root.join("base");
    write(&root, "a.ts", "export const a = { f() {} };\n");
    write(&root, "b.ts", "export const b = 1;\n");
    git(&root, &["init", "-q"]);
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
    let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
    assert!(index_repo(&root, &base, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap(), "HEAD"]);
    write(&worktree, "b.ts", "export const b = 2;\n");
    let (handle, result) = catch_up_overlay(
        &tree.root.join("overlay.db"),
        Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs,
        &worktree,
        false,
        &opts,
        &mut |_| {},
        None,
    ).unwrap();
    assert!(result.unwrap().success);
    assert!(handle.held_paths().unwrap().contains("b.ts"));
    write(&worktree, "b.ts", "import { a } from './a';\nexport const b = a.f;\n");
    let paths = ["b.ts".to_string()];
    assert!(sync_current_overlay(&handle, &vcs, &worktree, Some(&paths), &opts, None).unwrap().success);
    let source = handle.nodes_by_file("b.ts").unwrap().into_iter().find(|n| n.name == "b").unwrap();
    let target = handle.nodes_by_file("a.ts").unwrap().into_iter().find(|n| n.qualified_name == "a::f").unwrap();
    assert!(handle.edges_out_of(&[&source.id], &[EdgeKind::Calls]).unwrap().iter().any(|edge| {
        edge.target == target.id
            && edge.metadata.as_ref().and_then(|m| m.get("synthesizedBy")).and_then(|v| v.as_str()) == Some("const-alias")
    }));
    assert_eq!(handle.own_metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("0"));
}
