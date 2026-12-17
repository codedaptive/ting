use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_javascript::match_js_super_call;

const PARENTS: &str = "export class Store2 {\n  save(): void {}\n}\n\nexport default class Repo {\n  load(): void {}\n}\n\nexport class Peer2 {\n  extra(): void {}\n}\n\nexport class Base2 {\n  run(): void {}\n}\n";

const ALIAS: &str = "import Data, { Store2 as S, Peer2 as P, Base2 } from './parents';\n\nclass Cached2 extends S {\n  save(): void { super.save(); }\n}\n\nclass Users extends Data {\n  load(): void { super.load(); }\n}\n\nclass Kid extends Base2 implements P {\n  extra(): void { super.extra(); }\n}\n";

fn aliased() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/parents.ts", PARENTS);
    ctx.add_file("src/alias.ts", ALIAS);
    let members: [(&str, &str, NodeKind, u32, u32); 14] = [
        ("src/parents.ts", "Store2", NodeKind::Class, 1, 3),
        ("src/parents.ts", "Store2::save", NodeKind::Method, 2, 2),
        ("src/parents.ts", "Repo", NodeKind::Class, 5, 7),
        ("src/parents.ts", "Repo::load", NodeKind::Method, 6, 6),
        ("src/parents.ts", "Peer2", NodeKind::Class, 9, 11),
        ("src/parents.ts", "Peer2::extra", NodeKind::Method, 10, 10),
        ("src/parents.ts", "Base2", NodeKind::Class, 13, 15),
        ("src/parents.ts", "Base2::run", NodeKind::Method, 14, 14),
        ("src/alias.ts", "Cached2", NodeKind::Class, 3, 5),
        ("src/alias.ts", "Cached2::save", NodeKind::Method, 4, 4),
        ("src/alias.ts", "Users", NodeKind::Class, 7, 9),
        ("src/alias.ts", "Users::load", NodeKind::Method, 8, 8),
        ("src/alias.ts", "Kid", NodeKind::Class, 11, 13),
        ("src/alias.ts", "Kid::extra", NodeKind::Method, 12, 12),
    ];
    for (file, qualified, kind, start, end) in members {
        let name = qualified.rsplit("::").next().unwrap_or(qualified);
        let mut n = node(qualified, kind, name, qualified, file, Language::Typescript, start);
        n.end_line = end;
        n.start_column = if qualified.contains("::") { 2 } else { 0 };
        ctx.add_node(n);
    }
    for (child, parent) in [("Cached2", "Store2"), ("Users", "Repo"), ("Kid", "Base2"), ("Kid", "Peer2")] {
        ctx.record_supertype(child, parent);
    }
    ctx
}

fn aliased_answer(caller: &str, line: u32, name: &str) -> Option<Option<(String, f64)>> {
    let ctx = aliased();
    let mut r = uref(caller, name, EdgeKind::Calls.into(), "src/alias.ts", Language::Typescript, line);
    r.column = ALIAS.lines().nth(line as usize - 1).and_then(|l| l.find("super.")).unwrap_or(0) as u32;
    match_js_super_call(&r, &ctx, &JsImportResolver::new()).map(|found| found.map(|e| (e.target_node_id, e.confidence)))
}

#[test]
fn parent_imported_under_an_alias_links_its_method() {
    assert_eq!(aliased_answer("Cached2::save", 4, "save"), Some(Some(("Store2::save".into(), 0.9))));
}

#[test]
fn default_imported_parent_links_its_method() {
    assert_eq!(aliased_answer("Users::load", 8, "load"), Some(Some(("Repo::load".into(), 0.9))));
}

#[test]
fn aliased_implemented_class_is_not_a_parent() {
    assert_eq!(aliased_answer("Kid::extra", 12, "extra"), Some(None));
}
