// codechi:test zut
use super::folder_sparseness::FolderSparseness;
use super::layer_candidates::layer_candidates;
use super::sparse_membership::SparseMembership;
use ::watcher::ChangeSet;

#[test]
fn layer_candidates_include_base_edits_once_and_remove_absent_recorded_paths_inside_the_cone() {
    for (folder, removed) in [
        (FolderSparseness::Whole, vec!["added.rs", "gone.rs", "outside.rs"]),
        (FolderSparseness::Sparse, vec!["added.rs", "gone.rs"]),
    ] {
        let changes = ChangeSet {
            changed: vec!["both.rs".into(), "commit.rs".into()],
            removed: vec!["gone.rs".into()],
            ..ChangeSet::default()
        };
        let result = layer_candidates(
            changes,
            vec!["both.rs".into(), "edit.rs".into(), "added.rs".into(), "outside.rs".into()],
            vec!["scope.rs".into()],
            &SparseMembership { sparseness: folder, left_out: ["outside.rs".into()].into() },
            &|path| !matches!(path, "added.rs" | "outside.rs"),
        );
        assert_eq!(result.changed, ["both.rs", "commit.rs", "edit.rs", "scope.rs"], "{folder:?}");
        assert_eq!(result.removed, removed, "{folder:?}");
    }
}
