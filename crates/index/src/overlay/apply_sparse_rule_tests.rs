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
            sparse_leaves_out: Box::new(move |_| (sparseness == Sparse).then_some(false)),
        };
        let (result, left_out) = apply_sparse_rule(changes.clone(), &gone, &Default::default(), &membership, &|p| p == "kept");
        let expected = ChangeSet { changed: paths("kept"), removed: paths(removed), ..ChangeSet::default() };
        assert_eq!(result, expected, "{sparseness:?}");
        assert_eq!(left_out, paths(missing).into_iter().collect(), "{sparseness:?}");
    }
}

#[test]
fn apply_sparse_rule_checks_membership_before_disk_presence() {
    for (case, sparseness, path, committed, changed, left_out) in [
        ("left out, file on disk", Sparse, "outside", false, vec![], vec!["outside"]),
        ("left out, changed at HEAD", Sparse, "outside", true, vec!["outside"], vec![]),
        ("held, on disk", Sparse, "inside", false, vec!["inside"], vec![]),
        ("unknown membership, on disk", Unknown, "outside", false, vec!["outside"], vec![]),
    ] {
        let membership = SparseMembership {
            sparseness,
            left_out: ["outside".into()].into(),
            sparse_leaves_out: Box::new(move |_| (sparseness == Sparse).then_some(false)),
        };
        let changes = ChangeSet { changed: vec![path.into()], ..ChangeSet::default() };
        let diff = committed.then(|| path.to_owned()).into_iter().collect();
        let (result, excluded) = apply_sparse_rule(changes, &Default::default(), &diff, &membership, &|_| !committed);
        assert_eq!(result.changed, changed, "{case}");
        assert!(result.removed.is_empty(), "{case}");
        assert_eq!(excluded, left_out.into_iter().map(String::from).collect(), "{case}");
    }
}
