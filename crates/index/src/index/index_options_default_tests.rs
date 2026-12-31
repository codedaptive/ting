// codechi:test zit

use super::IndexOptions;

#[test]
fn zit_the_default_leaves_scan_policy_to_the_entry_point_with_resolution() {
    let options = IndexOptions::default();
    assert_eq!(options.scan, None);
    assert_eq!(
        (
            options.threads,
            options.window,
            options.files_per_batch,
            options.resolve_batch
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(options.indexed_at, None);
    assert!(options.resolve && options.git.is_none() && !options.job_step && options.scope_digest.is_none());
    assert!(!options.commit_tree);
}
