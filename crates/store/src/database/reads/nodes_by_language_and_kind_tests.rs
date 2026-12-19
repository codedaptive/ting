// codechi:test zit
mod integration {
    use ::shared::Language::{Objc, Swift};
    use ::shared::Node;
    use ::shared::NodeKind::{Class, Method};
    use crate::database::test_store::{node, writer};
    use crate::{LayeredStore, Store, StoreBatch};

    fn objc_class(id: &str, file: &str, line: u32) -> Node {
        Node {
            language: Objc,
            kind: Class,
            ..node(id, id, file, line)
        }
    }

    fn write(store: &Store, nodes: &[Node]) {
        store
            .write_batch(&StoreBatch {
                nodes,
                ..StoreBatch::default()
            })
            .unwrap();
    }

    fn objc_class_ids(store: &Store) -> Vec<String> {
        store
            .nodes_by_language_and_kind(Objc, Class)
            .unwrap()
            .into_iter()
            .map(|node| node.id)
            .collect()
    }

    #[test]
    fn zit_filters_language_and_kind_in_file_line_id_order() {
        let (_dir, store) = writer("nodes-by-language-and-kind");
        let nodes = [
            objc_class("c2", "a.m", 9),
            objc_class("c3", "a.m", 1),
            objc_class("c1", "a.m", 9),
            objc_class("c4", "B.m", 50),
            Node { kind: Method, ..objc_class("method", "a.m", 2) },
            Node { language: Swift, ..objc_class("swift", "c.swift", 1) },
        ];
        write(&store, &nodes);
        assert_eq!(objc_class_ids(&store), ["c4", "c3", "c1", "c2"]);
        assert!(store.nodes_by_language_and_kind(Swift, Method).unwrap().is_empty());
    }

    #[test]
    fn zit_filters_language_and_kind_across_base_and_overlay() {
        let (dir, base) = writer("layered-nodes-by-language-and-kind");
        let base_nodes = [
            objc_class("base", "a.m", 1),
            Node { language: Swift, ..objc_class("swift", "c.swift", 1) },
        ];
        write(&base, &base_nodes);
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base))
            .unwrap()
            .into_store();
        let overlay_nodes = [
            objc_class("overlay", "B.m", 3),
            Node { kind: Method, ..objc_class("method", "B.m", 4) },
        ];
        write(&handle, &overlay_nodes);
        assert_eq!(objc_class_ids(&handle), ["overlay", "base"]);
    }
}
