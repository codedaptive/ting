// codechi:test rit
use super::express_routes::express_routes;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn zut_every_node_carries_the_given_time() {
    let result = express_routes("app.js", "router.route('/x')\n  .get(a)\n  .put(b).other(c).post(d);\napp.post('/last', z)", 1_234_567);
    assert_eq!(result.nodes.len(), 3);
    for node in result.nodes {
        assert_eq!(node.updated_at, 1_234_567);
    }
}

// Fork express.ts:193-199,746-751.
#[test]
fn zut_extensions_and_languages() {
    for file in ["x.js", "x.mjs", "x.cjs"] {
        assert_eq!(express_routes(file, "app.get('/x', h)", 0).nodes[0].language, Language::Javascript);
    }
    for file in ["x.ts", "x.tsx"] {
        assert_eq!(express_routes(file, "app.get('/x', h)", 0).nodes[0].language, Language::Typescript);
    }
    for file in ["x.jsx", "x.mts", "x.js.txt", "x.JS"] {
        assert!(express_routes(file, "app.get('/x', h)", 0).nodes.is_empty(), "{file}");
    }
}

// Fork express.ts:199-224.
#[test]
fn zut_comments_head_identity_and_utf16_width() {
    let result = express_routes("api.ts", "// app.get('/no', bad)\napp.get('/🙂', handler)", 0);
    assert_eq!(result.nodes.len(), 1);
    let n = &result.nodes[0];
    assert_eq!(n.id, "route:api.ts:2:GET:/🙂");
    assert_eq!(n.kind, NodeKind::Route);
    assert_eq!(n.name, "GET /🙂");
    assert_eq!(n.qualified_name, "api.ts::GET:/🙂");
    assert_eq!(n.language, Language::Typescript);
    assert_eq!((n.start_line, n.end_line, n.start_column, n.end_column), (2, 2, 0, 14));
}

// Fork express.ts:207-224.
#[test]
fn zut_head_methods_and_receivers() {
    let result = express_routes("app.js", "app.get('/a', h); router.post('/b', h); app.put('/c', h); router.patch('/d', h); app.delete('/e', h); router.all('/f', h);", 0);
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /a", "POST /b", "PUT /c", "PATCH /d", "DELETE /e", "ALL /f"]);
}

// Fork express.ts:207-212.
#[test]
fn zut_use_requires_absolute_path() {
    let result = express_routes("app.js", "app.use('relative', h); app.use('/api', router); app.use(express.json());", 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["route:app.js:1:USE:/api"]);
}

// Fork express.ts:207-269.
#[test]
fn zut_head_nodes_precede_chain_nodes_and_chain_stops_at_non_link() {
    let result = express_routes("app.js", "router.route('/x')\n  .get(a)\n  .put(b).other(c).post(d);\napp.post('/last', z)", 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["route:app.js:4:POST:/last", "route:app.js:2:GET:/x", "route:app.js:3:PUT:/x"]);
    assert_eq!((result.nodes[1].start_line, result.nodes[1].end_column), (2, 8));
}

// Fork express.ts:527-541,571-575.
#[test]
fn zut_handler_options_arrays_and_named_tail() {
    let result = express_routes("app.js", "app.get('/a', auth, ctrl.list, {cache: true});\napp.get('/b', [auth, ctrl.save]);\napp.get('/c', []);", 0);
    assert_eq!(result.references.iter().map(|r| (r.reference_name.as_str(), r.reference_kind, r.line, r.column)).collect::<Vec<_>>(), [
        ("list", ReferenceKind::Edge(EdgeKind::References), 1, 0),
        ("save", ReferenceKind::Edge(EdgeKind::References), 2, 0),
    ]);
}

// Fork express.ts:543-604.
#[test]
fn zut_wrapper_callback_does_not_hide_later_arrow() {
    let result = express_routes("app.js", "app.get('/a', withErrors(function onErr(e) { ignored(); }, (req, res) => { chosen(); }));", 0);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["chosen"]);
}

// Fork express.ts:543-569,578-603.
#[test]
fn zut_wrapped_function_body_wins_over_its_nested_arrow() {
    let result = express_routes("app.js", "app.get('/a', wrap(function(req, res) { items.map((i) => transform(i)); done(); }));", 0);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["transform", "done"]);
}

// Fork express.ts:578-603.
#[test]
fn zut_expression_arrow_body_contributes_calls() {
    let result = express_routes("app.js", "app.get('/a', (req, res) => service.load(req));", 0);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["service.load"]);
}

// Fork express.ts:92-111,596-603.
#[test]
fn zut_reply_reference_uses_last_chained_method_and_utf16_column() {
    let result = express_routes("app.js", "app.get('/x', (req, res) => { '🙂'; res.status(404).json({}); });", 0);
    let refs = result.references.iter().map(|r| (r.reference_name.as_str(), r.reference_kind, r.line, r.column)).collect::<Vec<_>>();
    assert_eq!(refs, [("res.json", ReferenceKind::Edge(EdgeKind::Calls), 1, 36)]);
}

// Fork express.ts:92-111,193-271,518-604.
#[test]
fn zut_express_application_nodes_and_references() {
    let source = "app.get('/named', ctrl.list);\napp.post('/wrapped', wrap((req, res) => { build(); }));\napp.get('/inline', auth, (req, res) => { work(); res.status(404).json({}); });\napp.get('/fn', function(req, res) { load(); res.send('ok'); }, { cache: true });\napp.put('/array', [auth, ctrl.save]);\nrouter.route('/:id')\n  .get(ctrl.show)\n  .put((req, res) => save());\n// app.get('/hidden', ignored);\napp.use('/api', apiRouter);\napp.use(express.json());";
    let result = express_routes("app.js", source, 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), [
        "route:app.js:1:GET:/named", "route:app.js:2:POST:/wrapped", "route:app.js:3:GET:/inline",
        "route:app.js:4:GET:/fn", "route:app.js:5:PUT:/array", "route:app.js:10:USE:/api",
        "route:app.js:7:GET:/:id", "route:app.js:8:PUT:/:id",
    ]);
    assert_eq!(result.references.iter().map(|r| (r.from_node_id.as_str(), r.reference_name.as_str(), r.reference_kind, r.line, r.column)).collect::<Vec<_>>(), [
        ("route:app.js:1:GET:/named", "list", ReferenceKind::Edge(EdgeKind::References), 1, 0),
        ("route:app.js:2:POST:/wrapped", "build", ReferenceKind::Edge(EdgeKind::Calls), 2, 0),
        ("route:app.js:3:GET:/inline", "work", ReferenceKind::Edge(EdgeKind::Calls), 3, 0),
        ("route:app.js:3:GET:/inline", "res.json", ReferenceKind::Edge(EdgeKind::Calls), 3, 49),
        ("route:app.js:4:GET:/fn", "load", ReferenceKind::Edge(EdgeKind::Calls), 4, 0),
        ("route:app.js:4:GET:/fn", "res.send", ReferenceKind::Edge(EdgeKind::Calls), 4, 44),
        ("route:app.js:5:PUT:/array", "save", ReferenceKind::Edge(EdgeKind::References), 5, 0),
        ("route:app.js:10:USE:/api", "apiRouter", ReferenceKind::Edge(EdgeKind::References), 10, 0),
        ("route:app.js:7:GET:/:id", "show", ReferenceKind::Edge(EdgeKind::References), 7, 0),
        ("route:app.js:8:PUT:/:id", "save", ReferenceKind::Edge(EdgeKind::Calls), 8, 0),
    ]);
}
