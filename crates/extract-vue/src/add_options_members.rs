//! `add_options_members`: the fork's `VueExtractor.addOptionsMembers`.

use ::source_model::js::js_view;
use ::source_model::js::line_number;
use ::source_model::js::line_starts;
use ::extract_base::markup::markup_node;
use super::options::vue_options_members;
use ::kernel::ids::node_id;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// Adds to `result` (the extraction of a non-`setup` script block `content`, UTF-16, starting on 0-based line
/// `block_start_line` of the component file `file_path`) a method node for each Options API member
/// (`vue_options_members`), named `<owner>::<member>` for the component `owner`, at block-relative lines (the fold
/// moves them) and columns; its id hashes the member's file line. The references and line-carrying edges the block
/// gives its file node (or, with none, a node outside the block) move to the innermost member on their line.
pub(crate) fn add_options_members(
    content: &[u16],
    block_start_line: u32,
    result: &mut ExtractionResult,
    owner: &str,
    file_path: &str,
    now: i64,
) {
    let members = vue_options_members(content);
    if members.is_empty() {
        return;
    }
    let view = js_view(content);
    let starts = line_starts(&view);
    // The fork's `offset - content.lastIndexOf('\n', offset - 1) - 1`.
    let column = |offset: usize| {
        let newline = view[..offset.max(1).min(view.len())].iter().rposition(|&b| b == b'\n');
        u32::try_from(newline.map_or(offset, |nl| (offset - nl).saturating_sub(1))).unwrap_or(u32::MAX)
    };
    let created: Vec<Node> = members
        .iter()
        .map(|m| {
            let (start_line, end_line) = (line_number(&starts, m.start), line_number(&starts, m.end));
            let id = node_id(file_path, "method", &format!("{owner}.{}", m.name), start_line + block_start_line);
            let qualified = format!("{owner}::{}", m.name);
            let mut node = markup_node(id, NodeKind::Method, &m.name, qualified, file_path, Language::Vue, now);
            (node.start_line, node.end_line) = (start_line, end_line);
            (node.start_column, node.end_column) = (column(m.start), column(m.end));
            node
        })
        .collect();
    // The innermost member on a line: `computed: { x: { get() {…} } }` is one member.
    let member_at = |line: u32| {
        let mut best: Option<&Node> = None;
        for n in created.iter().filter(|n| n.start_line <= line && n.end_line >= line) {
            if best.is_none_or(|b| n.start_line >= b.start_line) {
                best = Some(n);
            }
        }
        best.map(|n| n.id.clone())
    };
    let file_id = result.nodes.iter().find(|n| n.kind == NodeKind::File).map(|n| n.id.clone());
    let narrower: Vec<String> =
        result.nodes.iter().filter(|n| n.kind != NodeKind::File).map(|n| n.id.clone()).collect();
    let file_level = |id: &str| file_id.as_deref().map_or(!narrower.iter().any(|n| n == id), |f| f == id);
    for reference in result.unresolved_references.iter_mut().filter(|r| file_level(&r.from_node_id)) {
        if let Some(member) = member_at(reference.line) {
            reference.from_node_id = member;
        }
    }
    for edge in result.edges.iter_mut().filter(|e| e.kind != EdgeKind::Contains && file_level(&e.source)) {
        if let Some(member) = edge.line.filter(|&l| l != 0).and_then(member_at) {
            edge.source = member;
        }
    }
    result.nodes.extend(created);
}
