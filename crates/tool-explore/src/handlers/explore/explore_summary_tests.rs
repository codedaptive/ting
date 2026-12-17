// codechi:test rit
use super::{
    explore_summary::explore_summary,
    explore_test_fixture::{gather, ranked, section},
};
#[test]
fn only_surviving_source_counts_and_pinned_names_are_visible() {
    let mut g = gather();
    g.pinned.push("src/a.ts".into());
    assert_eq!(
        explore_summary(&g, &ranked(), &[section()], ""),
        "Found 1 symbol across 1 file. 1 file pinned from the query."
    );
    let mut suppressed = section();
    suppressed.body.clear();
    assert!(!explore_summary(&g, &ranked(), &[suppressed], "").contains("pinned from the query"));
}
