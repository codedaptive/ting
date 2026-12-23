// codechi:test zut
use super::apply_sparse_rule::apply_sparse_rule;
use super::folder_sparseness::FolderSparseness::{Sparse, Unknown, Whole};
use super::sparse_membership::SparseMembership;
use ::watcher::ChangeSet;

#[test]
fn apply_sparse_rule_removes_missing_held_paths_and_reports_left_out_paths_separately() {
    let paths = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
    let changes = ChangeSet {
        changed: paths("kept untracked outside kept deleted"),
        removed: paths("gone excluded kept"),
        ..ChangeSet::default()
    };
    let gone = paths("deleted gone").into_iter().collect();
    for (sparseness, removed, missing) in [
        (Whole, "deleted excluded gone outside untracked", ""),
        (Sparse, "deleted gone untracked", "excluded outside"),
        (Unknown, "deleted gone", ""),
    ] {
        let membership = SparseMembership {
            sparseness,
            left_out: paths("outside excluded gone").into_iter().collect(),
        };
        let (result, left_out) = apply_sparse_rule(changes.clone(), &gone, &membership, &|p| p == "kept");
        let expected = ChangeSet { changed: paths("kept"), removed: paths(removed), ..ChangeSet::default() };
        assert_eq!(result, expected, "{sparseness:?}");
        assert_eq!(left_out, paths(missing).into_iter().collect(), "{sparseness:?}");
    }
}
