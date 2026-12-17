// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{LayeredStore, NodeReads, StoreBatch};

    #[test]
    fn zit_equal_names_answer_base_rows_first_and_the_limit_cuts_after_the_merge() {
        let (dir, base) = writer("merged-prefix-ties");
        base.write_batch(&StoreBatch {
            nodes: &[node("base-tie", "tie", "b.ts", 1), node("base-z", "tiz", "b.ts", 2)],
            files: &[file("b.ts", "b")],
            ..Default::default()
        })
        .unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            nodes: &[node("over-tie", "tie", "o.ts", 1), node("over-a", "tia", "o.ts", 2)],
            files: &[file("o.ts", "o")],
            ..Default::default()
        })
        .unwrap();
        let ids = |limit| -> Vec<String> {
            layer.nodes_by_name_prefix("ti", limit).unwrap().into_iter().map(|n| n.id).collect()
        };
        assert_eq!(ids(10), ["over-a", "base-tie", "over-tie", "base-z"]);
        assert_eq!(ids(2), ["over-a", "base-tie"]);
        assert!(ids(0).is_empty());
    }
}
