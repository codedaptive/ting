//! JavaScript/TypeScript typed receivers through real extraction and resolve's public graph driver: local receivers,
//! receivers pinned by their imports, and constructor receivers (`new T().m()`, a namespace constructor included).
//! Declared external packages have no target unless project ambient types supply it; undeclared ones may bind namesakes.

use crate::support::e2e::Graph;
use crate::support::synth_index::SynthIndex;
use ::shared_model::{Edge, EdgeKind, Node, NodeKind, ReferenceKind};

fn call_edges_at<'a>(g: &'a Graph, file: &str, line: u32) -> Vec<&'a Edge> {
    g.all_edges()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls && e.line == Some(line))
        .filter(|e| g.nodes().iter().any(|n| n.id == e.source && n.file_path == file))
        .collect()
}

fn assert_instance_method(g: &Graph, file: &str, line: u32, target_file: &str, qualified: &str) {
    let calls = call_edges_at(g, file, line);
    assert_eq!(calls.len(), 1, "one call at {file}:{line}; edges {:?}; failed {:?}", g.edges(), g.failed());
    let edge = calls[0];
    let target = g.nodes().iter().find(|n| n.id == edge.target).expect("call target exists");
    assert_instance_target(edge, target, target_file, qualified);
}

fn assert_instance_target(edge: &Edge, target: &Node, target_file: &str, qualified: &str) {
    assert_eq!((target.file_path.as_str(), target.qualified_name.as_str(), target.kind),
        (target_file, qualified, NodeKind::Method));
    let metadata = edge.metadata.as_ref().expect("resolved edge metadata");
    assert_eq!(metadata.get("confidence").and_then(|v| v.as_f64()), Some(0.9));
    assert_eq!(metadata.get("resolvedBy").and_then(|v| v.as_str()), Some("instance-method"));
}

fn assert_unresolved_call(g: &Graph, file: &str, line: u32) {
    assert!(call_edges_at(g, file, line).is_empty(), "no call edge at {file}:{line}: {:?}", g.edges());
    let failed: Vec<_> = g.failed().iter().filter(|r| {
        r.file_path == file && r.line == line && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
    }).collect();
    assert_eq!(failed.len(), 1, "the extractor supplied the refused call at {file}:{line}: {:?}", g.failed());
}

