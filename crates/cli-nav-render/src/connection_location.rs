//! CLI caller locations prefer call sites; callees use declaration locations.

use super::own_call_site_lines::own_call_site_lines;
use ::shared::Edge;
use ::shared::Node;
use ::graph::graph::call_sites::format_call_site_lines;

// Text caps the editable sites per caller; JSON retains every line.
const CLI_CALL_SITES_SHOWN: usize = 10;

/// Shows callers' sites to edit and callees' declarations to visit; falls back to a nonzero declaration line.
pub(super) fn connection_location(command: &str, edges: &[Edge], node: &Node) -> String {
    if command == "callers" {
        let lines = own_call_site_lines(command, edges, &node.id);
        if !lines.is_empty() {
            return format!(":{}", format_call_site_lines(&lines, CLI_CALL_SITES_SHOWN));
        }
    }
    if node.start_line == 0 {
        return String::new();
    }
    format!(":{}", node.start_line)
}
