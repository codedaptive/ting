//! `component_node`: the fork's `createComponentNode`, the same in its Svelte, Vue, Astro and Razor extractors.

use ::source_model::js::line_ranges;
use crate::markup::markup_node;
use ::kernel::ids::node_id;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The component node `name` (from `component_name`) of `file_path`, whose source has `js_view` `view`: id
/// `node_id(path, "component", name, 1)`, qualified `<path>::<name>`, from line 1 to the last line (split at
/// `\n`), ending at that line's length in UTF-16 units, exported (a component is always importable).
pub fn component_node(file_path: &str, view: &[u8], language: Language, name: &str, updated_at: i64) -> Node {
    let lines = line_ranges(view);
    let (last_start, last_end) = lines.last().copied().unwrap_or((0, 0));
    let id = node_id(file_path, "component", name, 1);
    let mut node =
        markup_node(id, NodeKind::Component, name, format!("{file_path}::{name}"), file_path, language, updated_at);
    node.end_line = u32::try_from(lines.len()).unwrap_or(u32::MAX);
    node.end_column = u32::try_from(last_end - last_start).unwrap_or(u32::MAX);
    node.is_exported = Some(true);
    node
}
