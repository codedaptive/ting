// codechi:test rit
use super::match_ts_this_field_call::match_ts_this_field_call;
use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

fn add(ctx: &mut MemoryContext, file: &str, kind: NodeKind, name: &str, qn: &str, start: u32, end: u32) {
    let mut n = node(qn, kind, name, qn, file, Language::Typescript, start);
    n.end_line = end;
    n.is_exported = Some(true);
    ctx.add_node(n);
}

fn fixture() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/base_remote.ts", BASE_REMOTE);
    ctx.add_file("src/sub_remote.ts", SUB_REMOTE);
    for (kind, name, qn, start, end) in [
        (NodeKind::Class, "Ledger", "Ledger", 1, 3),
        (NodeKind::Method, "record", "Ledger::record", 2, 2),
        (NodeKind::Class, "RemoteBase", "RemoteBase", 5, 7),
    ] { add(&mut ctx, "src/base_remote.ts", kind, name, qn, start, end); }
    for (kind, name, qn, start, end) in [
        (NodeKind::Class, "RemoteChild", "RemoteChild", 4, 8),
        (NodeKind::Method, "book", "RemoteChild::book", 5, 7),
        (NodeKind::Class, "AliasChild", "AliasChild", 10, 14),
        (NodeKind::Method, "book", "AliasChild::book", 11, 13),
    ] { add(&mut ctx, "src/sub_remote.ts", kind, name, qn, start, end); }
    ctx
}

