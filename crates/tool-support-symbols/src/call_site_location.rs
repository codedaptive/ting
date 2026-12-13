//! `call_site_location`: a caller's edit locations (src/mcp/tools.ts, fork 4fdda779).

use crate::line_suffix;
use graph::graph::call_sites::{call_site_lines, format_call_site_lines};
use shared::{Edge, Node};

// The fork caps each list entry at ten sites so busy callers stay compact.
const MCP_CALL_SITES_SHOWN: usize = 10;

/// Up to ten distinct positive call-site lines and a remainder count; the declaration suffix when there are none.
pub(crate) fn call_site_location(node: &Node, edges: &[Edge]) -> String {
    let lines = call_site_lines(edges);
    if lines.is_empty() {
        return line_suffix(node.start_line);
    }
    format!(":{}", format_call_site_lines(&lines, MCP_CALL_SITES_SHOWN))
}
