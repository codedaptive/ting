//! getSignature, fork 4fdda779 languages/dart.ts:667-688.

use super::constructors::is_dart_bodiless_ctor;
use super::members::dart_inner_signature;
use crate::syntax::named_child_of_kind;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use crate::syntax::is_js_whitespace;

/// The return type as written, a space, then the parameter list as written; None when the signature has
/// neither. A bodiless constructor has no return type: the type a redirecting factory names is its target.
pub(super) fn dart_signature(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let sig = dart_inner_signature(node);
    let params = named_child_of_kind(sig, "formal_parameter_list");
    let returns = if is_dart_bodiless_ctor(sig.kind()) {
        None
    } else {
        sig.named_children(&mut sig.walk())
            .find(|c| matches!(c.kind(), "type_identifier" | "void_type"))
    };
    if params.is_none() && returns.is_none() {
        return None;
    }
    let mut written = String::new();
    if let Some(returns) = returns {
        written.push_str(source.node_text(returns));
        written.push(' ');
    }
    if let Some(params) = params {
        written.push_str(source.node_text(params));
    }
    Some(written.trim_matches(is_js_whitespace).to_string()).filter(|s| !s.is_empty())
}
