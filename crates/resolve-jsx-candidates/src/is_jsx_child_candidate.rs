//! `is_jsx_child_candidate`: the fork's `isJsxChildCandidate` (4fdda779 callback-synthesizer.ts:2047-2057).

use crate::is_js_family::is_js_family;
use crate::is_jsx_child_kind::is_jsx_child_kind;
use ::shared_model::{Node, NodeKind};

/// Whether a JSX tag can render `node`: a TypeScript, JavaScript, TSX or JSX component, function or class whose name
/// opens with an ASCII capital (the fork's `/^[A-Z]/`), or any such component, which a default import names under a
/// name of its own. A tag in a file a sync never touched may name one the sync adds, so adding one redraws the JSX
/// edges.
pub fn is_jsx_child_candidate(node: &Node) -> bool {
    is_jsx_child_kind(node.kind)
        && is_js_family(node.language)
        && (node.kind == NodeKind::Component || node.name.as_bytes().first().is_some_and(u8::is_ascii_uppercase))
}
