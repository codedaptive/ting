//! `dfm_component`: the `component` node the fork's `DfmExtractor.parseComponents` makes for a declaration line.

use ::extract_base::markup::markup_node;
use ::kernel::ids::node_id;
use ::shared_model::{Language, Node, NodeKind};
use std::ops::Range;

/// The component declared on line `line_num` of `file_path`, whose text (a `js_view`) is `line` and whose name
/// and type sit at `name` and `type_name` (`dfm_object`): id `node_id(path, "component", name, line)`, qualified
/// name `<path>#<name>`, signature the type name, language Pascal, stamped `updated_at`. It starts at column 0 and
/// ends on the same line at the line's length in UTF-16 units, until its `end` line moves the end.
pub(crate) fn dfm_component(
    file_path: &str,
    line: &[u8],
    (name, type_name): (Range<usize>, Range<usize>),
    line_num: u32,
    updated_at: i64,
) -> Node {
    let name = String::from_utf8_lossy(&line[name]);
    let id = node_id(file_path, "component", &name, line_num);
    let qualified = format!("{file_path}#{name}");
    let mut node = markup_node(id, NodeKind::Component, &name, qualified, file_path, Language::Pascal, updated_at);
    node.start_line = line_num;
    node.end_line = line_num;
    node.end_column = u32::try_from(line.len()).unwrap_or(u32::MAX);
    node.signature = Some(String::from_utf8_lossy(&line[type_name]).into_owned());
    node
}
