// codechi:test zut
use super::folder_sparseness::FolderSparseness;
use super::layer_candidates::layer_candidates;
use ::watcher::ChangeSet;

#[test]
fn layer_candidates_include_base_edits_once_and_hide_base_additions_only_in_whole_trees() {
    for (folder, removed) in [
        (FolderSparseness::Whole, vec!["added.rs", "gone.rs"]),
        (FolderSparseness::Sparse, vec!["gone.rs"]),
    ] {
        let changes = ChangeSet {
            changed: vec!["both.rs".into(), "commit.rs".into()],
            removed: vec!["gone.rs".into()],
            ..ChangeSet::default()
        };
        let result = layer_candidates(
            changes,
            vec!["both.rs".into(), "edit.rs".into(), "added.rs".into()],
            vec!["scope.rs".into()],
            folder,
            &|path| path != "added.rs",
        );
        assert_eq!(result.changed, ["both.rs", "commit.rs", "edit.rs", "scope.rs"], "{folder:?}");
        assert_eq!(result.removed, removed, "{folder:?}");
    }
}
