// codechi:test zut
use super::folder_sparseness::FolderSparseness::{Sparse, Unknown, Whole};
use super::sparse_membership::SparseMembership;

#[test]
fn holds_distinguishes_excluded_paths_from_unknown_membership() {
    for (sparseness, inside, outside) in [
        (Whole, Some(true), Some(true)),
        (Sparse, Some(true), Some(false)),
        (Unknown, None, None),
    ] {
        let membership = SparseMembership {
            sparseness,
            left_out: ["outside".into()].into(),
            sparse_leaves_out: Box::new(|_| None),
        };
        assert_eq!(membership.holds("inside"), inside, "{sparseness:?}");
        assert_eq!(membership.holds("outside"), outside, "{sparseness:?}");
    }
}
