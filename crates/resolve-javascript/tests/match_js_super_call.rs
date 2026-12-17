use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_javascript::match_js_super_call;

const SHOP: &str = "class Base {\n  run() {}\n  static build() {}\n}\nclass Shop extends Base {\n  handler = () => super.run();\n  static make() { return super.run(); }\n  go() { this.run(); }\n}\nconst lit = { run() { return super.run(); } };\n";

fn shop() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("s.ts", SHOP);
    let members: [(&str, NodeKind, u32, u32, Option<bool>); 9] = [
        ("Base", NodeKind::Class, 1, 4, None),
        ("Base::run", NodeKind::Method, 2, 2, None),
        ("Base::build", NodeKind::Method, 3, 3, Some(true)),
        ("Shop", NodeKind::Class, 5, 9, None),
        ("Shop::handler", NodeKind::Property, 6, 6, None),
        ("Shop::make", NodeKind::Method, 7, 7, Some(true)),
        ("Shop::go", NodeKind::Method, 8, 8, None),
        ("lit", NodeKind::Variable, 10, 10, None),
        ("lit::run", NodeKind::Function, 10, 10, None),
    ];
    for (qualified, kind, start, end, is_static) in members {
        let name = qualified.rsplit("::").next().unwrap_or(qualified);
        let mut n = node(qualified, kind, name, qualified, "s.ts", Language::Typescript, start);
        n.end_line = end;
        n.start_column = if qualified.contains("::") { 2 } else { 0 };
        n.is_static = is_static;
        ctx.add_node(n);
    }
    ctx.record_supertype("Shop", "Base");
    ctx
}

fn answer(caller: &str, line: u32, written: &str, name: &str) -> Option<Option<(String, f64, ResolvedBy)>> {
    let ctx = shop();
    let mut r = uref(caller, name, EdgeKind::Calls.into(), "s.ts", Language::Typescript, line);
    r.column = SHOP.lines().nth(line as usize - 1).and_then(|l| l.find(written)).unwrap_or(0) as u32;
    match_js_super_call(&r, &ctx, &JsImportResolver::new()).map(|found| found.map(|e| (e.target_node_id, e.confidence, e.resolved_by)))
}

#[test]
fn class_field_caller_links_parent_method() {
    assert_eq!(answer("Shop::handler", 6, "super.run", "run"), Some(Some(("Base::run".into(), 0.9, ResolvedBy::InstanceMethod))));
}

#[test]
fn static_caller_skips_instance_method() {
    assert_eq!(answer("Shop::make", 7, "super.run", "run"), Some(None));
}

#[test]
fn not_written_on_super_is_left_alone() {
    assert_eq!(answer("Shop::go", 8, "this.run", "run"), None);
}

#[test]
fn object_literal_method_is_left_alone() {
    assert_eq!(answer("lit::run", 10, "super.run", "run"), None);
}
