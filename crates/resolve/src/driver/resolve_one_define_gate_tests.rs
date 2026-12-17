// codechi:test rit
//! `resolve_one`: a `calls` answer naming a `#define` is dropped by the gate, whatever the caller's language.
//!
//! The caller is Objective-C: exact-name matching's C/C++ macro rule (fork `name-matcher.ts:14544-14545,14608`) does
//! not apply to it, so the name match answers the constant and only the `#define` gate can drop it.

use crate::driver::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// An Objective-C `edge` reference `FOO(x)` in `caller.m`, with one constant `FOO` in an Objective-C header whose
/// signature is `signature`.
fn resolve(edge: EdgeKind, signature: &str) -> Option<String> {
    let mut constant = node("constant", NodeKind::Constant, "FOO", "FOO", "defs.h", Language::Objc, 1);
    constant.signature = Some(signature.into());
    let mut ctx = context_of(vec![constant]);
    ctx.add_file("caller.m", "FOO(x)");
    let mut r = uref("caller", "FOO", edge.into(), "caller.m", Language::Objc, 1);
    r.column = 0;
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|m| m.target_node_id)
}

/// Fork index.ts:4378-4382: a call cannot resolve to a define constant.
#[test]
fn call_to_define_constant_is_dropped() {
    assert_eq!(resolve(EdgeKind::Calls, "#define FOO(x) x"), None);
}

/// Fork index.ts:4380-4382: the same call to a constant that is not a define resolves, so the drop above is the gate's.
#[test]
fn call_to_non_define_constant_is_kept() {
    assert_eq!(resolve(EdgeKind::Calls, "static const int FOO = 1").as_deref(), Some("constant"));
}

/// Fork index.ts:4380-4382: a value reference to a define remains valid.
#[test]
fn reference_to_define_constant_is_kept() {
    assert_eq!(resolve(EdgeKind::References, "#define FOO(x) x").as_deref(), Some("constant"));
}
