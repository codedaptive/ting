// codechi:test rit
//! Sibling unit tests of `match_rust_self_field_call`: `self.field.method()` is typed from the struct's declared field, never
//! from a guess by method name. The generic-self contracts put a generic field's bound through the impl header, however the
//! header is written: a renamed impl parameter with a where clause, and a trailing space inside the self type's brackets.
//! Each reaches the trait's declaration of `get`. A nested `Box<U>` self argument is not an impl parameter, so the fork maps
//! no bound for it and the field stays unread (no answer): see the test that says so.

use super::match_rust_self_field_call::match_rust_self_field_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SINK: &str = "pub struct Sink;\nimpl Sink {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\npub struct Holder {\n    pub inner: Sink,\n}\nimpl Holder {\n    pub fn run(&self) -> u8 {\n        self.inner.get()\n    }\n}\n";

/// Line 2 of `src/lib.rs` in each generic fixture is `Get`'s declaration of `get`.
fn trait_get(ctx: &MemoryContext) -> ::shared::Node {
    ctx.get_nodes_in_file("src/lib.rs")
        .into_iter()
        .find(|n| n.name == "get" && n.start_line == 2)
        .expect("Get's declaration")
}

fn answer(src: &str, ctx: &MemoryContext, method: &str, from: &str) -> Option<ResolvedRef> {
    let memo = RustMemo::default();
    let cx = RustCx { ctx, memo: &memo };
    let r = source_ref(
        src,
        "self.inner.get()",
        method,
        from,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    match_rust_self_field_call("inner", method, &r, cx)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_field_of_a_declared_struct_is_typed_from_its_declaration() {
    let ctx = rust_project(&[("src/lib.rs", SINK)]);
    let get = declared(&ctx, "src/lib.rs", "get");
    let run = declared(&ctx, "src/lib.rs", "run");
    let found = answer(SINK, &ctx, "get", &run.id).expect("Sink::get");
    assert_eq!(found.target_node_id, get.id);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_field_the_struct_does_not_declare_gives_no_answer() {
    let ctx = rust_project(&[("src/lib.rs", SINK)]);
    let run = declared(&ctx, "src/lib.rs", "run");
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        SINK,
        "self.inner.get()",
        "get",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(match_rust_self_field_call("missing", "get", &r, cx).is_none());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_field_that_is_not_a_plain_name_gives_no_answer() {
    let ctx = rust_project(&[("src/lib.rs", SINK)]);
    let run = declared(&ctx, "src/lib.rs", "run");
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        SINK,
        "self.inner.get()",
        "get",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(match_rust_self_field_call("inner.x", "get", &r, cx).is_none());
}

/// Enhanced contract (renamed impl parameter with a where bound): the struct's `T` is the impl's `U`, which is bounded `Get`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_generic_self_field_with_a_renamed_parameter_and_a_where_bound_reaches_the_bound() {
    let src = "pub trait Get {\n    fn get(&self) -> u8;\n}\npub struct Holder<T> {\n    pub inner: T,\n}\nimpl<U> Holder<U> where U: Get {\n    pub fn read(&self) -> u8 {\n        self.inner.get()\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let read = declared(&ctx, "src/lib.rs", "read");
    let found = answer(src, &ctx, "get", &read.id).expect("Get::get");
    assert_eq!(found.target_node_id, trait_get(&ctx).id);
}

/// Enhanced contract (trailing whitespace): `Holder< U >` with spaces inside its brackets is the same self type.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_generic_self_field_under_trailing_whitespace_in_the_self_type_reaches_the_bound() {
    let src = "pub trait Get {\n    fn get(&self) -> u8;\n}\npub struct Holder<T> {\n    pub inner: T,\n}\nimpl<U: Get> Holder< U > {\n    pub fn read(&self) -> u8 {\n        self.inner.get()\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let read = declared(&ctx, "src/lib.rs", "read");
    let found = answer(src, &ctx, "get", &read.id).expect("Get::get");
    assert_eq!(found.target_node_id, trait_get(&ctx).id);
}

/// Fork actual (no answer). `impl<U: Get> Holder<Box<U>>` writes `Box<U>` as the struct's argument for `T`. The fork's
/// `rustSelfParamBounds` (name-matcher.ts 11120–11154) maps a bound only for an impl argument that is one of the impl's own
/// parameters (`own.has(arg)`, 11140-11146); `Box<U>` is not, so no bound is mapped. The field then falls back to
/// `rustFieldTypeName` (26429–26445), which rejects a bare single-letter parameter (26444 `/^[A-Z]$/`): the field `T` is
/// unread, so `self.inner.get()` gets no answer. Tessera's `rust_field_value` delegates to `rust_self_param_bounds`,
/// which reads only an impl parameter's own bounds, so `T` stays unread. No nested substitution is performed.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_generic_self_field_under_a_nested_box_self_argument_is_unread_so_no_answer() {
    let src = "pub trait Get {\n    fn get(&self) -> u8;\n}\npub struct Holder<T> {\n    pub inner: T,\n}\nimpl<U: Get> Holder<Box<U>> {\n    pub fn read(&self) -> u8 {\n        self.inner.get()\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let read = declared(&ctx, "src/lib.rs", "read");
    assert!(answer(src, &ctx, "get", &read.id).is_none());
}
