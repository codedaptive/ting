// codechi:test rit
//! The late fallback's only provenance is a validated Rust scoped factory chain.

use super::match_rust_scoped_fallback::match_rust_scoped_fallback;
use ::resolve_base::context::ResolutionContext;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::test_support::node;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

const SOURCE: &str =
    "pub struct Foo;\nimpl Foo {\n    pub fn new() -> Self { Foo }\n    fn bar(&self) {}\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_scoped_fallback_returns_only_the_validated_method_and_original_reference() {
    let ctx = rust_project(&[("src/a.rs", SOURCE)]);
    let mut r = uref(
        "caller",
        "Foo::new().bar",
        EdgeKind::Calls.into(),
        "src/b.rs",
        Language::Rust,
        3,
    );
    r.row_id = Some(71);
    let found = match_rust_scoped_fallback(&r, &ctx, &SwiftMemo::default()).unwrap();
    assert_eq!(
        ctx.get_node_by_id(&found.target_node_id)
            .unwrap()
            .qualified_name,
        "Foo::bar"
    );
    assert_eq!(
        (found.confidence, found.resolved_by),
        (0.85, ResolvedBy::InstanceMethod)
    );
    assert_eq!(found.original, r);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_scoped_fallback_never_uses_a_qualified_name_decoy() {
    let mut ctx = rust_project(&[("src/a.rs", SOURCE)]);
    ctx.add_node(node(
        "decoy",
        NodeKind::Method,
        "bar",
        "Nope::make().bar",
        "src/a.rs",
        Language::Rust,
        8,
    ));
    let r = uref(
        "caller",
        "Nope::make().bar",
        EdgeKind::Calls.into(),
        "src/b.rs",
        Language::Rust,
        3,
    );
    assert_eq!(
        match_rust_scoped_fallback(&r, &ctx, &SwiftMemo::default()),
        None
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_scoped_fallback_independently_requires_rust_and_calls() {
    let ctx = rust_project(&[("src/a.rs", SOURCE)]);
    for (language, kind) in [
        (Language::Swift, EdgeKind::Calls.into()),
        (Language::Rust, EdgeKind::References.into()),
        (Language::Rust, ReferenceKind::FunctionRef),
    ] {
        let r = uref("caller", "Foo::new().bar", kind, "src/b.rs", language, 3);
        assert_eq!(
            match_rust_scoped_fallback(&r, &ctx, &SwiftMemo::default()),
            None
        );
    }
    for name in ["Foo::bar", "Foo().bar", "thing.bar", "Foo::new().missing"] {
        let r = uref(
            "caller",
            name,
            EdgeKind::Calls.into(),
            "src/b.rs",
            Language::Rust,
            3,
        );
        assert_eq!(
            match_rust_scoped_fallback(&r, &ctx, &SwiftMemo::default()),
            None,
            "{name}"
        );
    }
}
