// codechi:test zit
//! `Store::nodes_by_name_prefix`: a case-sensitive range; `_` is a plain character.

mod integration {
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::database::StoreBatch;

    #[test]
    fn zit_matches_the_prefix_by_range_and_honours_the_limit() {
        let (_dir, store) = writer("name-prefix");
        let nodes = [
            node("1", "get_user", "a.ts", 1),
            node("2", "getXuser", "a.ts", 2),
            node("3", "get_item", "a.ts", 3),
            node("4", "Get_user", "a.ts", 4),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..StoreBatch::default()
            })
            .expect("write");
        let names = |limit| -> Vec<String> {
            store
                .nodes_by_name_prefix("get_", limit)
                .expect("read")
                .into_iter()
                .map(|n| n.name)
                .collect()
        };
        // LIKE 'get_%' would also match getXuser and Get_user.
        assert_eq!(names(10), ["get_item", "get_user"]);
        assert_eq!(names(1), ["get_item"]);
    }
}
