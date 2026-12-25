// codechi:test zut
use crate::done::lineage::storage::storage_expected_steps;

#[test]
fn zut_storage_expected_steps() {
    for (levels, expected) in [
        (3, vec![
            "first-checkout", "checkout-2", "checkout-3", "compare-level-1", "compare-level-2",
            "expected-view", "edit", "pre-removed", "removed",
        ]),
        (8, vec![
            "first-checkout", "checkout-2", "checkout-3", "checkout-4", "checkout-5", "checkout-6",
            "checkout-7", "checkout-8", "compare-level-1", "compare-level-2", "compare-level-3",
            "compare-level-4", "compare-level-5", "compare-level-6", "compare-level-7",
            "expected-view", "edit", "pre-removed", "removed",
        ]),
        (9, vec![
            "first-checkout", "checkout-2", "checkout-3", "checkout-4", "checkout-5", "checkout-6",
            "checkout-7", "checkout-8", "checkout-9", "pre-removed", "removed",
        ]),
    ] {
        assert_eq!(storage_expected_steps(levels), expected, "{levels} levels");
    }
}
