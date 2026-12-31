// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::QualifiedNamePrefixReads;

    #[test]
    fn zit_qualified_name_prefix_is_net_of_shadowed_rows() {
        let f = fixture("merged-qualified-name-prefix");
        let cases: &[(&str, &[&str])] = &[
            ("a.ts::", &["new-a"]),
            ("a.ts::match-e", &["new-a"]),
            ("b.ts::match-", &["b1", "b2"]),
            ("b.ts::match_", &[]),
            ("d.ts::", &[]),
            ("", &["new-a", "b1", "b2"]),
        ];
        for &(prefix, expected) in cases {
            let rows = f.layer.nodes_by_qualified_name_prefix(prefix).unwrap();
            assert_eq!(rows.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), expected, "prefix {prefix:?}");
            assert_eq!(rows, f.oracle.nodes_by_qualified_name_prefix(prefix).unwrap(), "prefix {prefix:?}");
        }
    }
}
