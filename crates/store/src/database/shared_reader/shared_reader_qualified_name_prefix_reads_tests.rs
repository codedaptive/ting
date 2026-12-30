// codechi:test zit
mod integration {
    use super::super::open_shared_base_reader;
    use crate::database::test_store::seeded;

    #[test]
    fn zit_nodes_by_qualified_name_prefix_delegates_to_shared_base() {
        let (dir, store) = seeded("shared-qualified-name-prefix");
        drop(store);
        let reader = open_shared_base_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let cases: &[(&str, &[&str])] = &[("a.ts::", &["a1", "a2"]), ("missing", &[])];
        for &(prefix, expected) in cases {
            let nodes = reader.nodes_by_qualified_name_prefix(prefix).unwrap();
            assert_eq!(nodes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), expected, "prefix {prefix:?}");
        }
    }
}
