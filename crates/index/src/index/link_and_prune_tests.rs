// codechi:test zit
mod integration {
    use super::super::index_test_support::{empty_result, store_in};
    use super::super::link_and_prune::link_and_prune;
    use super::super::{IndexOptions, ResolutionOutcome};

    #[test]
    fn zit_link_and_prune_succeeds_unless_cancelled_and_leaves_resolution_not_run_when_it_does_not_resolve() {
        // (row, cancelled, options.resolve, success after)
        let rows = [
            ("resolve off, not cancelled: succeeds", false, false, true),
            ("resolve off, cancelled: fails", true, false, false),
            ("resolve on, cancelled: fails without resolving", true, true, false),
        ];
        for (row, cancelled, resolve, success) in rows {
            let (dir, store) = store_in("link-and-prune");
            let options = IndexOptions { resolve, ..IndexOptions::default() };
            let mut result = empty_result();
            result.cancelled = cancelled;
            link_and_prune(&store, &dir, &options, true, 7, &mut result, &mut |_| {});
            assert_eq!(result.success, success, "{row}");
            assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{row}: {:?}", result.resolution);
        }
    }
}
