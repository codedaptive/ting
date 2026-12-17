//! Self-target calls: fork `name-matcher.ts:4325-4357,4423-4427,32270-32275`.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_go_memo::GoMemo;
use resolve_driver::match_reference;
use resolve_name_memo::ExactNameMemo;
use resolve_scope_data::RustMemo;
use resolve_type_memo::SwiftMemo;

const FILE: &str = "Sources/A/Service.swift";

const CALLER: &str = "service-register";

fn fixture(call: &str, other: bool) -> (MemoryContext, UnresolvedRef) {
    let mut nodes = vec![
        node("service", NodeKind::Class, "Service", "Service", FILE, Language::Swift, 1),
        node(CALLER, NodeKind::Method, "register", "Service::register", FILE, Language::Swift, 2),
    ];
    if other {
        nodes.push(node("other-register", NodeKind::Method, "register", "Other::register", "Sources/A/Other.swift", Language::Swift, 2));
    }
    let mut ctx = context_of(nodes);
    ctx.add_file(FILE, &format!("class Service {{\n    func register() {{\n        {call}\n    }}\n}}\n"));
    let mut r = uref(CALLER, "register", EdgeKind::Calls.into(), FILE, Language::Swift, 3);
    r.column = 8;
    (ctx, r)
}

fn target(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<String> {
    match_reference(r, ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| m.target_node_id)
}

fn js_fixture(language: Language, declaration: &str, call: &str) -> (MemoryContext, UnresolvedRef) {
    let file = "service.ts";
    let source = format!("class Service {{\n    {declaration}\n    register() {{\n        {call}\n    }}\n}}\n");
    let mut ctx = MemoryContext::default();
    for (id, kind, name, qualified, start, end) in [
        ("service", NodeKind::Class, "Service", "Service", 1, 6),
        (CALLER, NodeKind::Method, "register", "Service::register", 3, 5),
    ] {
        ctx.add_node(::shared_model::Node {
            id: id.into(), kind, name: name.into(), qualified_name: qualified.into(),
            file_path: file.into(), language, start_line: start, end_line: end,
            start_column: 0, end_column: 0, docstring: None, signature: None,
            visibility: None, is_exported: None, is_async: None, is_static: None,
            is_abstract: None, decorators: None, type_parameters: None, return_type: None,
            updated_at: 0,
        });
    }
    ctx.add_file(file, &source);
    let r = UnresolvedRef {
        from_node_id: CALLER.into(), reference_name: "register".into(),
        reference_kind: EdgeKind::Calls.into(), line: 4, column: 8,
        file_path: file.into(), language, candidates: None, row_id: None, name_tail: None,
    };
    (ctx, r)
}

#[test]
fn swift_chained_call_does_not_bind_to_its_namesake_caller() {
    let (ctx, r) = fixture("BGTaskScheduler.shared.register()", false);
    assert_eq!(target(&ctx, &r), None);
}

#[test]
fn swift_bare_recursion_keeps_the_caller() {
    let (ctx, r) = fixture("register()", false);
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

#[test]
fn swift_self_recursion_keeps_the_caller() {
    let (ctx, r) = fixture("self.register()", false);
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

#[test]
fn typescript_self_field_typed_owner_keeps_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "next: Service;", "this.next.register();");
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

#[test]
fn typescript_self_field_typed_other_refuses_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "next: Other;", "this.next.register();");
    assert_eq!(target(&ctx, &r), None);
}

#[test]
fn typescript_two_field_links_refuse_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "a: Service;", "this.a.b.register();");
    assert_eq!(target(&ctx, &r), None);
}

#[test]
fn global_self_is_not_the_caller() {
    let (ctx, r) = js_fixture(Language::Javascript, "", "self.register();");
    assert_eq!(target(&ctx, &r), None);
}

#[test]
fn javascript_bound_self_keeps_caller() {
    let (ctx, r) = js_fixture(Language::Javascript, "var self = this;", "self.register();");
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}
