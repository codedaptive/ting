// codechi:test rit
use std::cell::Cell;

use super::{test_support::reference, FrameworkResolver};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustMemo;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

#[derive(Default)]
struct Minimal {
    detections: Cell<usize>,
}

impl FrameworkResolver for Minimal {
    fn name(&self) -> &str {
        "minimal"
    }

    fn detect(&self, _ctx: &dyn ResolutionContext) -> Result<bool, String> {
        self.detections.set(self.detections.get() + 1);
        Ok(true)
    }

    fn resolve(
        &self,
        _r: &UnresolvedRef,
        _ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        None
    }
}

#[test]
fn omitted_language_lists_are_absent_not_empty() {
    let framework = Minimal::default();
    assert_eq!(framework.languages(), None);
    assert_eq!(framework.resolve_languages(), None);
}

#[test]
fn defaults_neither_claim_nor_own_a_reference() {
    let framework = Minimal::default();
    let ctx = MemoryContext::default();
    let r = reference("Type@handler");
    assert!(!framework.claims_reference(&r.reference_name));
    assert!(!framework.owns_reference(&r, &ctx));
}

#[test]
fn default_extraction_returns_no_nodes_or_references() {
    let extracted = Minimal::default().extract("routes.swift", "app.get(\"x\", use: handler)");
    assert!(extracted.nodes.is_empty());
    assert!(extracted.references.is_empty());
}

#[test]
fn default_cache_clear_does_not_change_implementor_state() {
    let framework = Minimal::default();
    assert_eq!(framework.detect(&MemoryContext::default()), Ok(true));
    framework.clear_caches();
    assert_eq!(framework.detections.get(), 1);
}
