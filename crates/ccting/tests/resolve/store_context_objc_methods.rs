// codechi:test rit

use resolve_base::context::ResolutionContext;
use resolve_base::store_context::StoreContext;
use resolve_base::test_support::{node, TempStore};
use shared::{FileRecord, Language, Node, NodeKind};
use store::{FileWrites, LayeredStore, Store, StoreBatch};

struct Scan<'a, 'store>(&'a StoreContext<'store>);

impl ResolutionContext for Scan<'_, '_> {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.0.get_nodes_in_file(path)
    }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.0.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.0.get_nodes_by_qualified_name(name)
    }
    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.0.get_node_by_id(id)
    }
    fn get_all_files(&self) -> Vec<String> {
        self.0.get_all_files()
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.0.is_indexed_file(path)
    }
    fn read_file(&self, path: &str) -> Option<String> {
        self.0.read_file(path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.0.file_exists(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.0.is_directory(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.0.list_directories(path)
    }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.0.get_supertype_nodes(id)
    }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.0.get_unresolved_supertype_names(id)
    }
}

#[test]
fn objc_methods_match_default_scan_over_overlay() {
    let t = TempStore::new("objc-method-overlay");
    let record = |path: &str, language, hash: &str| FileRecord {
        path: path.into(),
        content_hash: hash.into(),
        language,
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count: 1,
        errors: None,
        test_level: None,
        generated: None,
        reads_env: None,
    };
    let make_node = |id, kind, path, language, line| {
        node(id, kind, id, id, path, language, line)
    };
    let base_nodes = [
        make_node("a-late", NodeKind::Method, "a.m", Language::Objc, 8),
        make_node("a-z", NodeKind::Method, "a.m", Language::Objc, 2),
        make_node("a-b", NodeKind::Method, "a.m", Language::Objc, 2),
        make_node("removed", NodeKind::Method, "b.m", Language::Objc, 1),
        make_node("moved", NodeKind::Method, "b.m", Language::Objc, 2),
        make_node("class", NodeKind::Class, "a.m", Language::Objc, 1),
        make_node("swift", NodeKind::Method, "c.swift", Language::Swift, 1),
    ];
    t.store.write_batch(&StoreBatch {
        nodes: &base_nodes,
        files: &[
            record("a.m", Language::Objc, "base-a"),
            record("b.m", Language::Objc, "base-b"),
            record("c.swift", Language::Swift, "base-c"),
        ],
        ..StoreBatch::default()
    }).unwrap();
    let layer = LayeredStore::create(
        &t.root().join("overlay.db"),
        Box::new(Store::open_reader(t.store.path()).unwrap()),
    ).unwrap();
    let overlay_nodes = [
        make_node("added", NodeKind::Method, "b.m", Language::Objc, 4),
        make_node("moved", NodeKind::Method, "b.m", Language::Objc, 3),
    ];
    layer.replace_file_rows(&["b.m"], &StoreBatch {
        nodes: &overlay_nodes,
        files: &[record("b.m", Language::Objc, "overlay-b")],
        ..StoreBatch::default()
    }).unwrap();
    let store = layer.into_store();
    let ctx = StoreContext::new(&store, t.root());
    let ids = |nodes: Vec<Node>| nodes.into_iter().map(|n| n.id).collect::<Vec<_>>();
    let found = ids(ctx.get_nodes_by_language_and_kind(Language::Objc, NodeKind::Method));
    let scanned = ids(Scan(&ctx).get_nodes_by_language_and_kind(Language::Objc, NodeKind::Method));
    assert_eq!(found, scanned);
    assert_eq!(found, ["a-b", "a-z", "a-late", "moved", "added"]);
    assert!(ctx.take_error().is_none());
}
