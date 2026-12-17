// codechi:test rit
use super::ts_known_type_call::ts_known_type_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// A node of `file` named by the last `::` segment of `qn`, its id `qn`.
fn add(ctx: &mut MemoryContext, file: &str, kind: NodeKind, qn: &str, start: u32, end: u32) {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, Language::Typescript, start);
    n.end_line = end;
    n.is_exported = Some(true);
    ctx.add_node(n);
}

/// `Service.go` looked up from `a.ts`, the file `file`.
fn known(ctx: &MemoryContext, file: &str) -> Option<Option<String>> {
    let at = node("owner", NodeKind::Class, "Owner", "Owner", "a.ts", Language::Typescript, 1);
    let r = uref("Owner::run", "this.service.go", EdgeKind::Calls.into(), "a.ts", Language::Typescript, 3);
    ts_known_type_call("Service", file, "go", &at, &r, ctx, &JsImportResolver::new()).map(|m| m.map(|n| n.id))
}

fn service(head: &str, body: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("s.ts", &format!("export class Service {head}{{\n{body}\n}}\nclass Base {{\n stop() {{}}\n}}\n"));
    add(&mut ctx, "s.ts", NodeKind::Class, "Service", 1, 3);
    add(&mut ctx, "s.ts", NodeKind::Class, "Base", 4, 6);
    add(&mut ctx, "s.ts", NodeKind::Method, "Base::stop", 5, 5);
    ctx
}

// Fork name-matcher.ts:30708,30715-30716: the type `file` declares has the method.
#[test]
fn zut_declared_type_method() {
    let mut ctx = service("", " go() {}");
    add(&mut ctx, "s.ts", NodeKind::Method, "Service::go", 2, 2);
    assert_eq!(known(&ctx, "s.ts"), Some(Some("Service::go".into())));
}
// Fork :30717: every supertype found and none has the method: known to have none, no edge.
#[test]
fn zut_complete_chain_without_method_is_no_edge() {
    assert_eq!(known(&service("extends Base ", ""), "s.ts"), Some(None));
}
// Fork :30717: a supertype that can't be found leaves the answer to the caller's fallback.
#[test]
fn zut_missing_supertype_falls_through() {
    assert_eq!(known(&service("extends Gone ", ""), "s.ts"), None);
}
// Fork :30714: neither `file` nor `at`'s file declares or names the type.
#[test]
fn zut_unknown_type_falls_through() {
    let mut ctx = service("", " go() {}");
    add(&mut ctx, "s.ts", NodeKind::Method, "Service::go", 2, 2);
    ctx.add_file("a.ts", "class Owner {\n service: Service;\n run() { this.service.go(); }\n}\n");
    assert_eq!(known(&ctx, "a.ts"), None);
}
// Fork :30709-30710: what `at`'s file imports under the name stands for the type `file` does not declare.
#[test]
fn zut_type_named_by_an_import_of_at_file() {
    let mut ctx = service("", " go() {}");
    add(&mut ctx, "s.ts", NodeKind::Method, "Service::go", 2, 2);
    ctx.add_file("a.ts", "import { Service } from './s';\nclass Owner {\n service: Service;\n run() { this.service.go(); }\n}\n");
    assert_eq!(known(&ctx, "a.ts"), Some(Some("Service::go".into())));
}
// Fork :30710-30711,30714: a type `at`'s file imports from a package outside the project is not a known type.
#[test]
fn zut_outside_type_falls_through() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"pkg":"1"}}"#);
    ctx.add_file("a.ts", "import { Service } from 'pkg';\nclass Owner {\n service: Service;\n}\n");
    ctx.add_file("project.ts", "export class Service {\n go() {}\n}\n");
    add(&mut ctx, "project.ts", NodeKind::Class, "Service", 1, 3);
    add(&mut ctx, "project.ts", NodeKind::Method, "Service::go", 2, 2);
    assert_eq!(known(&ctx, "a.ts"), None);
}
