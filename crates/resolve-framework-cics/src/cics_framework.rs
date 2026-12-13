//! The CICS framework resolver (fork 4fdda779 src/resolution/frameworks/cics.ts:56-92): `cics-transid:XXXX` calls
//! resolve to the COBOL program module that declares transaction id XXXX.

use crate::cics_transid_index::cics_transid_index;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::Language;
use std::collections::HashMap;
use std::sync::Mutex;

/// The spelling the COBOL extractor gives a literal `TRANSID` option (cics.ts:22).
const TRANSID_REF_PREFIX: &str = "cics-transid:";

#[derive(Default)]
pub struct CicsFramework {
    // The transaction index, built on the first lookup and emptied by clear_caches; the fork keys it by context in a
    // WeakMap (cics.ts:32).
    pub transids: Mutex<Option<HashMap<String, String>>>,
}

impl FrameworkResolver for CicsFramework {
    fn name(&self) -> &str {
        "cics"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Cobol])
    }
    // cics.ts:61-65: any indexed COBOL program. StoreContext answers from the file languages, then reads the module
    // nodes by kind only on a project with a COBOL file.
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(ctx.has_cobol_module())
    }
    // cics.ts:72-91.
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        let tx = r.reference_name.strip_prefix(TRANSID_REF_PREFIX)?.to_uppercase();
        let mut transids = self.transids.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let target = transids.get_or_insert_with(|| cics_transid_index(ctx)).get(&tx)?;
        Some(ResolvedRef::new(r, target, 0.85, ResolvedBy::Framework))
    }
    // cics.ts:66-70: `cics-transid:XXXX` names no symbol, so it would not pass the name-exists pre-filter.
    fn claims_reference(&self, name: &str) -> bool {
        name.starts_with(TRANSID_REF_PREFIX)
    }
    fn clear_caches(&self) {
        *self.transids.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    }
}
