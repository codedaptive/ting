//! `add_liquid_node`: a node the fork's `LiquidExtractor` makes, with its `contains` edge from the file.

use ::extract_base::markup::contains_edge;
use ::extract_base::markup::markup_node;
use super::LiquidOut;
use ::shared_model::Language;
use ::shared_model::NodeKind;

/// Add a Liquid node of `kind` named `name` (qualified name `qualified`) at `(line, column)` to `out`, contained by
/// the file node, and give its index in `out.result.nodes`. Its id is `out.ids.generate(path, kind, id_name, line,
/// column)` (the fork passes `tagType:name` for a component and `schema:name` for a schema, the name otherwise). It
/// starts and ends on `line`, with both columns `column`; the caller sets the end it has.
pub(crate) fn add_liquid_node(
    out: &mut LiquidOut,
    kind: NodeKind,
    id_name: &str,
    name: &str,
    qualified: String,
    (line, column): (u32, u32),
) -> usize {
    let id = out.ids.generate(out.file_path, kind.as_str(), id_name, line, column);
    let mut node = markup_node(id, kind, name, qualified, out.file_path, Language::Liquid, out.now);
    (node.start_line, node.end_line, node.start_column, node.end_column) = (line, line, column, column);
    out.result.edges.push(contains_edge(&out.file_id, &node.id));
    out.result.nodes.push(node);
    out.result.nodes.len() - 1
}
