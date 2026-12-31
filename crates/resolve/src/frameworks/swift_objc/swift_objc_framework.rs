//! The mixed Swift/Objective-C framework's extension points and reverse-map cache.

use std::{collections::BTreeMap, sync::Mutex};

use super::{detect_swift_objc::detect_swift_objc, resolve_swift_objc::resolve_swift_objc};
use ::resolve_base::context::ResolutionContext;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

#[derive(Default)]
pub(crate) struct SwiftObjcFramework {
    pub(super) objc_cache: Mutex<(Vec<Node>, BTreeMap<String, Vec<Node>>)>,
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
    fn clear_caches(&self) {
        *self
            .objc_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Default::default();
    }
}
