// codechi:test rit
mod integration {
    use super::super::layered_failed_references_named_tests::fixture;

    #[test]
    fn visible_candidates_use_merged_ids_including_in_place_copies() {
        let f = fixture("layered-candidates");
        let names = ["keep", "hidden", "tomb", "replace", "copied", "pending", "orphan", "new"];
        let rows = f.layer.layered_failed_retryable_candidates(&names).unwrap();
        let mut ids: Vec<_> = rows.iter().map(|r| (r.row_id, r.key.reference_name.as_str())).collect();
        ids.sort_unstable();
        assert_eq!(ids, [
            (1, "pkg.keep"), (4, "pkg.replace"), (5, "pkg.copied"), (7, "pkg.orphan"),
            ((1_i64 << 40) | 2, "pkg.new"),
        ]);
    }
}
