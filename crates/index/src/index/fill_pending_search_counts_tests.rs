use super::fill_pending_search_counts::fill_pending_search_counts;
use super::index_test_support::store_in;
use ::shared::{Language, Node, NodeKind};
use ::store::StoreBatch;

mod integration {
    use super::*;

    #[test]
    fn fills_pending_counts_once_and_leaves_filled_counts_unchanged() {
        let (_dir, store) = store_in("fill-pending-search-counts");
        let node = Node {
            id: "fixture".into(),
            kind: NodeKind::Function,
            name: "fixture".into(),
            qualified_name: "file.rs::fixture".into(),
            file_path: "file.rs".into(),
            language: Language::Rust,
            start_line: 1,
            end_line: 1,
            start_column: 0,
            end_column: 19,
            docstring: None,
            signature: None,
            visibility: None,
            is_exported: None,
            is_async: None,
            is_static: None,
            is_abstract: None,
            decorators: None,
            type_parameters: None,
            return_type: None,
            updated_at: 1,
        };
        store
            .finish_index_job(&StoreBatch { nodes: std::slice::from_ref(&node), ..Default::default() }, &[], 1)
            .unwrap();

        let rows = [("pending", true), ("filled", false)];
        for (label, expected) in rows {
            let before = store.content_revision().unwrap();
            let filled = fill_pending_search_counts(&store).unwrap();
            assert_eq!(filled, expected, "{label}");
            if label == "pending" {
                assert_eq!(store.search_totals(&[]).unwrap().documents, 1, "{label}");
            } else {
                assert_eq!(store.content_revision().unwrap(), before, "{label}");
            }
        }
    }
}
