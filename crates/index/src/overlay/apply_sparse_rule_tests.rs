// codechi:test zut
use std::collections::BTreeSet;

use super::apply_sparse_rule::apply_sparse_rule;
use super::folder_sparseness::FolderSparseness;
use ::watcher::ChangeSet;

#[test]
fn a_missing_path_leaves_the_layer_only_in_a_whole_folder_or_when_version_control_reports_it_gone() {
    let paths = |list: &str| list.split_whitespace().map(String::from).collect::<Vec<_>>();
    let changes = ChangeSet {
        changed: paths("kept.rs unheld.rs deleted.rs kept.rs"),
        removed: paths("committed_delete.rs"),
        ..ChangeSet::default()
    };
    let gone: BTreeSet<String> = paths("deleted.rs committed_delete.rs").into_iter().collect();
    for (sparseness, removed) in [
        (FolderSparseness::Whole, "committed_delete.rs deleted.rs unheld.rs"),
        (FolderSparseness::Sparse, "committed_delete.rs deleted.rs"),
        (FolderSparseness::Unknown, "committed_delete.rs deleted.rs"),
    ] {
        let result = apply_sparse_rule(changes.clone(), &gone, sparseness, &|path| path == "kept.rs");
        let expected = ChangeSet { changed: paths("kept.rs"), removed: paths(removed), ..ChangeSet::default() };
        assert_eq!(result, expected, "{sparseness:?}");
    }
}
