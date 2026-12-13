//! Express and chi routes join sync's cold index, resolve's framework detection/extraction and resolution, store
//! and status facts. Cases: the Express and chi route cases below. No claim covers the unported framework resolvers
//! or Express mount-prefix pass.

use super::fixture::Indexed;
use ::index_status::{read_index_status_facts, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
use ::shared_model::{EdgeKind, Language, NodeKind};

fn assert_handler(
    index: &Indexed,
    route_id: &str,
    qualified: &str,
    language: Language,
    handler: &str,
) {
    let route = index
        .store
        .node_by_id(route_id)
        .unwrap()
        .expect("stored framework route");
    assert_eq!(
        (route.kind, route.language, route.qualified_name.as_str()),
        (NodeKind::Route, language, qualified)
    );
    let edges = index
        .store
        .edges_out(&route.id, &[EdgeKind::References])
        .unwrap();
    assert_eq!(
        edges.len(),
        1,
        "one handler reference for {route_id}: {edges:?}"
    );
    let target = index.store.node_by_id(&edges[0].target).unwrap().unwrap();
    assert_eq!(
        (target.name.as_str(), target.file_path.as_str()),
        (handler, route.file_path.as_str())
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_go_cold_index_stores_chi_route_and_resolves_its_handler", || {
        let source = "package api\nfunc h() {}\nfunc routes(r chi.Router) {\n    r.Get(\"/x\", h)\n}\n";
        let index = Indexed::new("rit-fo18-go", &[("routes.go", source)]);
        assert_handler(
            &index,
            "route:routes.go:4:GET:/x",
            "routes.go::route:/x",
            Language::Go,
            "h",
        );
    }),
    ("rit_express_cold_index_stores_direct_and_chained_routes_and_handlers", || {
        let source = "function h(req, res) {}\nfunction a(req, res) {}\nfunction b(req, res) {}\napp.get('/x', h);\nrouter.route('/y').get(a).put(b);\n";
        let index = Indexed::new(
            "rit-fo18-express",
            &[
                ("package.json", "{\"dependencies\":{\"express\":\"1\"}}"),
                ("app.js", source),
            ],
        );
        let routes: Vec<_> = index
            .store
            .nodes_by_file("app.js")
            .unwrap()
            .into_iter()
            .filter(|n| n.kind == NodeKind::Route)
            .collect();
        assert_eq!(routes.len(), 3, "{routes:?}");
        assert_handler(
            &index,
            "route:app.js:4:GET:/x",
            "app.js::GET:/x",
            Language::Javascript,
            "h",
        );
        assert_handler(
            &index,
            "route:app.js:5:GET:/y",
            "app.js::GET:/y",
            Language::Javascript,
            "a",
        );
        assert_handler(
            &index,
            "route:app.js:5:PUT:/y",
            "app.js::PUT:/y",
            Language::Javascript,
            "b",
        );
    }),
    ("rit_framework_status_recommends_reindex_for_a_pre_express_go_registry_stamp", || {
        let index = Indexed::new(
            "rit-fo18-old-stamp",
            &[
                ("package.json", "{\"dependencies\":{\"express\":\"1\"}}"),
                ("routes.js", "function h() {}\napp.get('/x', h);\n"),
                ("main.go", "package main\nfunc main() {}\n"),
            ],
        );
        let current = read_index_status_facts(&index.store, &index.root).unwrap();
        assert!(
            !current.stale && !current.reindex_recommended,
            "{current:?}"
        );
        assert_eq!(current.frameworks_changed, None);
        // Only the old registry stamp changes; the extraction stamp stays current, so framework discovery is the cause.
        index
            .store
            .set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, "[]", 999)
            .unwrap();
        let facts = read_index_status_facts(&index.store, &index.root).unwrap();
        assert!(!facts.stale, "{facts:?}");
        assert!(facts.reindex_recommended, "{facts:?}");
        let changes = facts
            .frameworks_changed
            .expect("new default framework detections");
        assert_eq!(changes.added, ["express", "go"]);
        assert!(changes.removed.is_empty());
    }),
    ("rit_vapor_routes_swift_also_detects_express_without_a_node_manifest", || {
        let source = "import Vapor\nfunc routes(_ app: Application) throws {\n    app.get(\"hello\") { req in \"hello\" }\n}\n";
        let index = Indexed::new("rit-fo18-vapor", &[("Sources/App/routes.swift", source)]);
        let names: Vec<String> = serde_json::from_str(
            &index
                .store
                .metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY)
                .unwrap()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(names, ["express", "vapor"]);
    }),
];
