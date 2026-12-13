//! `match_cfml_component`: a CFML component path, or a call on a construction, names its component or method.

use crate::cfml_component_path::resolve_cfml_component_path;
use crate::match_cfml_constructed_call::match_cfml_constructed_call;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// A CFML or CFScript component reference (fork index.ts:1786-1803): `None` when `r` is not one, so the later steps
/// run; `Some(answer)` when it is, the answer standing with no fall-through, since the whole path string could only
/// mis-match further on.
///
/// An `extends` or `implements` name with a `.` or a `/`, and an `instantiates` name with a `.`
/// (`createObject("component", "a.b.Batch")`), is the component its path names (`resolve_cfml_component_path`). A
/// call on a construction, encoded `a.b.Batch().init`, is that component's method or nothing
/// (`match_cfml_constructed_call`).
pub fn match_cfml_component(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
    if !matches!(r.language, Language::Cfml | Language::Cfscript) {
        return None;
    }
    let name = &r.reference_name;
    match r.reference_kind {
        ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements) if name.contains(['.', '/']) => {
            Some(resolve_cfml_component_path(r, ctx))
        }
        ReferenceKind::Edge(EdgeKind::Instantiates) if name.contains('.') => Some(resolve_cfml_component_path(r, ctx)),
        ReferenceKind::Edge(EdgeKind::Calls) => match_cfml_constructed_call(r, ctx),
        _ => None,
    }
}
