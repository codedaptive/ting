//! The fork's `cfIncludeCallTemplate` (cfscript.ts).

use super::{literal_string, template_argument};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The literal template `cfinclude(template="x.cfm")` or `cfinclude("x.cfm")` names: a `template=` argument
/// anywhere in the list first, else a literal first argument; `None` when neither is written out.
pub(crate) fn cf_include_call_template(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let args = node.child_by_field_name("arguments")?;
    let mut cursor = args.walk();
    let named: Vec<Node> = args.named_children(&mut cursor).collect();
    named.iter().find_map(|arg| template_argument(*arg, source)).or_else(|| literal_string(named.first().copied(), source))
}
