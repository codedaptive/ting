//! `add_variable`: the fork's `LiquidExtractor.addVariable`.

use super::{add_liquid_node, liquid_position, LiquidOut, TagOccurrence};
use ::shared_model::NodeKind;

/// Add a variable node named `name` (qualified `path::name`) for the `{% assign %}` or `{% capture %}` tag
/// `occurrence` to `out`, on the match's span and contained by the file.
pub(crate) fn add_variable(out: &mut LiquidOut, name: &str, occurrence: &TagOccurrence) {
    let at = liquid_position(&out.starts, occurrence.index);
    let qualified = format!("{}::{name}", out.file_path);
    let node = add_liquid_node(out, NodeKind::Variable, name, name, qualified, at);
    out.result.nodes[node].end_column = at.1.saturating_add(u32::try_from(occurrence.len).unwrap_or(u32::MAX));
}