// The existing real-store fixture keeps package.json on disk instead of asking the extractor to parse JSON.
fn assert_indexed_logger_call(index: &SynthIndex, file: &str, line: u32, target_file: Option<&str>) {
    let callers = index.nodes_named("run", file);
    assert_eq!(callers.len(), 1, "one extracted caller in {file}: {callers:?}");
    let calls: Vec<_> = index.calls_out(&callers[0].id).into_iter()
        .filter(|edge| edge.line == Some(line)).collect();
    if let Some(target_file) = target_file {
        assert_eq!(calls.len(), 1, "one call at {file}:{line}: {calls:?}");
        let target = index.store().node_by_id(&calls[0].target).unwrap().expect("stored call target");
        assert_instance_target(&calls[0], &target, target_file, "Logger::info");
    } else {
        assert!(calls.is_empty(), "no call edge at {file}:{line}: {calls:?}");
        let pending = index.store().references_from_nodes(
            &[&callers[0].id], &[ReferenceKind::Edge(EdgeKind::Calls)],
        ).unwrap();
        assert_eq!(pending.iter().filter(|reference| reference.line == line).count(), 1,
            "the extractor supplied the refused call at {file}:{line}: {pending:?}");
    }
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_js_typed_receiver_imported_controller_binds_its_instance_method", || {
        let g = Graph::index_with_imports(&[
            ("src/app.js", "import { SemanticExpansionController } from './controller.js';\nexport function run(c) {\n    const expansion = new SemanticExpansionController();\n    expansion.intent(c);\n}\n"),
            ("src/controller.js", "export class SemanticExpansionController {\n    intent(c) { return c; }\n}\n"),
        ]);
        assert_instance_method(&g, "src/app.js", 4, "src/controller.js", "SemanticExpansionController::intent");
    }),
    ("rit_js_typed_receiver_top_level_cache_keeps_its_distant_declaration", || {
        // Two header lines and 2,000 blank lines put clear() at line 2,003, outside every function.
        let source = format!(
            "import {{ BoundedTTLCache }} from './cache.js';\nlet cache = new BoundedTTLCache(32);\n{}cache.clear();\n",
            "\n".repeat(2000)
        );
        let g = Graph::index_with_imports(&[
            ("src/app.js", &source),
            ("src/cache.js", "export class BoundedTTLCache {\n    clear() {}\n}\n"),
        ]);
        assert!(!g.nodes().iter().any(|n| n.file_path == "src/app.js" && matches!(n.kind, NodeKind::Function | NodeKind::Method)));
        assert_instance_method(&g, "src/app.js", 2003, "src/cache.js", "BoundedTTLCache::clear");
    }),
    ("rit_js_typed_receiver_function_assignment_with_rooted_import_binds_update", || {
        let g = Graph::index_with_imports(&[
            ("src/app.js", "import { OrbitControls } from '/OrbitControls.js';\nexport function run(a, b) {\n    let x;\n    x = new OrbitControls(a, b);\n    x.update();\n}\n"),
            ("OrbitControls.js", "export class OrbitControls {\n    update() {}\n}\n"),
        ]);
        assert_instance_method(&g, "src/app.js", 5, "OrbitControls.js", "OrbitControls::update");
    }),
    ("rit_js_typed_receiver_package_logger_does_not_bind_the_project_namesake", || {
        let index = SynthIndex::with_frameworks(&[
            ("src/app.js", "import { Logger } from 'pino';\nexport function run() {\n    const x = new Logger();\n    x.info();\n}\n"),
            ("src/logger.js", "export class Logger {\n    info() {}\n}\n"),
        ], &[("package.json", r#"{"dependencies":{"pino":"*"}}"#)]);
        assert_eq!(index.nodes_named("info", "src/logger.js").len(), 1);
        assert_indexed_logger_call(&index, "src/app.js", 4, None);
    }),
    ("rit_js_typed_receiver_builtin_map_missing_get_does_not_bind_another_type", || {
        let g = Graph::index_with_imports(&[
            ("src/app.js", "export function run(k) {\n    let m = new Map();\n    m.get(k);\n}\n"),
            ("src/map.js", "export class Map {\n    clear() {}\n}\nexport class Cache {\n    get(k) {}\n}\n"),
        ]);
        assert_eq!(g.named("Map"), ["class Map"]);
        assert_eq!(g.named("get"), ["method Cache::get"]);
        assert_unresolved_call(&g, "src/app.js", 3);
    }),
    // An import from a package no manifest declares keeps the fork's namesake answer.
    ("rit_js_typed_receiver_undeclared_package_logger_binds_the_project_namesake", || {
        let g = Graph::index_with_imports(&[
            ("src/app.js", "import { Logger } from 'pino';\nexport function run() {\n    const x = new Logger();\n    x.info();\n}\n"),
            ("src/logger.js", "export class Logger {\n    info() {}\n}\n"),
        ]);
        assert_instance_method(&g, "src/app.js", 4, "src/logger.js", "Logger::info");
    }),
    ("rit_js_typed_receiver_namespace_package_uses_the_manifest_for_outside_project_status", || {
        for (manifest, declared) in [(r#"{"dependencies":{"pino":"*"}}"#, true), ("{}", false)] {
            let index = SynthIndex::with_frameworks(&[
                ("src/app.js", "import * as pino from 'pino';\nexport function run() {\n    const x = new pino.Logger();\n    x.info();\n}\n"),
                ("src/logger.js", "export class Logger {\n    info() {}\n}\n"),
            ], &[("package.json", manifest)]);
            assert_eq!(index.nodes_named("info", "src/logger.js").len(), 1);
            assert_indexed_logger_call(&index, "src/app.js", 4, if declared { None } else { Some("src/logger.js") });
        }
    }),
    ("rit_js_typed_receiver_project_import_pins_logger_even_when_another_class_is_indexed_first", || {
        let g = Graph::index_with_imports(&[
            ("src/a/logger.js", "export class Logger {\n    info() {}\n}\n"),
            ("src/b/logger.js", "export class Logger {\n    info() {}\n}\n"),
            ("src/app.js", "import { Logger } from './b/logger';\nexport function run() {\n    const x = new Logger();\n    x.info();\n}\n"),
        ]);
        let methods: Vec<_> = g.nodes().iter().filter(|n| n.kind == NodeKind::Method && n.name == "info")
            .map(|n| n.file_path.as_str()).collect();
        assert_eq!(methods, ["src/a/logger.js", "src/b/logger.js"]);
        assert_instance_method(&g, "src/app.js", 4, "src/b/logger.js", "Logger::info");
    }),
    ("rit_js_typed_receiver_declared_package_pins_project_ambient_module_logger", || {
        let index = SynthIndex::with_frameworks(&[
            ("src/logger.js", "export class Logger {\n    info() {}\n}\n"),
            ("src/pino.d.ts", "declare module 'pino' {\n    export class Logger {\n        info(): void;\n    }\n}\n"),
            ("src/app.ts", "import { Logger } from 'pino';\nexport function run() {\n    const x = new Logger();\n    x.info();\n}\n"),
        ], &[("package.json", r#"{"dependencies":{"pino":"*"}}"#)]);
        assert_eq!(index.nodes_named("info", "src/logger.js").len(), 1);
        assert_indexed_logger_call(&index, "src/app.ts", 4, Some("src/pino.d.ts"));
    }),
    ("rit_js_typed_receiver_project_namespace_constructor_binds_its_imported_class_method", || {
        let g = Graph::index_with_imports(&[
            ("src/decoy.js", "export class Logger {\n    info() {}\n}\n"),
            ("src/m.js", "export class Logger {\n    info() {}\n}\n"),
            ("src/app.js", "import * as m from './m';\nexport function run() {\n    new m.Logger().info();\n}\n"),
        ]);
        assert_instance_method(&g, "src/app.js", 3, "src/m.js", "Logger::info");
    }),
    ("rit_js_new_receiver_call_prototype_assignment_is_the_constructed_types_method", || {
        let g = Graph::index_with_imports(&[
            ("src/params.js", "function Params() {}\nParams.prototype.render = function render() {};\n"),
            ("src/app.js", "export function run() {\n    new Params().render();\n}\n"),
        ]);
        assert_eq!(g.named("Params"), ["function Params"]);
        let calls = call_edges_at(&g, "src/app.js", 2);
        assert_eq!(calls.len(), 1, "one prototype call; edges {:?}; failed {:?}", g.edges(), g.failed());
        let target = g.nodes().iter().find(|node| node.id == calls[0].target).expect("extracted target");
        // The kernel at e338c283 extracts `Params.prototype.render = function` as the method `Params::render` (fork
        // e338c283 js-prototype-methods.test.ts:172, :179-180), so the call is the constructed type's method at 0.9 (fork
        // 4fdda779 matchNewReceiverCall name-matcher.ts:31209), before the ES5 prototype step at 0.8 (:31220) is asked.
        assert_eq!((target.file_path.as_str(), target.qualified_name.as_str(), target.kind),
            ("src/params.js", "Params::render", NodeKind::Method));
        let metadata = calls[0].metadata.as_ref().expect("resolved edge metadata");
        assert_eq!(metadata.get("confidence").and_then(|value| value.as_f64()), Some(0.9));
        assert_eq!(metadata.get("resolvedBy").and_then(|value| value.as_str()), Some("instance-method"));
    }),
    ("rit_js_new_receiver_call_aliased_import_pins_the_original_class_method", || {
        let g = Graph::index_with_imports(&[
            ("src/decoy.js", "export class Logger {\n    info() {}\n}\n"),
            ("src/logger.js", "export class Logger {\n    info() {}\n}\n"),
            ("src/app.js", "import { Logger as L } from './logger';\nexport function run() {\n    new L().info();\n}\n"),
        ]);
        assert_instance_method(&g, "src/app.js", 3, "src/logger.js", "Logger::info");
    }),
    ("rit_js_new_receiver_call_builtin_map_does_not_bind_an_unimported_project_class", || {
        let g = Graph::index_with_imports(&[
            ("src/map.js", "export class Map {\n    get() {}\n}\n"),
            ("src/app.js", "export function run() {\n    new Map().get();\n}\n"),
        ]);
        assert_eq!(g.named("Map"), ["class Map"]);
        assert_eq!(g.named("get"), ["method Map::get"]);
        assert_unresolved_call(&g, "src/app.js", 2);
    }),
    ("rit_js_new_receiver_call_constructor_arguments_keep_the_same_extracted_method_target", || {
        let g = Graph::index_with_imports(&[
            ("src/foo.js", "export class Foo {\n    bar() {}\n}\n"),
            ("src/app.js", "import { Foo } from './foo';\nexport function run(a, b) {\n    new Foo(a, b).bar();\n    new Foo().bar();\n}\n"),
        ]);
        assert_instance_method(&g, "src/app.js", 3, "src/foo.js", "Foo::bar");
        assert_instance_method(&g, "src/app.js", 4, "src/foo.js", "Foo::bar");
    }),
    ("rit_js_new_receiver_call_es5_prototype_function_answers_at_0_8", || {
        let g = Graph::index_with_imports(&[
            ("src/params.js", "function Params() {}\nParams.prototype.render = render; function render() {}\n"),
            ("src/app.js", "export function run() {\n    new Params().render();\n}\n"),
        ]);
        let calls = call_edges_at(&g, "src/app.js", 2);
        assert_eq!(calls.len(), 1, "one prototype call; edges {:?}; failed {:?}", g.edges(), g.failed());
        let target = g.nodes().iter().find(|node| node.id == calls[0].target).expect("extracted target");
        // `render` is a function, not a method of `Params`, so the constructed type has no method `render` and the call is
        // the function assigned onto its prototype on that line, at 0.8 (fork name-matcher.ts:31211-31222).
        assert_eq!((target.file_path.as_str(), target.qualified_name.as_str(), target.kind),
            ("src/params.js", "render", NodeKind::Function));
        let metadata = calls[0].metadata.as_ref().expect("resolved edge metadata");
        assert_eq!(metadata.get("confidence").and_then(|value| value.as_f64()), Some(0.8));
        assert_eq!(metadata.get("resolvedBy").and_then(|value| value.as_str()), Some("instance-method"));
    }),
];
