// codechi:test zit
//! `Store::parsed_file_counts`: files and parsed files per language.

mod integration {
    use ::shared::{Language, NodeKind};
    use crate::database::test_store::{file, node, writer};
    use crate::database::StoreBatch;

    #[test]
    fn zit_parsed_file_counts_empty_store() {
        let (_dir, store) = writer("parsed-file-counts-empty");
        assert!(store.parsed_file_counts().expect("count").is_empty());
    }

    #[test]
    fn zit_parsed_file_counts_counts_and_orders_languages() {
        let (_dir, store) = writer("parsed-file-counts-worked-example");
        let mut a = file("a.ts", "ha");
        a.node_count = 3;
        let b = file("b.ts", "hb");
        let c = file("c.ts", "hc");
        let mut d = file("d.ts", "hd");
        d.node_count = 0;
        let mut x = file("x.js", "hx");
        x.language = Language::Javascript;
        x.node_count = 0;
        let mut u = file("u.txt", "hu");
        u.language = Language::Unknown;
        u.node_count = 0;

        let b_node = node("b1", "b", "b.ts", 1);
        let mut c_node = node("c1", "c", "c.ts", 1);
        c_node.kind = NodeKind::File;
        let mut x_node = node("x1", "x", "x.js", 1);
        x_node.language = Language::Javascript;
        store.write_batch(&StoreBatch {
            files: &[a, b, c, d, x, u],
            nodes: &[b_node, c_node, x_node],
            ..Default::default()
        }).expect("write fixture");

        assert_eq!(
            store.parsed_file_counts().expect("count"),
            [
                (Language::Javascript, 1, 1),
                (Language::Typescript, 4, 2),
                (Language::Unknown, 1, 0),
            ]
        );
    }
}
