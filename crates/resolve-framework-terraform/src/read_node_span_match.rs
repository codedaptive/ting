//! `read_node_span_match` (fork 4fdda779 src/resolution/frameworks/terraform.ts:213-235). The fork's
//! `readModuleAttr` (:220-222) builds its attribute regex per call; this port's callers hold one compiled regex per
//! attribute and call this directly.

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use regex::Regex;

/// The first capture of `re` on the node's lines (`start_line..=end_line`, 1-based, clamped to the file), read from
/// the file because node metadata is not stored (terraform.ts:214-218). `None` when the file cannot be read or no
/// line matches.
pub(crate) fn read_node_span_match(node: &Node, re: &Regex, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = ctx.read_lines(&node.file_path)?;
    let start = usize::try_from(node.start_line.saturating_sub(1)).ok()?;
    let end = usize::try_from(node.end_line).ok()?;
    lines
        .iter()
        .take(end)
        .skip(start)
        .find_map(|line| re.captures(line)?.get(1).map(|m| m.as_str().to_owned()))
}