// The base is resolved through its file's import; Ledger is declared beside RemoteBase.
// Fork :30919-30938 resolves the base import; :31028-31030 looks Ledger up from the base's file.
#[test] fn zut_base_walk_imported_base() {
    let ctx = fixture();
    let r = uref("RemoteChild::book", "this.ledger.record", EdgeKind::Calls.into(), "src/sub_remote.ts", Language::Typescript, 6);
    let found = match_ts_this_field_call("ledger", "record", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("Ledger::record".into(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork :30919-30938 resolves the imported alias to RemoteBase.
#[test] fn zut_base_walk_aliased_imported_base() {
    let ctx = fixture();
    let r = uref("AliasChild::book", "this.ledger.record", EdgeKind::Calls.into(), "src/sub_remote.ts", Language::Typescript, 12);
    let found = match_ts_this_field_call("ledger", "record", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("Ledger::record".into(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork :30919-30938: a package import that resolves to nothing supplies no base,
// not even the same-file MissingBase.
#[test] fn zut_base_walk_unresolved_package_base() {
    let mut ctx = MemoryContext::default();
    let file = "src/package.ts";
    ctx.add_file(file, "import { MissingBase } from 'missing-package';\nclass Child extends MissingBase {\n run() { this.x.use(); }\n}\nclass MissingBase {\n x: Target;\n}\nclass Target {\n use() {}\n}\n");
    add(&mut ctx, file, NodeKind::Class, "Child", "Child", 2, 4);
    add(&mut ctx, file, NodeKind::Method, "run", "Child::run", 3, 3);
    add(&mut ctx, file, NodeKind::Class, "MissingBase", "MissingBase", 5, 7);
    add(&mut ctx, file, NodeKind::Class, "Target", "Target", 8, 10);
    add(&mut ctx, file, NodeKind::Method, "use", "Target::use", 9, 9);
    let r = uref("Child::run", "this.x.use", EdgeKind::Calls.into(), file, Language::Typescript, 3);
    assert!(match_ts_this_field_call("x", "use", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default()).is_none());
}

fn add_id(ctx: &mut MemoryContext, id: &str, file: &str, kind: NodeKind, name: &str, qn: &str, start: u32, end: u32) {
    let mut n = node(id, kind, name, qn, file, Language::Typescript, start);
    n.end_line = end;
    n.is_exported = Some(true);
    ctx.add_node(n);
}

fn imported_field(namespace: bool) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    let (import, ty) = if namespace { ("import * as m from './target';", "m.Service") } else { ("import { Service } from './target';", "Service") };
    ctx.add_file("src/base.ts", &format!("{import}\nexport class Base {{\n protected service: {ty};\n}}\n"));
    ctx.add_file("src/child.ts", "import { Base } from './base';\nclass Child extends Base {\n run() { this.service.go(); }\n}\n");
    ctx.add_file("src/target.ts", "export class Service {\n go() {}\n}\n");
    ctx.add_file("src/decoy.ts", "export class Service {\n go() {}\n}\n");
    add(&mut ctx, "src/base.ts", NodeKind::Class, "Base", "Base", 2, 4);
    add(&mut ctx, "src/child.ts", NodeKind::Class, "Child", "Child", 2, 4);
    add(&mut ctx, "src/child.ts", NodeKind::Method, "run", "Child::run", 3, 3);
    add_id(&mut ctx, "target", "src/target.ts", NodeKind::Class, "Service", "Service", 1, 3);
    add_id(&mut ctx, "target-go", "src/target.ts", NodeKind::Method, "go", "Service::go", 2, 2);
    add_id(&mut ctx, "decoy", "src/decoy.ts", NodeKind::Class, "Service", "Service", 1, 3);
    add_id(&mut ctx, "decoy-go", "src/decoy.ts", NodeKind::Method, "go", "Service::go", 2, 2);
    ctx
}

fn check_imported_field(ctx: &MemoryContext) {
    let r = uref("Child::run", "this.service.go", EdgeKind::Calls.into(), "src/child.ts", Language::Typescript, 3);
    let found = match_ts_this_field_call("service", "go", &r, ctx, &JsImportResolver::new(), &TsFieldMemo::default());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("target-go".into(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork :31028-31031 imports the field's type from the declaring base's file.
#[test] fn zut_base_walk_declaring_file_imports_field_type() {
    check_imported_field(&imported_field(false));
}

// Fork :31014, :21301-21314 preserve the namespace when resolving the import.
#[test] fn zut_base_walk_declaring_file_namespace_imports_field_type() {
    check_imported_field(&imported_field(true));
}

fn outside_supertype(ambient: bool) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"pkg":"1"}}"#);
    ctx.add_file("src/use.ts", "import { External } from 'pkg';\nclass Service extends External {\n}\nclass Owner {\n service: Service;\n run() { this.service.go(); }\n}\nclass External {\n go() {}\n}\n");
    add(&mut ctx, "src/use.ts", NodeKind::Class, "Service", "Service", 2, 3);
    add(&mut ctx, "src/use.ts", NodeKind::Class, "Owner", "Owner", 4, 7);
    add(&mut ctx, "src/use.ts", NodeKind::Method, "run", "Owner::run", 6, 6);
    add(&mut ctx, "src/use.ts", NodeKind::Class, "External", "External", 8, 10);
    add(&mut ctx, "src/use.ts", NodeKind::Method, "go", "External::go", 9, 9);
    ctx.add_file("src/decoy.ts", "class Service {\n go() {}\n}\n");
    add_id(&mut ctx, "decoy-service", "src/decoy.ts", NodeKind::Class, "Service", "Service", 1, 3);
    add_id(&mut ctx, "decoy-go", "src/decoy.ts", NodeKind::Method, "go", "Service::go", 2, 2);
    if ambient {
        ctx.add_file("src/pkg.d.ts", "declare module 'pkg' {\n export interface External {\n  go(): void;\n }\n}\n");
        add_id(&mut ctx, "ambient", "src/pkg.d.ts", NodeKind::Interface, "External", "External", 2, 4);
        add_id(&mut ctx, "ambient-go", "src/pkg.d.ts", NodeKind::Method, "go", "External::go", 3, 3);
    }
    ctx
}

// Fork :30570-30572 and :30616 skip an outside supertype without making the chain incomplete.
#[test] fn zut_base_walk_outside_supertype_is_complete() {
    let ctx = outside_supertype(false);
    let r = uref("Owner::run", "this.service.go", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 6);
    assert!(match_ts_this_field_call("service", "go", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default()).is_none());
}

// Fork :30570-30572, :30965-30974 use the ambient declaration for the supertype.
#[test] fn zut_base_walk_outside_supertype_uses_ambient_interface() {
    let ctx = outside_supertype(true);
    let r = uref("Owner::run", "this.service.go", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 6);
    let found = match_ts_this_field_call("service", "go", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("ambient-go".into(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork :31054-31066 chooses the nearest declared method when neither type is local.
#[test] fn zut_base_walk_multiple_declared_methods_choose_nearest() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/app/use.ts", "class Owner {\n service: Service;\n run() { this.service.go(); }\n}\n");
    add(&mut ctx, "src/app/use.ts", NodeKind::Class, "Owner", "Owner", 1, 4);
    add(&mut ctx, "src/app/use.ts", NodeKind::Method, "run", "Owner::run", 3, 3);
    for (id, file) in [("far", "src/else/service.ts"), ("near", "src/app/service.ts")] {
        ctx.add_file(file, "class Service {\n go() {}\n}\n");
        add_id(&mut ctx, &format!("{id}-class"), file, NodeKind::Class, "Service", "Service", 1, 3);
        add_id(&mut ctx, id, file, NodeKind::Method, "go", "Service::go", 2, 2);
    }
    let r = uref("Owner::run", "this.service.go", EdgeKind::Calls.into(), "src/app/use.ts", Language::Typescript, 3);
    let found = match_ts_this_field_call("service", "go", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("near".into(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork :31052-31053 prefers the imported file even when another candidate is nearer.
#[test] fn zut_base_walk_multiple_declared_methods_choose_imported() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/app/use.ts", "import { Service } from '../remote/service';\nclass Owner {\n service: Service;\n run() { this.service.go(); }\n}\n");
    add(&mut ctx, "src/app/use.ts", NodeKind::Class, "Owner", "Owner", 2, 5);
    add(&mut ctx, "src/app/use.ts", NodeKind::Method, "run", "Owner::run", 4, 4);
    for (id, file) in [("near", "src/app/service.ts"), ("imported", "src/remote/service.ts")] {
        ctx.add_file(file, "export class Service extends Missing {\n go: () => void;\n}\nnamespace Other { class Service {\n go() {}\n} }\n");
        add_id(&mut ctx, &format!("{id}-class"), file, NodeKind::Class, "Service", "Service", 1, 3);
        add_id(&mut ctx, &format!("{id}-property"), file, NodeKind::Property, "go", "Service::go", 2, 2);
        add_id(&mut ctx, &format!("{id}-second"), file, NodeKind::Class, "Service", "Other::Service", 4, 6);
        add_id(&mut ctx, id, file, NodeKind::Method, "go", "Other::Service::go", 5, 5);
    }
    let r = uref("Owner::run", "this.service.go", EdgeKind::Calls.into(), "src/app/use.ts", Language::Typescript, 4);
    let found = match_ts_this_field_call("service", "go", &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("imported".into(), 0.85, ResolvedBy::InstanceMethod)));
}

const BASE_REMOTE: &str = r#"export class Ledger {
  record(): void {}
}

export class RemoteBase {
  constructor(protected ledger: Ledger) {}
}
"#;

const SUB_REMOTE: &str = r#"import { RemoteBase } from './base_remote';
import { RemoteBase as AliasBase } from './base_remote';

export class RemoteChild extends RemoteBase {
  book(): void {
    this.ledger.record();
  }
}

export class AliasChild extends AliasBase {
  book(): void {
    this.ledger.record();
  }
}
"#;
