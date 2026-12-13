//! `vb_types_around`: the VB.NET types a line is written inside.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

use crate::vb_type_kinds::VB_TYPE_KINDS;

/// The VB.NET class, structure and interface nodes of `file` whose lines enclose `line`, innermost first: by start
/// line, latest first, nodes starting on one line in file order (fork `typesAround`, vbnet-receivers.ts:420-435).
pub fn vb_types_around(file: &str, line: u32, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let mut types: Vec<Node> = ctx
        .get_nodes_in_file(file)
        .into_iter()
        .filter(|n| n.language == Language::Vbnet && VB_TYPE_KINDS.contains(&n.kind))
        .filter(|n| n.start_line <= line && n.end_line >= line)
        .collect();
    types.sort_by(|a, b| b.start_line.cmp(&a.start_line));
    types
}
