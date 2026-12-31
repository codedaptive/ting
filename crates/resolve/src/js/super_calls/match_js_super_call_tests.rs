// codechi:test rit
use super::match_js_super_call::match_js_super_call;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const SHOP: &str = "class Base {\n  run() {}\n  static build() {}\n}\nclass Shop extends Base {\n  handler = () => super.run();\n  static make() { return super.run(); }\n  go() { this.run(); }\n}\nconst lit = { run() { return super.run(); } };\n";

/// `SHOP` indexed: the classes, their members, the object literal's method, and `Shop extends Base` recorded.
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

/// The answer for the call to `name` written at `written` on `line`, made in `caller`.
fn answer(caller: &str, line: u32, written: &str, name: &str) -> Option<Option<(String, f64, ResolvedBy)>> {
    let ctx = shop();
    let mut r = uref(caller, name, EdgeKind::Calls.into(), "s.ts", Language::Typescript, line);
    r.column = SHOP.lines().nth(line as usize - 1).and_then(|l| l.find(written)).unwrap_or(0) as u32;
    match_js_super_call(&r, &ctx, &JsImportResolver::new()).map(|found| found.map(|e| (e.target_node_id, e.confidence, e.resolved_by)))
}

// Fork js-super-calls.ts:57-59: a class field's arrow uses the field's class's `super`.
#[test]
fn zut_class_field_caller_links_parent_method() {
    assert_eq!(answer("Shop::handler", 6, "super.run", "run"), Some(Some(("Base::run".into(), 0.9, ResolvedBy::InstanceMethod))));
}

// A static member's `super` reaches only static methods: Base's `run` is an instance method.
#[test]
fn zut_static_caller_skips_instance_method() {
    assert_eq!(answer("Shop::make", 7, "super.run", "run"), Some(None));
}

#[test]
fn zut_not_written_on_super_is_left_alone() {
    assert_eq!(answer("Shop::go", 8, "this.run", "run"), None);
}

// Fork js-super-calls.ts:46-52: an object literal's method is placed in no class, so other strategies answer.
#[test]
fn zut_object_literal_method_is_left_alone() {
    assert_eq!(answer("lit::run", 10, "super.run", "run"), None);
}

#[test]
fn zut_unknown_caller_is_left_alone() {
    assert_eq!(answer("Nowhere::run", 6, "super.run", "run"), None);
}

const PARENTS: &str = "export class Store2 {\n  save(): void {}\n}\n\nexport default class Repo {\n  load(): void {}\n}\n\nexport class Peer2 {\n  extra(): void {}\n}\n\nexport class Base2 {\n  run(): void {}\n}\n";
const ALIAS: &str = "import Data, { Store2 as S, Peer2 as P, Base2 } from './parents';\n\nclass Cached2 extends S {\n  save(): void { super.save(); }\n}\n\nclass Users extends Data {\n  load(): void { super.load(); }\n}\n\nclass Kid extends Base2 implements P {\n  extra(): void { super.extra(); }\n}\n";

/// `parents.ts` and `alias.ts`, written for this test, indexed, each class's resolved supertype nodes (extends and
/// implements targets alike) recorded through the import aliases; the fork's extends edges
/// (resolution/index.ts:1160-1170) are the subset the superclass query keeps.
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

/// The answer for the `super.<name>()` call on `line` of `alias.ts`, made in `caller`.
fn aliased_answer(caller: &str, line: u32, name: &str) -> Option<Option<(String, f64)>> {
    let ctx = aliased();
    let mut r = uref(caller, name, EdgeKind::Calls.into(), "src/alias.ts", Language::Typescript, line);
    r.column = ALIAS.lines().nth(line as usize - 1).and_then(|l| l.find("super.")).unwrap_or(0) as u32;
    match_js_super_call(&r, &ctx, &JsImportResolver::new()).map(|found| found.map(|e| (e.target_node_id, e.confidence)))
}

// The extends edge is recorded through `Store2 as S`, so Store2::save is linked at 0.9.
#[test]
fn zut_parent_imported_under_an_alias_links_its_method() {
    assert_eq!(aliased_answer("Cached2::save", 4, "save"), Some(Some(("Store2::save".into(), 0.9))));
}

// `extends Data`, the default import of `export default class Repo`, gives Repo::load.
#[test]
fn zut_default_imported_parent_links_its_method() {
    assert_eq!(aliased_answer("Users::load", 8, "load"), Some(Some(("Repo::load".into(), 0.9))));
}

// The fork's extends edge (resolution/index.ts:1160-1170) leaves `implements P` (Peer2, which has `extra`) out, and
// Base2 has no `extra`: no edge.
#[test]
fn zut_aliased_implemented_class_is_not_a_parent() {
    assert_eq!(aliased_answer("Kid::extra", 12, "extra"), Some(None));
}
