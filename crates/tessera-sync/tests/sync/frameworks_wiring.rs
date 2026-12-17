use std::path::Path;
use ::shared_model::{EdgeKind, NodeKind, ReferenceKind};
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_engine::{sync_paths, sync_repo};
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::watcher_bursts::ChangeSet;
use crate::support::{temp_tree, write};

const FILE: &str = "Sources/App/routes.swift";
const ROUTES: &str = "import Vapor\n\nfunc routes(_ app: Application) throws {\n    let todos = TodoController()\n    app.get(\"todos\", use: todos.index)\n    app.on(.POST, \"todos\", use: create)\n    app.get(\"hello\") { req in\n        greet(req)\n    }\n}\n";
const FIRST: &str = "import Vapor\n\nfunc routes(_ app: Application) throws {\n    let todos = TodoController()\n    app.get(\"todos\", use: todos.index)\n}\n";

fn options() -> IndexOptions<'static> { IndexOptions { resolve: false, ..IndexOptions::default() } }
fn build(root: &Path, store: &Store) {
    index_repo(root, store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
}
fn project(root: &Path) {
    write(root, "Package.swift", "// dependency: vapor\n");
    write(root, "Sources/App/main.swift", "func main() {}\n");
}
fn assert_routes(store: &Store) {
    let nodes = store.nodes_by_file(FILE).unwrap();
    let routes: Vec<_> = nodes.iter().filter(|n| n.kind == NodeKind::Route)
        .map(|n| (n.id.as_str(), n.name.as_str(), n.kind, n.start_line, n.end_line)).collect();
    assert_eq!(routes, vec![
        ("route:Sources/App/routes.swift:5:GET:/todos", "GET /todos", NodeKind::Route, 5, 5),
        ("route:Sources/App/routes.swift:6:POST:/todos", "POST /todos", NodeKind::Route, 6, 6),
        ("route:Sources/App/routes.swift:7:GET:/hello", "GET /hello", NodeKind::Route, 7, 7),
    ]);
    let refs = store.pending_references_after(0, 1000, None).unwrap();
    let route_refs: Vec<_> = refs.iter().filter(|r| r.from_node_id.starts_with("route:"))
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str(), r.reference_kind, r.line)).collect();
    assert_eq!(route_refs, vec![
        ("route:Sources/App/routes.swift:5:GET:/todos", "TodoController@index", ReferenceKind::Edge(EdgeKind::References), 5),
        ("route:Sources/App/routes.swift:6:POST:/todos", "@create", ReferenceKind::Edge(EdgeKind::References), 6),
        ("route:Sources/App/routes.swift:7:GET:/hello", "greet", ReferenceKind::Edge(EdgeKind::Calls), 7),
    ]);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_cold_build_stores_vapor_routes_and_pending_references", move || {
        let tree = temp_tree("frameworks-cold");
        let root = tree.root.join("repo");
        project(&root);
        write(&root, FILE, ROUTES);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        build(&root, &store);
        assert_routes(&store);
    });

    cases.check("rit_no_vapor_project_does_not_create_vapor_routes_or_references", move || {
        let tree = temp_tree("frameworks-negative");
        let root = tree.root.join("repo");
        write(&root, FILE, &ROUTES.replace("import Vapor\n", ""));
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        build(&root, &store);
        assert!(store.nodes_by_file(FILE).unwrap().iter().all(|n| n.kind != NodeKind::Route));
        assert!(store.pending_references_after(0, 1000, None).unwrap().iter().all(|r| !r.from_node_id.starts_with("route:")));
    });

    cases.check("rit_whole_tree_sync_detects_vapor_for_added_file", move || {
        let tree = temp_tree("frameworks-sync-add");
        let root = tree.root.join("repo");
        project(&root);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        build(&root, &store);
        write(&root, FILE, ROUTES);
        sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert_routes(&store);
    });

    cases.check("rit_whole_tree_sync_detects_vapor_for_modified_file", move || {
        let tree = temp_tree("frameworks-sync-edit");
        let root = tree.root.join("repo");
        project(&root);
        write(&root, FILE, FIRST);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        build(&root, &store);
        write(&root, FILE, ROUTES);
        sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert_routes(&store);
    });

    cases.check("rit_named_sync_detects_vapor_from_indexed_files_and_added_file", move || {
        let tree = temp_tree("frameworks-sync-paths");
        let root = tree.root.join("repo");
        write(&root, "Sources/App/main.swift", "import Vapor\nfunc main() {}\n");
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        build(&root, &store);
        write(&root, FILE, &ROUTES.replace("import Vapor", "// no framework import"));
        let changes = ChangeSet { added: vec![FILE.into()], ..ChangeSet::default() };
        sync_paths(&root, &store, &changes, &options(), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert_routes(&store);
    });

    cases.check("rit_cold_build_keeps_the_post_scan_framework_detection_for_later_files", move || {
        let tree = temp_tree("frameworks-detect-once");
        let root = tree.root.join("repo");
        project(&root);
        write(&root, FILE, &ROUTES.replace("import Vapor", "// no framework import"));
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let options = IndexOptions { threads: 1, window: 1, resolve: false, ..IndexOptions::default() };
        let mut changed = false;
        index_repo(&root, &store, &options, &mut NoSearchSink, &mut |progress| {
            if !changed && progress.phase == index_data::IndexPhase::Parsing {
                write(&root, "Package.swift", "// no framework dependency\n");
                changed = true;
            }
        }, None).unwrap();
        assert!(changed);
        assert_routes(&store);
    });
}
