use explore_fixtures::indexed_source;
use graph_reader::contracts::rows::t_node;
use shared_model::NodeKind;

#[test]
fn source_and_index_agree_for_the_lifetime_of_the_handle() {
    for text in ["", "λ\r\n"] {
        let node = t_node("alpha", NodeKind::Function);
        let tree = indexed_source(&node, text);
        let path = tree.path.clone();
        let rows = tree.rows();
        assert_eq!(rows.nodes, std::slice::from_ref(&node));
        assert_eq!(rows.files, std::slice::from_ref(&tree.record));
        assert_eq!(tree.text, text);
        assert_eq!(tree.record.path, node.file_path);
        assert_eq!(tree.record.size, text.len() as u64);
        assert_eq!(tree.record.modified_at, tree.record.indexed_at);
        assert_eq!(tree.record.content_hash, source_model::hash_content(text));
        assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
        drop(tree);
        assert!(!path.exists());
    }
}

#[test]
fn source_paths_must_be_relative_and_inside_the_tree() {
    for path in ["", "/absolute", "../escape"] {
        let mut node = t_node("alpha", NodeKind::Function);
        node.file_path = path.into();
        assert!(std::panic::catch_unwind(|| indexed_source(&node, "")).is_err());
    }
}
