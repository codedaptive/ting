// codechi:test rit
use super::rust_named_type_call;
use ::resolve_base::context::MemoryContext;
use crate::rust::types::rust_read_type;
use crate::rust::types::RustTypeKind;
use crate::rust::types::RustTypeRead;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_named_type_selects_its_own_inherent_method() {
    let src = "pub struct Value;\nimpl Value {\n pub fn get(&self) {}\n}\nfn f() { here(); }\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let f = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        src,
        "here()",
        "get",
        &f.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(
        &RustWrittenType {
            text: "Value".into(),
            file: r.file_path.clone(),
            ..Default::default()
        },
        &r,
        cx,
    );
    let found = rust_named_type_call(&read, "get", &r, cx, 0)
        .flatten()
        .unwrap();
    assert_eq!(found.target_node_id, declared(&ctx, "src/lib.rs", "get").id);
}

const OWNER_WITH_OPEN: &str =
    "pub struct Thing;\nimpl Thing {\n    pub fn open(&self) -> u8 {\n        1\n    }\n}\n";
const OWNER_WITH_CLOSE: &str =
    "pub struct Thing;\nimpl Thing {\n    pub fn close(&self) -> u8 {\n        2\n    }\n}\n";
const CALLER: &str =
    "use crate::a::*;\nuse crate::b::*;\nfn f(t: Thing) {\n    let _last = 0;\n}\n";

/// The answer for `open` on the `Thing` that `src/c.rs` names through two glob uses, one `Thing` in `a.rs` and one in
/// `b.rs`, with the context that holds them.
fn open_on_thing(a: &str, b: &str) -> (MemoryContext, Option<Option<ResolvedRef>>) {
    let ctx = rust_project(&[
        ("src/lib.rs", "pub mod a;\npub mod b;\npub mod c;\n"),
        ("src/a.rs", a),
        ("src/b.rs", b),
        ("src/c.rs", CALLER),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/c.rs", "f");
    let r = source_ref(
        CALLER,
        "let _last",
        "open",
        &from.id,
        "src/c.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let thing = RustWrittenType {
        text: "Thing".into(),
        file: "src/c.rs".into(),
        ..Default::default()
    };
    let read = rust_read_type(&thing, &r, cx);
    let answer = rust_named_type_call(&read, "open", &r, cx, 0);
    (ctx, answer)
}

/// Multiple owners: two `Thing`s in different files both have `open`, so the name is unread and the call
/// gets no decision. The fork's `rustTypedMethodCall` returns `'unread'` unless exactly one owner has the method.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_two_owners_that_both_have_the_method_are_unread() {
    let (_ctx, answer) = open_on_thing(OWNER_WITH_OPEN, OWNER_WITH_OPEN);
    assert!(answer.is_none(), "a decision was taken between two owners");
}

/// Control (one owner has the method): the owner that has `open` answers for it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_of_two_owners_only_the_one_with_the_method_answers() {
    let (ctx, answer) = open_on_thing(OWNER_WITH_OPEN, OWNER_WITH_CLOSE);
    let found = answer.flatten().expect("the owner that has open answers");
    assert_eq!(found.target_node_id, declared(&ctx, "src/a.rs", "open").id);
}

#[test]
fn zut_ambiguous_impls_give_no_target() {
    use ::resolve_base::test_support::node;
    use ::shared::{Language, NodeKind};

    let traits = "pub trait A {\n fn m(&self) -> u8 { 1 }\n}\npub trait B {\n fn m(&self) -> u8;\n}\n";
    let owner = "pub struct S;\nimpl A for S {\n fn m(&self) -> u8 { 2 }\n}\nimpl B for S {\n fn m(&self) -> u8 { 3 }\n}\n";
    let caller = "use crate::traits::{A, B};\nuse crate::owner::S;\nfn f(s: S) { s.m(); }\n";
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/traits.rs", traits);
    ctx.add_file("src/owner.rs", owner);
    ctx.add_file("src/caller.rs", caller);
    let mut a = node("trait-a", NodeKind::Trait, "A", "A", "src/traits.rs", Language::Rust, 1);
    a.end_line = 3;
    ctx.add_node(a);
    let mut b = node("trait-b", NodeKind::Trait, "B", "B", "src/traits.rs", Language::Rust, 4);
    b.end_line = 6;
    ctx.add_node(b);
    let mut default = node("default-m", NodeKind::Method, "m", "A::m", "src/traits.rs", Language::Rust, 2);
    default.end_line = 2;
    ctx.add_node(default);
    ctx.add_node(node("type-s", NodeKind::Struct, "S", "S", "src/owner.rs", Language::Rust, 1));
    ctx.add_node(node("impl-a-m", NodeKind::Method, "m", "S::m", "src/owner.rs", Language::Rust, 3));
    ctx.add_node(node("impl-b-m", NodeKind::Method, "m", "S::m", "src/owner.rs", Language::Rust, 6));
    let r = source_ref(caller, "s.m()", "m", "f", "src/caller.rs", ReferenceKind::Edge(EdgeKind::Calls));
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let read = RustTypeRead {
        kind: RustTypeKind::Named { name: "S".into(), path: vec![], args: String::new() },
        wrappers: vec![],
        by_ref: false,
        written: RustWrittenType { text: "S".into(), file: "src/caller.rs".into(), ..Default::default() },
    };
    assert!(matches!(rust_named_type_call(&read, "m", &r, cx, 0), Some(None)));
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_ambiguous_trait_impls_do_not_fall_back_to_default_method() {
        let traits = "pub trait A { fn m(&self) -> u8 { 1 } }\npub trait B { fn m(&self) -> u8; }\n";
        let owner = "pub struct S;\nimpl crate::traits::A for S {\n fn m(&self) -> u8 { 2 }\n}\nimpl crate::traits::B for S {\n fn m(&self) -> u8 { 3 }\n}\n";
        let caller = "use crate::traits::{A, B};\nuse crate::owner::S;\nfn f(s: S) { s.m(); }\n";
        let ctx = rust_project(&[("src/traits.rs", traits), ("src/owner.rs", owner), ("src/caller.rs", caller)]);
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let from = declared(&ctx, "src/caller.rs", "f");
        let r = source_ref(caller, "s.m()", "m", &from.id, "src/caller.rs", ReferenceKind::Edge(EdgeKind::Calls));
        let read = rust_read_type(&RustWrittenType { text: "S".into(), file: "src/caller.rs".into(), ..Default::default() }, &r, cx);
        // The premise: trait A's default `m` is reachable for `S`, so a fallback would have a target to bind.
        use ::resolve_base::context::ResolutionContext;
        let default = crate::rust::calls::rust_provided_method(Some("S"), &["src/owner.rs".into()], &[], "m", &r, cx)
            .flatten()
            .expect("the fixture has a reachable default method");
        let target = ctx.get_nodes_by_name("m").into_iter().find(|n| n.id == default.target_node_id).expect("a node");
        assert_eq!(target.file_path, "src/traits.rs");
        assert!(target.qualified_name.ends_with("A::m"), "{}", target.qualified_name);
        assert!(matches!(rust_named_type_call(&read, "m", &r, cx, 0), Some(None)), "ambiguous impls are an authoritative absence");
    }
}
