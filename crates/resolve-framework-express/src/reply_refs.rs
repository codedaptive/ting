//! The replies an inline handler makes, such as `res.status(404).json({...})` (fork 4fdda779
//! src/resolution/frameworks/express.ts:85-111).

use resolve_framework_syntax::line_at;
use resolve_framework_syntax::utf16_width;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Node, ReferenceKind};
use regex::Regex;
use std::ops::Range;
use std::sync::LazyLock;

// express.ts:92: a reply object, any chained calls with flat arguments, then the method called last. `\b` and `\w`
// are ASCII, as in JavaScript.
static REPLY_CALL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)(res|response|reply|rep|ctx)\s*\.\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\([^()]*\)\s*\.\s*)*([A-Za-z_$][A-Za-z0-9_$]*)\s*\(",
    )
    .ok()
});

/// One `Calls` reference from `route` per reply call in `safe[body]`, named `receiver.method` with the last method
/// of the chain (`res.json`), at the call's own line and UTF-16 column. The handler's plain calls skip these names
/// as framework noise; for the endpoint's contract they are the point. `safe` is `content` with comments blanked,
/// byte for byte; columns are measured on `content`.
pub(crate) fn reply_refs(content: &str, safe: &str, body: Range<usize>, route: &Node) -> Vec<UnresolvedRef> {
    let (Some(reply), Some(text)) = (REPLY_CALL.as_ref(), safe.get(body.clone())) else {
        return Vec::new();
    };
    reply
        .captures_iter(text)
        .filter_map(|caps| {
            let at = body.start + caps.get(0)?.start();
            let line_start = safe[..at].rfind('\n').map_or(0, |newline| newline + 1);
            Some(UnresolvedRef {
                from_node_id: route.id.clone(),
                reference_name: format!("{}.{}", caps.get(1)?.as_str(), caps.get(2)?.as_str()),
                reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
                line: line_at(safe, at),
                column: utf16_width(content, line_start..at),
                file_path: route.file_path.clone(),
                language: route.language,
                candidates: None,
                row_id: None,
                name_tail: None,
            })
        })
        .collect()
}
