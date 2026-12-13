//! cobol.ts:323-351: the `calls` references of PERFORM, CALL and GO TO.

use super::{cobol_ref, js_trimmed, named_children, strip_quotes};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

/// For a call-shaped statement, its `calls` references from `from`, and true; false for any other node.
/// `PERFORM A [THRU B]` calls each label; `CALL 'PROG'` calls the unquoted literal, while `CALL data-name` is
/// dispatch through a variable and adds nothing; `GO TO X` calls its target.
pub(crate) fn call_refs(node: Node, from: &str, ctx: &mut ExtractorContext) -> bool {
    let source = ctx.walk_source();
    match node.kind() {
        "perform_statement_call_proc" => {
            let labels = node.child_by_field_name("procedure").map(named_children).unwrap_or_default();
            for label in labels.into_iter().filter(|label| label.kind() == "label") {
                cobol_ref(ctx, from, js_trimmed(source.node_text(label)), EdgeKind::Calls, label);
            }
        }
        "call_statement" => {
            if let Some(x) = node.child_by_field_name("x").filter(|x| x.kind() == "string") {
                cobol_ref(ctx, from, js_trimmed(strip_quotes(source.node_text(x))), EdgeKind::Calls, x);
            }
        }
        "goto_statement" => {
            if let Some(to) = node.child_by_field_name("to") {
                cobol_ref(ctx, from, js_trimmed(source.node_text(to)), EdgeKind::Calls, to);
            }
        }
        _ => return false,
    }
    true
}
