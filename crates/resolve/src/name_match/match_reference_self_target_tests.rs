// codechi:test rit
//! Self-target calls: fork `name-matcher.ts:4325-4357,4423-4427,32270-32275`.

use crate::name_match::ExactNameMemo;
use super::match_reference;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, source_ref, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind};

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

fn clear_fixture(language: Language, call: &str) -> (MemoryContext, UnresolvedRef) {
    let (file, source) = match language {
        Language::Rust => ("src/lib.rs", format!("struct Cache;\nimpl Cache {{\n    fn clear(&self) {{\n        {call}\n    }}\n}}\n")),
        Language::Python => ("cache.py", format!("class Cache:\n    def clear(self):\n        {call}\n")),
        _ => unreachable!(),
    };
    let line = if language == Language::Rust { 4 } else { 3 };
    let mut ctx = context_of(vec![node("clear", NodeKind::Method, "clear", "Cache::clear", file, language, line - 1)]);
    ctx.add_file(file, &source);
    let mut r = uref("clear", "clear", EdgeKind::Calls.into(), file, language, line);
    r.column = 8;
    (ctx, r)
}

// Fork name-matcher.ts:32275, :4423-4427 refuses a Rust chain written on another receiver.
#[test]
fn zut_rust_chained_clear_does_not_target_its_caller() {
    let (ctx, r) = clear_fixture(Language::Rust, "self.cache.lock().unwrap().clear();");
    assert_eq!(target(&ctx, &r), None);
}

// Fork name-matcher.ts:32275, :4423-4427 preserves a Rust self call.
#[test]
fn zut_rust_self_clear_keeps_its_caller() {
    let (ctx, r) = clear_fixture(Language::Rust, "self.clear();");
    assert_eq!(target(&ctx, &r).as_deref(), Some("clear"));
}

// Fork name-matcher.ts:32275, :4423-4427 preserves a bare Rust call.
#[test]
fn zut_rust_bare_clear_keeps_its_caller() {
    let file = "src/lib.rs";
    let source = "fn clear() {\n    clear();\n}\n";
    let mut ctx = context_of(vec![node("clear", NodeKind::Function, "clear", "clear", file, Language::Rust, 1)]);
    ctx.add_file(file, source);
    let mut r = uref("clear", "clear", EdgeKind::Calls.into(), file, Language::Rust, 2);
    r.column = 4;
    assert_eq!(target(&ctx, &r).as_deref(), Some("clear"));
}

// Fork name-matcher.ts:32275, :4423-4427 applies to a Python non-self receiver too.
#[test]
fn zut_python_chained_clear_does_not_target_its_caller() {
    let (ctx, r) = clear_fixture(Language::Python, "self.items.clear()");
    assert_eq!(target(&ctx, &r), None);
}

// Fork name-matcher.ts:32275, :4423-4427 preserves a Python self call.
#[test]
fn zut_python_self_clear_keeps_its_caller() {
    let (ctx, r) = clear_fixture(Language::Python, "self.clear()");
    assert_eq!(target(&ctx, &r).as_deref(), Some("clear"));
}

// Fork name-matcher.ts:32831-32834 types the written receiver before :32275 and :4423-4427 refuse the self-target.
#[test]
fn zut_rust_typed_written_receiver_answer_is_filtered() {
    let file = "src/lib.rs";
    let source = "struct Node { x: u8 }\nimpl Node {\n    fn len(&self) -> usize {\n        Node { x: 1 }.len()\n    }\n}\n";
    let mut ctx = context_of(vec![
        node("node", NodeKind::Struct, "Node", "Node", file, Language::Rust, 1),
        node("len", NodeKind::Method, "len", "Node::len", file, Language::Rust, 3),
    ]);
    ctx.add_file(file, source);
    let r = source_ref(source, "Node { x: 1 }.len()", "len", "len", file, EdgeKind::Calls.into());
    assert_eq!(target(&ctx, &r), None);
}

// Fork :32275 refuses a self-target when :4423-4427 sees a non-self receiver.
#[test]
fn zut_swift_chained_call_does_not_bind_to_its_namesake_caller() {
    let (ctx, r) = fixture("BGTaskScheduler.shared.register()", false);
    assert_eq!(target(&ctx, &r), None);
}

