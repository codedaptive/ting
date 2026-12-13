//! The mixed Swift/Objective-C framework's extension points and reverse-map cache.

use std::{collections::BTreeMap, sync::Mutex};

use crate::detect_swift_objc::detect_swift_objc;
use crate::resolve_swift_objc::resolve_swift_objc;
use ::resolve_base_model::context::ResolutionContext;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::Node;

#[derive(Default)]
pub struct SwiftObjcFramework {
    // One ordered method snapshot and map pair, emptied by clear_caches; the fork keeps one entry per context, with the
    // same answers.
    pub objc_cache: Mutex<(Vec<Node>, BTreeMap<String, Vec<Node>>)>,
}

impl FrameworkResolver for SwiftObjcFramework {
    fn name(&self) -> &str {
        "swift-objc-bridge"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Swift, Language::Objc])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_swift_objc(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_swift_objc(r, ctx, self)
    }
    fn claims_reference(&self, name: &str) -> bool {
        name.contains(':')
    }
    // Reset this port's snapshot and map; the fork caches by context in a WeakMap.
    fn clear_caches(&self) {
        *self
            .objc_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Default::default();
    }
}
