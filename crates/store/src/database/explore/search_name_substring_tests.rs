// codechi:test zit
//! Wildcards are Unicode scalars, names cannot bridge separators, and repeated occurrences give one hit.

mod integration {
    use super::super::build_name_substring_index::build_name_substring_index;
    use super::super::search_name_substring::search_name_substring;
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::NameSubstringOptions;
    use crate::StoreBatch;

    #[test]
    fn zit_substring_index_search_preserves_scalar_wildcards_and_deduplicates_occurrences() {
        let (_dir, store) = writer("substring-search");
        store
            .write_batch(&StoreBatch {
                nodes: &[
                    node("a", "𝑥Item", "a.ts", 1),
                    node("b", "xItem", "b.ts", 1),
                    node("c", "ItemItem", "c.ts", 1),
                    node("d", "ab", "d.ts", 1),
                    node("e", "cd", "e.ts", 1),
                ],
                ..Default::default()
            })
            .unwrap();
        let index = build_name_substring_index(&store).unwrap().unwrap();
        let kinds = vec!["function".to_string()];
        let mut options = NameSubstringOptions {
            kinds: vec![NodeKind::Function],
            limit: -1,
            ..Default::default()
        };
        assert_eq!(
            search_name_substring(&index, "_ITEM", &kinds, &options, true).unwrap(),
            ["a", "b", "c"]
        );
        options.exclude_prefix = true;
        assert_eq!(
            search_name_substring(&index, "Item", &kinds, &options, true).unwrap(),
            ["a", "b"]
        );
        assert!(search_name_substring(&index, "b_c", &kinds, &options, true)
            .unwrap()
            .is_empty());
        options.exclude_prefix = false;
        options.limit = 0;
        assert!(
            search_name_substring(&index, "Item", &kinds, &options, true)
                .unwrap()
                .is_empty()
        );
    }
}
