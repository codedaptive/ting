//! `add_tag_reference`: one `{% render %}`, `{% include %}`, `{% section %}` or `{% sections %}` tag, as the fork's
//! `extractSnippetReferences` and `extractSectionReferences` record it.

use ::extract_base::markup::bare_ref;
use super::{add_liquid_node, group_text, liquid_position, LiquidOut, TagOccurrence};
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

/// Add the tag `occurrence` (group 0 the tag name, group 1 the quoted name) to `out`: an import node named for the
/// quoted name with the matched text as its signature, then a component node (id name and qualified name
/// `tagType:name`), both on the match's span and contained by the file, and a `references` reference from the file
/// to `reference_name` at the match's start. Nothing when either group is missing.
pub(crate) fn add_tag_reference(out: &mut LiquidOut, occurrence: &TagOccurrence, reference_name: String) {
    let (Some(tag), Some(name)) = (group_text(out.units, occurrence, 0), group_text(out.units, occurrence, 1)) else {
        return;
    };
    let at = liquid_position(&out.starts, occurrence.index);
    let end_column = at.1.saturating_add(u32::try_from(occurrence.len).unwrap_or(u32::MAX));
    let signature = String::from_utf16_lossy(&out.units[occurrence.index..occurrence.index + occurrence.len]);
    let path = out.file_path;
    let import = add_liquid_node(out, NodeKind::Import, &name, &name, format!("{path}::import:{name}"), at);
    out.result.nodes[import].signature = Some(signature);
    out.result.nodes[import].end_column = end_column;
    let tagged = format!("{tag}:{name}");
    let component = add_liquid_node(out, NodeKind::Component, &tagged, &name, format!("{path}::{tagged}"), at);
    out.result.nodes[component].end_column = end_column;
    let reference = bare_ref(&out.file_id, reference_name, EdgeKind::References, at.0, at.1);
    out.result.unresolved_references.push(reference);
}
