// codechi:test zit
mod integration {
    use super::super::layered_failed_references_named_tests::fixture;

    #[test]
    fn zit_unpaired_keeps_missing_sources_skips_hidden_rows_and_maps_ids() {
        let f = fixture("failed-unpaired");
        let rows = f.layer.layered_failed_references_unpaired().unwrap();
        assert_eq!(
            rows.iter().map(|r| (r.reference_name.as_str(), r.row_id)).collect::<Vec<_>>(),
            [
                ("pkg.keep", Some(1)),
                ("pkg.orphan", Some(7)),
                ("pkg.replace", Some(4)),
                ("pkg.new", Some((1 << 40) | 2)),
                ("pkg.copied", Some(5)),
            ],
        );
    }
}
