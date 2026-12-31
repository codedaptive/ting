// codechi:test zit
//! The fork's LIKE scan: filters, exclude-prefix, default and signed limits, and SQLite length order.

mod integration {
    use ::shared::Language;
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::NameSubstringOptions;
    use crate::StoreBatch;

    #[test]
    fn zit_substring_like_filters_and_length_order() {
        let (_dir, store) = writer("substring-options");
        let mut nodes = vec![
            node("long", "TransportSearchAction", "a.ts", 1),
            node("short", "xSearch", "a.ts", 2),
            node("prefix", "Search", "a.ts", 3),
            node("class", "aSearch", "a.ts", 4),
            node("rust", "bSearch", "a.rs", 5),
        ];
        nodes[3].kind = NodeKind::Class;
        nodes[4].language = Language::Rust;
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..StoreBatch::default()
            })
            .unwrap();
        let options = NameSubstringOptions {
            kinds: vec![NodeKind::Function],
            languages: vec![Language::Typescript],
            exclude_prefix: true,
            ..Default::default()
        };
        let found = store.nodes_by_name_substring("Search", &options).unwrap();
        assert_eq!(
            found.iter().map(|h| h.node.id.as_str()).collect::<Vec<_>>(),
            ["short", "long"]
        );
        assert!(found.iter().all(|h| h.score == 1.0));
        let one = NameSubstringOptions {
            limit: 1,
            ..options
        };
        assert_eq!(
            store.nodes_by_name_substring("Search", &one).unwrap().len(),
            1
        );
    }

    #[test]
    fn zit_substring_like_is_ascii_case_insensitive_but_does_not_fold_unicode() {
        let (_dir, store) = writer("substring-like");
        let nodes = [
            node("a", "XSEARCH", "a.ts", 1),
            node("b", "xSéarch", "a.ts", 2),
            node("c", "xSÉarch", "a.ts", 3),
            node("d", "xS_", "a.ts", 4),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..Default::default()
            })
            .unwrap();
        let options = NameSubstringOptions::default();
        assert_eq!(
            store.nodes_by_name_substring("search", &options).unwrap()[0]
                .node
                .id,
            "a"
        );
        assert_eq!(
            store
                .nodes_by_name_substring("Séarch", &options)
                .unwrap()
                .iter()
                .map(|h| h.node.id.as_str())
                .collect::<Vec<_>>(),
            ["b"]
        );
        assert_eq!(
            store.nodes_by_name_substring("S_", &options).unwrap().len(),
            4
        );
        assert_eq!(
            store.nodes_by_name_substring("%", &options).unwrap().len(),
            4
        );
        assert!(store
            .nodes_by_name_substring(
                "%",
                &NameSubstringOptions {
                    exclude_prefix: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .is_empty());
    }

    #[test]
    fn zit_substring_limits_default_to_thirty_zero_is_empty_and_negative_is_unbounded() {
        let (_dir, store) = writer("substring-limits");
        let nodes: Vec<_> = (0..35)
            .map(|i| node(&format!("{i}"), &format!("x{i}"), "a.ts", i + 1))
            .collect();
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(NameSubstringOptions::default().limit, 30);
        for (limit, expected) in [(30, 30), (0, 0), (-1, 35), (i64::MAX, 35)] {
            let options = NameSubstringOptions {
                limit,
                ..Default::default()
            };
            assert_eq!(
                store.nodes_by_name_substring("", &options).unwrap().len(),
                expected
            );
        }
        assert!(store
            .nodes_by_name_substring(
                "",
                &NameSubstringOptions {
                    exclude_prefix: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .is_empty());
    }
}
