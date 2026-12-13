use resolve_base_model::context::MemoryContext;
use resolve_js_bindings::*;
use resolve_language_fake::graph_node;
use resolve_name_memo::ExactNameMemo;
use shared_model::{Language, NodeKind};

#[test]
fn module_boundaries_distinguish_imports_from_exports() {
    let mut ctx = MemoryContext::default();
    let mut node = graph_node("run", "file.ts", Language::Typescript);
    node.qualified_name = "run".into();
    node.kind = NodeKind::Function;
    node.start_line = 2;
    let memo = ExactNameMemo::default();
    assert!(is_esm_family(Language::Arkts));
    assert!(!is_esm_family(Language::Go));
    assert!(!is_sealed_module(&node, &ctx, &ExactNameMemo::default()));
    ctx.add_file("file.ts", "import x from 'pkg';
function run() {}");
    assert!(is_sealed_module(&node, &ctx, &memo));
    assert!(is_js_locally_bound("run", "file.ts", &ctx, &memo));
    assert!(!is_js_locally_bound("", "file.ts", &ctx, &memo));
    assert!(is_unexported_module_binding(&node, &ctx, &memo));
    node.is_exported = Some(true);
    assert!(!is_unexported_module_binding(&node, &ctx, &memo));
    ctx.add_file("file.ts", "import x from 'pkg';
export function run() {}");
    assert!(!is_sealed_module(&node, &ctx, &ExactNameMemo::default()));
}

#[test]
fn json_values_and_module_boundaries() {
    let mut ctx = MemoryContext::default();
    let r = resolve_language_fake::call("run", Language::Javascript);
    let mut n = graph_node("n", &r.file_path, r.language);
    let memo = ExactNameMemo::default();
    n.kind = NodeKind::Constant;
    n.signature = Some("= require('data.json');".into());
    assert!(!is_cross_file_reachable(&n, &r, &ctx, &memo));
    n.signature = None;
    assert!(is_cross_file_reachable(&n, &r, &ctx, &memo));
    n.file_path = "other.js".into();
    ctx.add_file("other.js", "import x from 'elsewhere';\nconst run = x;");
    assert!(!is_cross_file_reachable(&n, &r, &ctx, &memo));
    n.language = Language::Go;
    assert!(is_cross_file_reachable(&n, &r, &ctx, &memo));
}

#[test]
fn local_binding_must_enclose_the_use() {
    use resolve_base_model::types::{ResolvedBy, ResolvedRef};
    let mut ctx = MemoryContext::default();
    let mut r = resolve_language_fake::call("run", Language::Typescript);
    let text = "function f() { const run = x; run(); }";
    ctx.add_file(&r.file_path, text);
    let mut caller = graph_node("caller", &r.file_path, r.language);
    caller.kind = NodeKind::Function;
    ctx.add_node(caller);
    let found = ResolvedRef::new(&r, "import", 0.9, ResolvedBy::Import);
    let memo = ExactNameMemo::default();
    assert!(!is_import_shadowed_by_js_binding(&found, &r, &ctx, &memo));
    ctx.add_node(graph_node("import", "lib.ts", r.language));
    assert!(!is_import_shadowed_by_js_binding(&found, &r, &ctx, &memo));
    r.column = text.rfind("run").unwrap() as u32;
    assert!(is_import_shadowed_by_js_binding(&found, &r, &ctx, &memo));
    r.language = Language::Go;
    assert!(!is_import_shadowed_by_js_binding(&found, &r, &ctx, &memo));
}
