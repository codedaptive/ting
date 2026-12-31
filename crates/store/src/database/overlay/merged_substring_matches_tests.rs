// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{LayeredStore, NameSubstringOptions, NodeReads, StoreBatch};

    fn ids(layer: &LayeredStore, limit: i64) -> Vec<String> {
        let options = NameSubstringOptions { limit, ..Default::default() };
        layer.nodes_by_name_substring("ab", &options).unwrap().into_iter().map(|hit| hit.node.id).collect()
    }

    #[test]
    fn zit_shorter_names_first_equal_lengths_base_rows_first() {
        let (dir, base) = writer("merged-substring-order");
        base.write_batch(&StoreBatch {
            nodes: &[node("base-long", "xxabxx", "b.ts", 1), node("base-mid", "xab", "b.ts", 2), node("gone", "ab", "g.ts", 1)],
            files: &[file("b.ts", "b"), file("g.ts", "g")],
            ..Default::default()
        })
        .unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            nodes: &[node("over-mid", "aby", "g.ts", 1), node("over-short", "ab", "g.ts", 2)],
            files: &[file("g.ts", "g2")],
            ..Default::default()
        })
        .unwrap();
        assert_eq!(ids(&layer, -1), ["over-short", "base-mid", "over-mid", "base-long"]);
        assert_eq!(ids(&layer, 2), ["over-short", "base-mid"]);
        assert!(ids(&layer, 0).is_empty());
    }
}
