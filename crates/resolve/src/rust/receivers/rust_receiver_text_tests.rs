// codechi:test rit
//! Sibling unit tests of `rust_receiver_text`: the receiver text of a call is the source text before the referenced method,
//! read at the reference's own position. A chain whose root is an untyped lowercase name has no receiver text, and so does a
//! chain whose method is not the referenced one. A parenthesized receiver is read only when it holds a field chain or a struct literal: a range,
//! a tuple or a bare local in parentheses has none.

use super::rust_receiver_text::rust_receiver_text;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Sink;\npub struct Holder {\n    pub inner: Sink,\n}\nimpl Holder {\n    pub fn run(&self) {\n        self.inner.get();\n        self.inner.other();\n    }\n}\nfn f(x: Sink) {\n    x.get();\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_chain_receiver_is_the_text_before_the_referenced_method() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let run = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        SRC,
        "self.inner.get()",
        "get",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(rust_receiver_text(&r, cx).as_deref(), Some("self.inner"));
}

/// Enhanced control (untyped root): `x` is a lowercase name whose type the chain does not write, so there is no receiver.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_untyped_lowercase_root_has_no_receiver_text() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let f = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "x.get()",
        "get",
        &f.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(rust_receiver_text(&r, cx), None);
}

/// Enhanced control (other method): the chain's method is `other`, not the referenced `get`, so no receiver text is read.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_chain_whose_method_is_not_the_referenced_one_has_no_receiver_text() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let run = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        SRC,
        "self.inner.other()",
        "get",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(rust_receiver_text(&r, cx), None);
}

mod integration {
    use super::*;

    const PAREN_SRC: &str = "fn f(m: i32, a: i32, b: i32, c: i32, d: i32, x: Vec<i32>) {\n    (1..=12).contains(&m);\n    (a,\n     b).cmp(&(c, d));\n    (x).len();\n    (self.inner).get(k);\n    (&self.inner).get(k);\n    (Foo { x: 1 }).get();\n}\n";

    fn receiver(call: &str, method: &str) -> Option<String> {
        let ctx = rust_project(&[("src/lib.rs", PAREN_SRC)]);
        let memo = RustMemo::default();
        let r = source_ref(
            PAREN_SRC,
            call,
            method,
            "f",
            "src/lib.rs",
            ReferenceKind::Edge(EdgeKind::Calls),
        );
        rust_receiver_text(&r, RustCx { ctx: &ctx, memo: &memo })
    }

    // Fork rustFieldChainAt, name-matcher.ts:29720-29731.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_paren_receiver_range_is_unread() {
        assert_eq!(receiver("(1..=12).contains(&m)", "contains"), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_paren_receiver_multiline_tuple_is_unread() {
        assert_eq!(receiver("(a,\n     b).cmp(&(c, d))", "cmp"), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_paren_receiver_bare_local_is_unread() {
        assert_eq!(receiver("(x).len()", "len"), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_paren_receiver_field_chain_is_retained() {
        assert_eq!(receiver("(self.inner).get(k)", "get").as_deref(), Some("(self.inner)"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_paren_receiver_borrowed_field_chain_is_retained() {
        assert_eq!(receiver("(&self.inner).get(k)", "get").as_deref(), Some("(&self.inner)"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_paren_receiver_struct_literal_is_retained() {
        assert_eq!(receiver("(Foo { x: 1 }).get()", "get").as_deref(), Some("(Foo { x: 1 })"));
    }

    const RANGE_SRC: &str = "pub struct Ledger;\nimpl Ledger {\n    pub fn contains(&self, x: &u8) -> bool { true }\n}\nfn f(m: u8) -> bool {\n    (1..=12).contains(&m)\n}\n";

    fn range_ref(ctx: &::resolve_base::context::MemoryContext) -> ::resolve_base::types::UnresolvedRef {
        let from = declared(ctx, "src/lib.rs", "f");
        source_ref(
            RANGE_SRC,
            "(1..=12).contains(&m)",
            "contains",
            &from.id,
            "src/lib.rs",
            ReferenceKind::Edge(EdgeKind::Calls),
        )
    }

    // Fork name-matcher.ts:29720-29731 and 14763-14772.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_range_call_is_not_decided_by_written_receiver() {
        let ctx = rust_project(&[("src/lib.rs", RANGE_SRC)]);
        let memo = RustMemo::default();
        let result = super::super::match_rust_written_receiver_call::match_rust_written_receiver_call(
            &range_ref(&ctx),
            RustCx { ctx: &ctx, memo: &memo },
        );
        assert!(matches!(result, crate::rust::types::RustCallResult::NotApplicable), "{result:?}");
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_range_call_falls_back_to_project_contains_by_exact_name() {
        let ctx = rust_project(&[("src/lib.rs", RANGE_SRC)]);
        let target = declared(&ctx, "src/lib.rs", "contains");
        let answer = crate::name_match::match_reference(
            &range_ref(&ctx),
            &ctx,
            &crate::swift::type_visibility::SwiftMemo::default(),
            &RustMemo::default(),
            &crate::name_match::ExactNameMemo::default(),
            &crate::driver::go::GoMemo::default(),
            &::resolve_base::import_resolver::JsImportResolver::new(),
        );
        assert_eq!(
            answer.map(|found| (found.target_node_id, found.resolved_by)),
            Some((target.id, ::resolve_base::types::ResolvedBy::ExactMatch)),
        );
    }

    #[test]
    #[ignore = "fork bug, fix after parity: a std range's contains is not a project method"]
    fn zit_range_contains_should_not_bind_to_project_method_after_parity() {
        let ctx = rust_project(&[("src/lib.rs", RANGE_SRC)]);
        let answer = crate::name_match::match_reference(
            &range_ref(&ctx),
            &ctx,
            &crate::swift::type_visibility::SwiftMemo::default(),
            &RustMemo::default(),
            &crate::name_match::ExactNameMemo::default(),
            &crate::driver::go::GoMemo::default(),
            &::resolve_base::import_resolver::JsImportResolver::new(),
        );
        assert!(answer.is_none(), "unexpected project answer: {answer:?}");
    }
}
