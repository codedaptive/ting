// codechi:test rit
use super::ts_method_up_chain::ts_method_up_chain;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// A node of `a.ts` named by the last `::` segment of `qn`.
fn add(ctx: &mut MemoryContext, id: &str, kind: NodeKind, qn: &str, start: u32, end: u32) {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(id, kind, name, qn, "a.ts", Language::Typescript, start);
    n.end_line = end;
    ctx.add_node(n);
}

fn add_namesake(ctx: &mut MemoryContext, name: &str) {
    let source = format!("export class {name} {{\n go() {{}}\n}}\n");
    ctx.add_file("other.ts", &source);
    let mut class = node("other-class", NodeKind::Class, name, name, "other.ts", Language::Typescript, 1);
    class.end_line = 3;
    ctx.add_node(class);
    let mut method = node("other-go", NodeKind::Method, "go", &format!("{name}::go"), "other.ts", Language::Typescript, 2);
    method.end_line = 2;
    ctx.add_node(method);
}

fn chain(ctx: &MemoryContext, cls: &str, method: &str) -> (Option<String>, bool) {
    let cls = ctx.get_node_by_id(cls).expect("fixture class");
    let r = uref("caller", "this.x.go", EdgeKind::Calls.into(), "a.ts", Language::Typescript, 1);
    let (found, complete) = ts_method_up_chain(&cls, method, &r, ctx, &JsImportResolver::new(), 0);
    (found.map(|n| n.id), complete)
}

// Fork name-matcher.ts:30600-30605: the own method answers before the depth limit (:30610) is read, so a class at
// depth 10 still gives its own method, and the chain is complete.
#[test]
fn zut_own_method_answers_at_the_depth_limit() {
    let mut ctx = MemoryContext::default();
    let mut cls = node("cls", NodeKind::Class, "Tool", "Tool", "a.ts", Language::Typescript, 1);
    cls.end_line = 5;
    let mut method = node("method", NodeKind::Method, "use", "Tool::use", "a.ts", Language::Typescript, 2);
    method.end_line = 3;
    ctx.add_node(method);
    let r = uref("caller", "this.tool.use", EdgeKind::Calls.into(), "a.ts", Language::Typescript, 9);
    let (found, complete) = ts_method_up_chain(&cls, "use", &r, &ctx, &JsImportResolver::new(), 10);
    assert_eq!((found.map(|n| n.id).as_deref(), complete), (Some("method"), true));
}

// Fork :30610: past its own members, a class at the depth limit answers no method and an incomplete chain.
#[test]
fn zut_depth_limit_is_incomplete() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class A extends B {\n}\nclass B {\n go() {}\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 1, 2);
    add(&mut ctx, "b", NodeKind::Class, "B", 3, 5);
    add(&mut ctx, "b-go", NodeKind::Method, "B::go", 4, 4);
    let cls = ctx.get_node_by_id("a").expect("fixture class");
    let r = uref("caller", "this.x.go", EdgeKind::Calls.into(), "a.ts", Language::Typescript, 1);
    let (found, complete) = ts_method_up_chain(&cls, "go", &r, &ctx, &JsImportResolver::new(), 10);
    assert_eq!((found, complete), (None, false));
}

// Fork :30605-30609: a property of the name ends the walk with no method and an incomplete chain, even though the
// base declares the method.
#[test]
fn zut_property_of_the_name_is_incomplete() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class A extends B {\n go: () => void;\n}\nclass B {\n go() {}\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 1, 3);
    add(&mut ctx, "a-go", NodeKind::Property, "A::go", 2, 2);
    add(&mut ctx, "b", NodeKind::Class, "B", 4, 6);
    add(&mut ctx, "b-go", NodeKind::Method, "B::go", 5, 5);
    assert_eq!(chain(&ctx, "a", "go"), (None, false));
}

// Fork :30611-30612: a head that extends a mixin call has no supertype list: no method, incomplete.
#[test]
fn zut_mixin_head_is_incomplete() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class A extends Mixin(B) {\n}\nclass B {\n go() {}\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 1, 2);
    add(&mut ctx, "b", NodeKind::Class, "B", 3, 5);
    add(&mut ctx, "b-go", NodeKind::Method, "B::go", 4, 4);
    assert_eq!(chain(&ctx, "a", "go"), (None, false));
}

// Fork :30614-30625: a supertype found with the method answers it.
#[test]
fn zut_supertype_method_answers() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class A extends B {\n}\nclass B {\n go() {}\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 1, 2);
    add(&mut ctx, "b", NodeKind::Class, "B", 3, 5);
    add(&mut ctx, "b-go", NodeKind::Method, "B::go", 4, 4);
    assert_eq!(chain(&ctx, "a", "go"), (Some("b-go".to_string()), true));
}

// Fork :30617-30620: a supertype the file names but nothing declares makes the chain incomplete.
#[test]
fn zut_missing_supertype_is_incomplete() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class A extends Gone {\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 1, 2);
    add_namesake(&mut ctx, "Gone");
    assert_eq!(chain(&ctx, "a", "go"), (None, false));
}

// Fork :30614-30625: every supertype found and none with the method: no method, a complete chain.
#[test]
fn zut_found_chain_without_the_method_is_complete() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class A extends B {\n}\nclass B {\n stop() {}\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 1, 2);
    add(&mut ctx, "b", NodeKind::Class, "B", 3, 5);
    add(&mut ctx, "b-stop", NodeKind::Method, "B::stop", 4, 4);
    assert_eq!(chain(&ctx, "a", "go"), (None, true));
}

// Fork :30616,30622-30623: a supertype whose own walk is incomplete (its base is missing) makes the chain incomplete.
#[test]
fn zut_incomplete_sub_walk_is_incomplete() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class A extends B {\n}\nclass B extends Gone {\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 1, 2);
    add(&mut ctx, "b", NodeKind::Class, "B", 3, 4);
    add_namesake(&mut ctx, "Gone");
    assert_eq!(chain(&ctx, "a", "go"), (None, false));
}

// Fork :30616: a supertype imported from a package outside the project is skipped, even when a project class has
// the same name, and leaves the chain complete.
#[test]
fn zut_outside_supertype_is_skipped_and_complete() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"pkg":"1"}}"#);
    ctx.add_file("a.ts", "import { External } from 'pkg';\nclass A extends External {\n}\n");
    add(&mut ctx, "a", NodeKind::Class, "A", 2, 3);
    add_namesake(&mut ctx, "External");
    assert_eq!(chain(&ctx, "a", "go"), (None, true));
}
