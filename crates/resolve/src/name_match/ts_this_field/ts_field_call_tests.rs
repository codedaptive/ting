// codechi:test rit
use super::ts_field_call::ts_field_call;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// A node of `file` with id `id`, named by the last `::` segment of `qn`.
fn add(ctx: &mut MemoryContext, id: &str, file: &str, kind: NodeKind, qn: &str, start: u32, end: u32) {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(id, kind, name, qn, file, Language::Typescript, start);
    n.end_line = end;
    n.is_exported = Some(true);
    ctx.add_node(n);
}

/// `this.service.go()` in `src/app/use.ts`, the field declared as `written` by the class `declaring`.
fn call(ctx: &MemoryContext, written: &str, declaring: &str) -> Option<(String, f64, ResolvedBy)> {
    let declaring = ctx.get_node_by_id(declaring).expect("fixture class");
    let r = uref("run", "this.service.go", EdgeKind::Calls.into(), "src/app/use.ts", Language::Typescript, 3);
    ts_field_call(written, &declaring, "go", &r, ctx, &JsImportResolver::new())
        .map(|found| (found.target_node_id, found.confidence, found.resolved_by))
}

fn hit(id: &str) -> Option<(String, f64, ResolvedBy)> {
    Some((id.to_string(), 0.85, ResolvedBy::InstanceMethod))
}

/// `Owner` in `src/app/use.ts` and a `Service` with `go` in `src/lib/service.ts`.
fn owner_and_service(owner_text: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/app/use.ts", owner_text);
    add(&mut ctx, "owner", "src/app/use.ts", NodeKind::Class, "Owner", 1, 4);
    ctx.add_file("src/lib/service.ts", "export class Service {\n go() {}\n}\n");
    add(&mut ctx, "service", "src/lib/service.ts", NodeKind::Class, "Service", 1, 3);
    add(&mut ctx, "service-go", "src/lib/service.ts", NodeKind::Method, "Service::go", 2, 2);
    ctx
}

// Fork name-matcher.ts:31014-31015: a type whose last segment does not start uppercase names no project type.
#[test]
fn zut_lowercase_type_is_none() {
    let mut ctx = owner_and_service("class Owner {\n}\n");
    add(&mut ctx, "lower-go", "src/lib/service.ts", NodeKind::Method, "service::go", 2, 2);
    assert_eq!(call(&ctx, "ns.service", "owner"), None);
}
// Fork :31014,31068: a dotted type is looked up by its last segment, here only declared in another file.
#[test]
fn zut_dotted_type_uses_last_segment() {
    assert_eq!(call(&owner_and_service("class Owner {\n}\n"), "lib.Service", "owner"), hit("service-go"));
}
// Fork :31032-31034: a type imported from a package outside the project that no project file declares has no
// project method, though a same-named project class has one.
#[test]
fn zut_outside_type_is_none() {
    let mut ctx = owner_and_service("import { Service } from 'pkg';\nclass Owner {\n}\n");
    ctx.add_disk_file("package.json", r#"{"dependencies":{"pkg":"1"}}"#);
    assert_eq!(call(&ctx, "Service", "owner"), None);
}
// Fork :31028-31036,31041: a field declared in another file is read from that file, whose own `Service` answers
// over the one beside the call.
#[test]
fn zut_declaring_file_decides_the_type() {
    let mut ctx = owner_and_service("class Owner {\n}\nclass Service {\n go() {}\n}\n");
    add(&mut ctx, "near-service", "src/app/use.ts", NodeKind::Class, "Service", 3, 5);
    add(&mut ctx, "near-go", "src/app/use.ts", NodeKind::Method, "Service::go", 4, 4);
    ctx.add_file("src/base/base.ts", "export class Base {\n}\nexport class Service {\n go() {}\n}\n");
    add(&mut ctx, "base", "src/base/base.ts", NodeKind::Class, "Base", 1, 2);
    add(&mut ctx, "base-service", "src/base/base.ts", NodeKind::Class, "Service", 3, 5);
    add(&mut ctx, "base-go", "src/base/base.ts", NodeKind::Method, "Service::go", 4, 4);
    assert_eq!(call(&ctx, "Service", "base"), hit("base-go"));
}
