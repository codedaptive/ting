// codechi:test zit

use ::index::{index_repo, read_index_status_facts, IndexOptions, NoSearchSink, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
use ::store::Store;

use crate::support::{git, temp_tree, write};

#[test]
fn zit_sparse_layer_status_preserves_frameworks_from_left_out_files() {
    let tree = temp_tree("sparse-frameworks-from-view");
    let main = tree.root.join("main");
    write(&main, "inside/a.rs", "pub fn inside() {}\n");
    write(&main, "outside/App.swift", "import SwiftUI\nimport UIKit\n");
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["config", "ccvcslib.trunk", "main"]);
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "base"]);
    let folder = tree.root.join("layer");
    git(&main, &["worktree", "add", "-q", "-b", "layer", folder.to_str().unwrap(), "main"]);
    git(&main, &["config", "branch.layer.ccvcslibparent", "main"]);

    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1_000), threads: 1, ..IndexOptions::default() };
    let result = index_repo(&folder, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(store.all_files().unwrap().iter().any(|file| file.path == "outside/App.swift"));
    let stamp = store.metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY).unwrap().unwrap();
    let frameworks: Vec<String> = serde_json::from_str(&stamp).unwrap();
    assert!(frameworks.iter().any(|name| name == "swiftui"), "{frameworks:?}");
    assert!(frameworks.iter().any(|name| name == "uikit"), "{frameworks:?}");

    git(&folder, &["sparse-checkout", "set", "--cone", "inside"]);
    assert!(!folder.join("outside/App.swift").exists());
    let facts = read_index_status_facts(&store, &folder).unwrap();
    assert!(facts.frameworks_changed.as_ref().is_none_or(|changes| changes.removed.is_empty()), "{facts:?}");
    assert!(!facts.reindex_recommended, "{facts:?}");
}
