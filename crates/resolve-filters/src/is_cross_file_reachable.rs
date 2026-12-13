//! `is_cross_file_reachable`: whether a reference's file can name the candidate exact-name matching chose.

use resolve_js_bindings::has_match;
use resolve_js_bindings::is_esm_family;
use resolve_js_bindings::is_sealed_module;
use resolve_js_bindings::is_unexported_module_binding;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Fork `name-matcher.ts:2135-2136`: a binding whose value is `require('<x>.json')`, data and never a callee (the
/// fork's back-reference to the opening quote written as one alternative per quote).
const JSON_REQUIRE: &str = r#"^=\s*require\s*\(\s*(?:'[^'"]+\.json'|"[^'"]+\.json")\s*\)\s*;?\s*$"#;

/// Whether `r`'s file can name `candidate` at all (fork `isCrossFileReachable`, `name-matcher.ts:2122-2142`), asked of
/// the one candidate or the ranked winner: a rejected one leaves the reference unresolved and never promotes a
/// runner-up. A `calls` reference never reaches an ESM-family constant or variable bound to a required JSON file.
/// Otherwise a candidate in the reference's own file, or outside the ESM family, is reachable; an ESM-family one is
/// not when its file is a sealed module (`is_sealed_module`) or it is a binding its module does not export
/// (`is_unexported_module_binding`). The fork's markdown rule (`:2133`) has no counterpart: no `Language` is markdown.
pub fn is_cross_file_reachable(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && is_esm_family(candidate.language)
        && matches!(candidate.kind, NodeKind::Constant | NodeKind::Variable)
        && has_match(JSON_REQUIRE, candidate.signature.as_deref().unwrap_or(""))
    {
        return false;
    }
    candidate.file_path == r.file_path
        || !is_esm_family(candidate.language)
        || (!is_sealed_module(candidate, ctx, memo) && !is_unexported_module_binding(candidate, ctx, memo))
}
