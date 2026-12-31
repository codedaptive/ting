// codechi:test rit
//! Associated factory chains validate their returned type, retaining the reference's identity.

use super::match_scoped_call_chain::match_scoped_call_chain;
use ::resolve_base::context::ResolutionContext;
use crate::swift::type_visibility::SwiftMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_scoped_chain_resolves_concrete_and_self_markers_at_instance_confidence() {
    let source = "struct Foo;\nimpl Foo {\n    fn new() -> Foo { Foo }\n    fn make() -> Self { Foo }\n    fn bar(&self) {}\n}\nfn caller() {}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    for factory in ["new", "make"] {
        let mut r = uref(
            "caller",
            &format!("Foo::{factory}().bar"),
            EdgeKind::Calls.into(),
            "src/lib.rs",
            Language::Rust,
            7,
        );
        r.row_id = Some(41);
        let found = match_scoped_call_chain(&r, &ctx, &SwiftMemo::default()).unwrap();
        assert_eq!(found.original, r);
        assert_eq!(
            (found.confidence, found.resolved_by),
            (0.85, ResolvedBy::InstanceMethod)
        );
        assert_eq!(
            ctx.get_node_by_id(&found.target_node_id)
                .unwrap()
                .qualified_name,
            "Foo::bar"
        );
    }
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_scoped_chain_requires_a_scoped_factory_and_a_method_on_its_returned_type() {
    let source = "struct Foo;\nimpl Foo { fn new() -> Foo { Foo } }\nstruct Other;\nimpl Other { fn bar(&self) {} }\nfn caller() {}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    for name in [
        "Foo::new().bar",
        "Foo().bar",
        "Foo::missing().bar",
        "Foo::new.bar",
    ] {
        let r = uref(
            "caller",
            name,
            EdgeKind::Calls.into(),
            "src/lib.rs",
            Language::Rust,
            5,
        );
        assert_eq!(
            match_scoped_call_chain(&r, &ctx, &SwiftMemo::default()),
            None,
            "{name}"
        );
    }
}
