// codechi:test rit
//! `Store::nodes_by_kind`: one kind only, in byte-wise file, start line, id order.

mod integration {
    use ::shared::Node;
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::database::StoreBatch;

    fn of_kind(id: &str, kind: NodeKind, file: &str, line: u32) -> Node {
        Node {
            kind,
            ..node(id, id, file, line)
        }
    }

    #[test]
    fn zit_reads_one_kind_ordered_by_file_then_line_then_id() {
        let (_dir, store) = writer("nodes-by-kind");
        let nodes = [
            of_kind("c2", NodeKind::Class, "a.ts", 9),
            of_kind("m1", NodeKind::Method, "a.ts", 2),
            of_kind("c3", NodeKind::Class, "a.ts", 1),
            of_kind("c1", NodeKind::Class, "a.ts", 9),
            of_kind("c4", NodeKind::Class, "B.ts", 50),
            of_kind("f1", NodeKind::Function, "b.ts", 1),
            of_kind("c5", NodeKind::Class, "b.ts", 3),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..StoreBatch::default()
            })
            .expect("write");
        let ids: Vec<String> = store
            .nodes_by_kind(NodeKind::Class)
            .expect("read")
            .into_iter()
            .map(|n| n.id)
            .collect();
        // Byte order puts `B.ts` before `a.ts`; `c1` and `c2` share a line and sort by id.
        assert_eq!(ids, ["c4", "c3", "c1", "c2", "c5"]);
        assert_eq!(
            store.nodes_by_kind(NodeKind::Method).expect("read").len(),
            1
        );
        assert!(store
            .nodes_by_kind(NodeKind::Enum)
            .expect("read")
            .is_empty());
    }
}
