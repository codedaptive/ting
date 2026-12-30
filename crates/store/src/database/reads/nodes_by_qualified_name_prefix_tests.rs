// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::database::StoreBatch;
    use crate::{QualifiedNamePrefixReads, Store};

    #[test]
    fn zit_nodes_by_qualified_name_prefix_selects_literal_prefixes_in_order() {
        let (_dir, store) = writer("qualified-name-prefix");
        let nodes = [
            node("b", "match", "b.ts", 1),
            node("a-late", "match-late", "a.ts", 4),
            node("a-z", "match-z", "a.ts", 1),
            node("a-a", "match-a", "a.ts", 1),
            node("upper", "Upper", "c.ts", 1),
            node("under", "a_b", "n", 1),
            node("under-other", "axb", "n", 2),
            node("percent", "a%c", "n", 3),
            node("percent-other", "abc", "n", 4),
            node("supplementary", "\u{1F600}x", "s", 1),
            ::shared::Node { qualified_name: "s:;".into(), ..node("past", "past", "s", 2) },
        ];
        store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
        let cases: &[(&str, &[&str])] = &[
            ("a.ts::match-a", &["a-a"]),
            ("a.ts::match", &["a-a", "a-z", "a-late"]),
            ("missing", &[]),
            ("c.ts::upper", &[]),
            ("n::a_", &["under"]),
            ("n::a%", &["percent"]),
            ("s::", &["supplementary"]),
            ("", &["a-a", "a-z", "a-late", "b", "upper", "under", "under-other", "percent", "percent-other", "supplementary", "past"]),
        ];
        for &(prefix, expected) in cases {
            let actual: Vec<_> = store.nodes_by_qualified_name_prefix(prefix).unwrap()
                .into_iter().map(|node| node.id).collect();
            assert_eq!(actual, expected, "prefix {prefix:?}");
            assert_eq!(<Store as QualifiedNamePrefixReads>::nodes_by_qualified_name_prefix(&store, prefix).unwrap(), store.nodes_by_qualified_name_prefix(prefix).unwrap(), "prefix {prefix:?}");
        }
    }
}
