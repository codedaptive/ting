//! `SwiftCallSite`: what a bare Swift call's site lets a by-name candidate be.

use crate::swift_call::SwiftCall;
use resolve_base_model::types::UnresolvedRef;
use crate::is_swift_call_target::is_swift_call_target;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use crate::nearest_swift_members::nearest_swift_members;
use crate::swift_call_kind::SwiftCallKind;
use std::sync::OnceLock;
use regex::Regex;
use crate::read_swift_call::read_swift_call;
use crate::swift_hierarchy_at::swift_hierarchy_at;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// A bare Swift call's site, read once for every candidate of its name (the Swift filter and ranking of the fork's
/// `matchByExactName`). Built by `SwiftCallSite::read`; asked with `admits`, then `nearest`.
pub struct SwiftCallSite<'r> {
    pub(crate) r: &'r UnresolvedRef,
    pub(crate) call: Option<SwiftCall>,
    pub(crate) hierarchy: Vec<(String, usize)>,
}

impl SwiftCallSite<'_> {
    /// Whether the call as written can mean `n` (`is_swift_call_target`); no site admits everything.
    pub fn admits(&self, n: &Node, ctx: &dyn ResolutionContext) -> bool {
        self.call
            .as_ref()
            .is_none_or(|call| is_swift_call_target(n, call, &self.hierarchy, self.r, ctx))
    }
}

impl SwiftCallSite<'_> {
    /// The candidates left to rank: for a call with no receiver or through `self.` / `super.`, the nearest members
    /// (`nearest_swift_members`); otherwise all of them.
    pub fn nearest(&self, candidates: Vec<Node>) -> Vec<Node> {
        match &self.call {
            Some(call) if call.kind != SwiftCallKind::Chained => {
                nearest_swift_members(candidates, &self.hierarchy)
            }
            _ => candidates,
        }
    }
}

impl<'r> SwiftCallSite<'r> {
    /// Reads a Swift `calls` reference to a plain identifier: how it is written (`read_swift_call`) and the types around
    /// it (`swift_hierarchy_at`). Any other reference reads as no site, which admits everything.
    pub fn read(r: &'r UnresolvedRef, ctx: &dyn ResolutionContext) -> Self {
        static IDENT: OnceLock<Regex> = OnceLock::new();
        let ident = IDENT.get_or_init(|| {
            Regex::new(r"^[A-Za-z_]\w*$").expect("the identifier pattern is a valid regex")
        });
        let applies = r.language == Language::Swift
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
            && ident.is_match(&r.reference_name);
        let call = if applies {
            read_swift_call(r, ctx)
        } else {
            None
        };
        let hierarchy = if call.is_some() {
            swift_hierarchy_at(r, ctx)
        } else {
            Vec::new()
        };
        SwiftCallSite { r, call, hierarchy }
    }
}
