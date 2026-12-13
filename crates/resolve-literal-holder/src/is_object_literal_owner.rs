//! `is_object_literal_owner`: whether a node holds an object literal (fork name-matcher.ts:15667).

use resolve_call_syntax::is_js_family;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether `n` holds an object literal its members can belong to (fork `isObjectLiteralOwner`,
/// name-matcher.ts:15667-15669): a JS-family constant or variable whose signature starts `=`, optional whitespace,
/// then `{`.
pub fn is_object_literal_owner(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Constant | NodeKind::Variable)
        && is_js_family(n.language)
        && n
            .signature
            .as_deref()
            .and_then(|s| s.strip_prefix('='))
            .is_some_and(|rest| rest.trim_start().starts_with('{'))
}
