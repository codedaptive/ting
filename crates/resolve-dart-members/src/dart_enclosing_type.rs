//! `dart_enclosing_type`: the innermost Dart type a reference sits in.

use resolve_dart_scope::DART_TYPE_KINDS;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The innermost Dart class, mixin, enum or extension whose lines hold `r`'s line: of those, the one starting last,
/// the later in file order of two starting on one line (fork `dartEnclosingType`, `name-matcher.ts:5874-5880`).
pub fn dart_enclosing_type(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut own: Option<Node> = None;
    for n in ctx.get_nodes_in_file(&r.file_path) {
        let holds = DART_TYPE_KINDS.contains(&n.kind) && n.start_line <= r.line && n.end_line >= r.line;
        if holds && own.as_ref().is_none_or(|o| n.start_line >= o.start_line) {
            own = Some(n);
        }
    }
    own
}
