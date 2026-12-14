//! cobol.ts:371-422 `walkProcedureChildren`: sections and paragraphs from a flat PROCEDURE DIVISION.

use super::{collect_refs, current_scope, header_name};
use extract_base_context::{ExtractorContext, NodeExtra};
use extract_base_positions::WalkSource;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// The grammar gives headers and statements as siblings, so extents are rebuilt from header positions: a section
/// (`function`, signature `SECTION`) runs to the line before the next section header, a paragraph (`function`) to
/// the line before the next header of either kind, the last of each to `division_end_line`. A section is the
/// scope of what follows it until the next section; a paragraph is not a scope, but the statements after it are
/// its references (`collect_refs`). Statements before any header refer from the current scope.
pub(crate) fn walk_procedure_children(children: &[Node], division_end_line: u32, ctx: &mut ExtractorContext) {
    let source = ctx.walk_source();
    let mut current = current_scope(ctx);
    let mut section_open = false;
    for (i, &child) in children.iter().enumerate() {
        match child.kind() {
            "section_header" => {
                if section_open {
                    ctx.pop_scope();
                    section_open = false;
                }
                let end = region_end(children, i, true, division_end_line, &source);
                if let Some(id) = create_function(ctx, header_name(child, source), child, end, Some("SECTION")) {
                    ctx.push_scope(id.clone());
                    section_open = true;
                    current = id;
                }
            }
            "paragraph_header" => {
                let end = region_end(children, i, false, division_end_line, &source);
                if let Some(id) = create_function(ctx, header_name(child, source), child, end, None) {
                    current = id;
                }
            }
            _ => collect_refs(child, &current, ctx),
        }
    }
    if section_open {
        ctx.pop_scope();
    }
}

/// The one-based last line of the region `children[i]` opens: the zero-based row of the next closing header is
/// the one-based line before it, but never before the header's own line.
fn region_end(children: &[Node], i: usize, sections_only: bool, division_end_line: u32, source: &WalkSource<'_>) -> u32 {
    let closes = |c: &&Node| c.kind() == "section_header" || (!sections_only && c.kind() == "paragraph_header");
    children[i + 1..].iter().find(closes).map_or(division_end_line, |next| {
        let row = u32::try_from(source.start_position(*next).row).unwrap_or(u32::MAX);
        let own_line = u32::try_from(source.start_position(children[i]).row + 1).unwrap_or(u32::MAX);
        row.max(own_line)
    })
}

/// A `function` for a header, ending on `end`; its ID.
fn create_function(
    ctx: &mut ExtractorContext,
    name: &str,
    header: Node,
    end: u32,
    signature: Option<&str>,
) -> Option<String> {
    let extra = NodeExtra {
        signature: signature.map(str::to_owned),
        ..NodeExtra::default()
    };
    let index = ctx.create_node(NodeKind::Function, name, header, extra)?;
    let node = &mut ctx.result.nodes[index];
    node.end_line = end;
    Some(node.id.clone())
}
