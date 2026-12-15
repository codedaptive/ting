//! `sfc_file_node`: the fork's `sfcFileNode` (`src/extraction/sfc-script.ts`).

use ::source_model::js::line_ranges;
use ::extract_base::markup::markup_node;
use ::kernel::ids::file_node_id;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The file node of the component file `file_path` whose source has `js_view` `view`: id `file:<path>` (the id the
/// kernel gives a file node, so the script blocks' own file nodes fold into it), named for the path's last `/`
/// segment as Node's `path.basename` gives it, from line 1 to the source's line count (split at `\n`), both
/// columns 0, not exported.
pub(crate) fn sfc_file_node(file_path: &str, view: &[u8], language: Language, updated_at: i64) -> Node {
    let trimmed = file_path.trim_end_matches('/');
    let name = trimmed.rsplit('/').next().unwrap_or(trimmed);
    let id = file_node_id(file_path);
    let mut node = markup_node(id, NodeKind::File, name, file_path.to_string(), file_path, language, updated_at);
    node.end_line = u32::try_from(line_ranges(view).len()).unwrap_or(u32::MAX);
    node.is_exported = Some(false);
    node
}