// Fork :4325-4347 and :4423-4427 retain receiverless recursion.
#[test]
fn zut_swift_bare_recursion_keeps_the_caller() {
    let (ctx, r) = fixture("register()", false);
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

// Fork :4353 and :4423-4427 recognize self as recursion.
#[test]
fn zut_swift_self_recursion_keeps_the_caller() {
    let (ctx, r) = fixture("self.register()", false);
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

// Fork :32275 refuses the caller even if another candidate exists.
#[test]
fn zut_swift_chained_call_with_another_candidate_never_returns_the_caller() {
    let (ctx, r) = fixture("BGTaskScheduler.shared.register()", true);
    assert_ne!(target(&ctx, &r).as_deref(), Some(CALLER));
}

// Fork name-matcher.ts:4423-4427 refuses the collapsed target at :32275.
#[test]
fn zut_typescript_chained_call_does_not_target_its_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "", "scheduler.shared.register();");
    assert_eq!(target(&ctx, &r), None);
}

fn js_fixture(language: Language, declaration: &str, call: &str) -> (MemoryContext, UnresolvedRef) {
    let file = "service.ts";
    let source = format!("class Service {{\n    {declaration}\n    register() {{\n        {call}\n    }}\n}}\n");
    let mut ctx = MemoryContext::default();
    for (id, kind, name, qualified, start, end) in [
        ("service", NodeKind::Class, "Service", "Service", 1, 6),
        (CALLER, NodeKind::Method, "register", "Service::register", 3, 5),
    ] {
        ctx.add_node(::shared::Node {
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
fn zut_typescript_self_field_typed_owner_keeps_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "next: Service;", "this.next.register();");
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

#[test]
fn zut_typescript_self_field_typed_other_refuses_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "next: Other;", "this.next.register();");
    assert_eq!(target(&ctx, &r), None);
}

#[test]
fn zut_typescript_constructed_self_field_keeps_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "this.child = new Service();", "this.child.register();");
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

#[test]
fn zut_typescript_two_field_links_refuse_caller() {
    let (ctx, r) = js_fixture(Language::Typescript, "a: Service;", "this.a.b.register();");
    assert_eq!(target(&ctx, &r), None);
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:4663 (from :14606) and :32140: a bare Python call names no method (Python has no implicit
    // self, :4634), so neither exact nor fuzzy matching finds `Cache::clear`; :32275 and :4423-4427 do not refuse it.
    #[test]
    fn zit_python_bare_clear_does_not_target_its_caller() {
        let (ctx, r) = clear_fixture(Language::Python, "clear()");
        assert_eq!(target(&ctx, &r), None);
    }

    #[test]
    fn zit_global_self_is_not_the_caller() {
        let (ctx, r) = js_fixture(Language::Javascript, "", "self.register();");
        assert_eq!(target(&ctx, &r), None);
    }

    #[test]
    fn zit_javascript_bound_self_keeps_caller() {
        let (ctx, r) = js_fixture(Language::Javascript, "var self = this;", "self.register();");
        assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
    }

    #[test]
    fn zit_typed_self_field_is_the_caller() {
        let (ctx, r) = js_fixture(Language::Typescript, "next: Service;", "this.next.register();");
        assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
    }
}

// Fork name-matcher.ts:4325-4326, :4423-4427, :32270-32275 keeps this self-target.
#[test]
fn zut_arkts_attribute_self_call_through_receiver_keeps_its_caller() {
    let file = "entry/src/main/ets/pages/Index.ets";
    let source = "@Extend(Text)\nfunction x() {\n  Text().x()\n}\n";
    let mut caller = node("x", NodeKind::Function, "x", "x", file, Language::Arkts, 2);
    caller.decorators = Some(vec!["Extend".into()]);
    let mut ctx = context_of(vec![caller]);
    ctx.add_file(file, source);
    let mut r = uref("x", ".x", EdgeKind::Calls.into(), file, Language::Arkts, 3);
    r.column = 8;
    assert_eq!(target(&ctx, &r).as_deref(), Some("x"));
}
