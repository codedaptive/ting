// codechi:test rit
//! A pooled cold build's resolution progress: it starts at 0, rises strictly in steps of at most 100 and ends at the
//! total tried, with nothing left pending. It is validation, not a sync integration test, because it runs about 289 s in
//! debug; the pool only runs past `index_repo`'s default gate of 150,000 references, so the fixture holds 152,000.

use crate::support::temp_tree;

#[test]
fn rit_index_resolve_store_pooled_progress_strictly_rises_with_gaps_at_most_100() {
    let tree = temp_tree("parallel-p3-index-progress");
    let root = tree.root.join("repo");
    // This existing fixture makes 152,000 Calls alone, above the index adapter's default 150,000 gate.
    crate::parallel_resolution_support::fixture(&root, 760);
    let (store, stored, total, edges, reports) =
        crate::parallel_resolution_support::build(&root, &tree.root.join("pooled.db"), true);

    assert!(
        stored >= 152_000,
        "the pool's upfront threshold must be reached: {stored}"
    );
    assert!(
        total >= 152_000 && edges > 0,
        "tried {total}, wrote {edges}"
    );
    assert_eq!(store.counts().unwrap().pending_references, 0);
    assert_eq!(reports.first(), Some(&0), "{reports:?}");
    assert!(reports.windows(2).all(|w| w[0] < w[1]), "{reports:?}");
    assert!(
        reports.windows(2).all(|w| w[1] - w[0] <= 100),
        "{reports:?}"
    );
    assert_eq!(reports.last(), Some(&total), "{reports:?}");
}
