// codechi:test zit
//! The builder deduplicates ASCII case only, retains entry lengths, and rejects separator-bearing names.

mod integration {
    use super::super::build_name_substring_index::build_name_substring_index;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::StoreBatch;

    #[test]
    fn zit_substring_index_builder_deduplicates_folded_names_but_keeps_every_entry() {
        let (_dir, store) = writer("substring-build");
        store
            .write_batch(&StoreBatch {
                nodes: &[
                    node("a", "xItem", "b.ts", 1),
                    node("b", "XITEM", "a.ts", 1),
                    node("c", "𝑥Item", "c.ts", 1),
                    node("d", "État", "d.ts", 1),
                    node("e", "état", "e.ts", 1),
                ],
                ..Default::default()
            })
            .unwrap();
        let index = build_name_substring_index(&store).unwrap().unwrap();
        assert_eq!(index.entries.len(), 5);
        assert_eq!(index.groups.len(), 4);
        assert_eq!(
            index
                .entries
                .iter()
                .map(|e| (e.0.as_str(), e.2))
                .collect::<Vec<_>>(),
            [("b", 5), ("a", 5), ("c", 5), ("d", 4), ("e", 4)]
        );
        assert_eq!(index.groups[0], [0, 1]);
        assert!(index.hay.contains("État\0état\0"));
        store
            .write_batch(&StoreBatch {
                nodes: &[node("nul", "a\0b", "nul.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        assert!(build_name_substring_index(&store).unwrap().is_none());
    }
}
