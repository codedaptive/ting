//! `markup_file_node`: the file node the fork's `MyBatisExtractor.createFileNode` and
//! `LiquidExtractor.createFileNode` both make.

use super::markup_node;
use ::kernel::ids::node_id;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::source_model::js::line_ranges;

/// The file node of `file_path`, read as `language`, whose text has `js_view` `view`. Its id is the hashed
/// `node_id(path, "file", path, 1)`, not the kernel's `file:<path>`; its name is the path's last `/` segment (the
/// whole path when that is empty); it ends on the text's last line (split at `\n`), at that line's length in UTF-16
/// units. Every optional field is unset.
pub fn markup_file_node(file_path: &str, view: &[u8], language: Language, updated_at: i64) -> Node {
    let lines = line_ranges(view);
    let (last_start, last_end) = lines.last().copied().unwrap_or((0, 0));
    let name = file_path.rsplit('/').next().filter(|s| !s.is_empty()).unwrap_or(file_path);
    let id = node_id(file_path, "file", file_path, 1);
    let mut node = markup_node(
        id,
        NodeKind::File,
        name,
        file_path.to_string(),
        file_path,
        language,
        updated_at,
    );
    node.end_line = u32::try_from(lines.len().max(1)).unwrap_or(u32::MAX);
    node.end_column = u32::try_from(last_end - last_start).unwrap_or(u32::MAX);
    node
}
