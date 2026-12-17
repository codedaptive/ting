// codechi:test rit
use super::go_routes::go_routes;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn zut_every_node_carries_the_given_time() {
    let result = go_routes("main.go", "r.Get(\"/a\", a)\nr.Post(\"/b\", b)", 1_234_567);
    assert!(result.nodes.len() >= 2);
    assert!(result.nodes.iter().all(|node| node.updated_at == 1_234_567));
}

// Fork go.ts:103-104.
#[test]
fn zut_only_dot_go_files_are_scanned() {
    for file in ["main.rs", "main.go.txt", "main.GO"] {
        let result = go_routes(file, "r.Get(\"/x\", handler)", 0);
        assert!(result.nodes.is_empty(), "{file}");
        assert!(result.references.is_empty(), "{file}");
    }
    assert_eq!(go_routes("main.go", "r.Get(\"/x\", handler)", 0).nodes.len(), 1);
}

// Fork go.ts:120-126.
#[test]
fn zut_non_url_arguments_are_not_routes() {
    let source = "cache.Put(\"key\", value)\nstore.Get(\"item\", h)\nbus.Handle(\"user.created\", h)\nr.Get(\"/ok\", h)";
    let result = go_routes("main.go", source, 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["route:main.go:4:GET:/ok"]);
    assert_eq!(result.references.len(), 1);
}

// Fork go.ts:125-135,175-178.
#[test]
fn zut_go122_prefix_only_on_handle_and_trimmed_from_path() {
    let source = "r.Get(\"GET /wrong\", h)\nmux.HandleFunc(\"GET   /users/{id}\", getUser)\nmux.Handle(\"TRACE /trace\", trace)";
    let result = go_routes("main.go", source, 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), [
        "route:main.go:2:GET:/users/{id}", "route:main.go:3:TRACE:/trace"
    ]);
}

// Fork go.ts:131-135.
#[test]
fn zut_bare_handle_forms_use_any() {
    let result = go_routes("main.go", "mux.Handle(\"/a\", a)\nmux.HandleFunc(\"/b\", b)", 0);
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["ANY /a", "ANY /b"]);
}

// Fork go.ts:115,131-135.
#[test]
fn zut_chi_and_uppercase_verbs_are_uppercased() {
    let result = go_routes("main.go", "r.Get(\"/a\", a)\nr.Post(\"/b\", b)\nr.PATCH(\"/c\", c)\nr.Delete(\"/d\", d)", 0);
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /a", "POST /b", "PATCH /c", "DELETE /d"]);
}

// Fork go.ts:108-115.
#[test]
fn zut_comments_hide_routes_without_hiding_quoted_slashes() {
    let source = "// r.Get(\"/hidden\", h)\n/* r.Post(\"/also-hidden\", h) */\nr.Get(\"/visible\", h) // r.Get(\"/no\", h)";
    let result = go_routes("main.go", source, 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["route:main.go:3:GET:/visible"]);
}

// Fork go.ts:110-115; the word boundary starts the entire receiver, not a chosen suffix.
#[test]
fn zut_arbitrary_receiver_and_ascii_word_boundary() {
    let result = go_routes("main.go", "v1.GET(\"/v1\", a)\nfooxr.Get(\"/long\", b)\nér.Get(\"/ascii-boundary\", c)", 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), [
        "route:main.go:1:GET:/v1", "route:main.go:2:GET:/long", "route:main.go:3:GET:/ascii-boundary"
    ]);
    assert_eq!(result.nodes[2].end_column, 27);
}

// Fork go.ts:128-163.
#[test]
fn zut_node_and_reference_keep_route_identity_and_source_site() {
    let result = go_routes("api/routes.go", "package api\n\nr.Get(\"/users\", pkg.Sub.handler)", 0);
    assert_eq!(result.nodes.len(), 1);
    let node = &result.nodes[0];
    assert_eq!(node.id, "route:api/routes.go:3:GET:/users");
    assert_eq!(node.kind, NodeKind::Route);
    assert_eq!(node.name, "GET /users");
    assert_eq!(node.qualified_name, "api/routes.go::route:/users");
    assert_eq!(node.file_path, "api/routes.go");
    assert_eq!(node.language, Language::Go);
    assert_eq!((node.start_line, node.end_line, node.start_column), (3, 3, 0));
    assert_eq!(result.references.len(), 1);
    let r = &result.references[0];
    assert_eq!(r.from_node_id, "route:api/routes.go:3:GET:/users");
    assert_eq!(r.reference_name, "handler");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!((r.line, r.column), (3, 0));
    assert_eq!(r.file_path, "api/routes.go");
    assert_eq!(r.language, Language::Go);
}

// Fork go.ts:152-163,181-186.
#[test]
fn zut_no_reference_when_handler_tail_has_no_identifier() {
    let result = go_routes("main.go", "r.Get(\"/x\", 123)", 0);
    assert_eq!(result.nodes.len(), 1);
    assert!(result.references.is_empty());
}

// Fork go.ts:115,146: JavaScript match length is in UTF-16 units.
#[test]
fn zut_end_column_counts_utf16_units_not_utf8_bytes() {
    let result = go_routes("main.go", "r.Get(\"/🙂\", h)", 0);
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].end_column, 15);
}

// Fork go.ts:103-167,175-186.
#[test]
fn zut_chi_routes_and_go122_mux_in_one_file() {
    let source = "package api\nfunc routes(r chi.Router) {\n    r.Get(\"/health\", health)\n    v1 := r.Route(\"/v1\", nil)\n    v1.Post(\"/users\", handlers.Create)\n    // r.Delete(\"/ignored\", ignored)\n    mux.HandleFunc(\"GET /users/{id}\", handlers.Show)\n    cache.Put(\"key\", value)\n    v1.Delete(\"/users/{id}\", handlers.Delete)\n}";
    let result = go_routes("api/routes.go", source, 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), [
        "route:api/routes.go:3:GET:/health",
        "route:api/routes.go:5:POST:/users",
        "route:api/routes.go:7:GET:/users/{id}",
        "route:api/routes.go:9:DELETE:/users/{id}",
    ]);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["health", "Create", "Show", "Delete"]);
}
