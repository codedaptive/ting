// codechi:test rit
//! `via_import`: the import strategy's answer through the language gate, a Rust path's item first.

use std::cell::Cell;

use super::ReferenceResolver;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::driver::ImportStrategy;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

struct Fixed {
    calls: Cell<usize>,
}

impl ImportStrategy for Fixed {
    fn resolve_via_import(&self, r: &UnresolvedRef, _: &dyn ResolutionContext) -> Option<ResolvedRef> {
        self.calls.set(self.calls.get() + 1);
        Some(ResolvedRef::new(r, "strategy_target", 0.75, ResolvedBy::Import))
    }

    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        true
    }
}

#[test]
fn zut_non_path_uses_strategy_answer() {
    let ctx = context_of(vec![node(
        "strategy_target", NodeKind::Function, "target", "target", "src/target.ts", Language::Typescript, 1,
    )]);
    let r = uref("caller", "alias", EdgeKind::Calls.into(), "src/main.ts", Language::Typescript, 1);
    let strategy = Fixed { calls: Cell::new(0) };
    let result = ReferenceResolver::new(&ctx).with_imports(&strategy).via_import(&r).unwrap();
    assert_eq!((result.target_node_id.as_str(), result.confidence, result.resolved_by), ("strategy_target", 0.75, ResolvedBy::Import));
    assert_eq!(strategy.calls.get(), 1);
}

#[test]
fn zut_non_path_without_strategy_is_none() {
    let ctx = context_of(vec![]);
    let r = uref("caller", "alias", EdgeKind::Calls.into(), "src/main.ts", Language::Typescript, 1);
    assert!(ReferenceResolver::new(&ctx).via_import(&r).is_none());
}

#[test]
fn zut_strategy_target_across_code_boundary_is_rejected() {
    let ctx = context_of(vec![node(
        "strategy_target", NodeKind::Function, "target", "target", "src/target.py", Language::Python, 1,
    )]);
    let r = uref("caller", "alias", EdgeKind::Calls.into(), "src/main.ts", Language::Typescript, 1);
    let strategy = Fixed { calls: Cell::new(0) };
    assert!(ReferenceResolver::new(&ctx).with_imports(&strategy).via_import(&r).is_none());
    assert_eq!(strategy.calls.get(), 1);
}

mod integration {
    use super::*;

    #[test]
    fn zit_rust_path_precedes_strategy() {
        let mut ctx = context_of(vec![node(
            "rust_target", NodeKind::Function, "target", "target", "src/lib.rs", Language::Rust, 1,
        )]);
        ctx.add_file("src/lib.rs", "pub fn target() {}\nfn caller() { crate::target(); }\n");
        let r = uref("caller", "crate::target", EdgeKind::Calls.into(), "src/lib.rs", Language::Rust, 2);
        let strategy = Fixed { calls: Cell::new(0) };
        let result = ReferenceResolver::new(&ctx).with_imports(&strategy).via_import(&r).unwrap();
        assert_eq!((result.target_node_id.as_str(), result.confidence, result.resolved_by), ("rust_target", 0.9, ResolvedBy::Import));
        assert_eq!(strategy.calls.get(), 0);
    }
}
