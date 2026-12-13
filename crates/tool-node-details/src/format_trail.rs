//! `format_trail`: where to go next from one symbol.

use ::shared::Edge;
use ::shared::Node;
use ::graph::graph::call_sites::call_site_lines;
use ::graph::graph::call_sites::format_call_site_lines;
use ::graph::graph::synthesized_hop::describe_synthesized_hop;
use ::graph::graph::traversal::CallSiteDirection;
use ::graph::graph::traversal::CallSiteRow;
use ::graph::graph::traversal::GraphTraverser;
use ::tool_support::project::IndexedProject;

/// How many callees and callers the trail names before `+N more`.
const TRAIL_CAP: usize = 12;

/// Call-site lines per caller, so one busy caller cannot crowd the trail (fork 4fdda779).
const TRAIL_CALL_SITES: usize = 3;

/// The fork's `formatTrail` (src/mcp/tools.ts, 4fdda779): direct callees at their declarations and callers
/// at up to three call-site lines (or their declarations when no positive line is recorded), each once,
/// at most 12 a side. A self-call is a caller, tagged `calls itself`, never a callee. Synthesized hops carry
/// `[dynamic: <summary> @<wiring site>]` when the first edge has a synthesized note and wiring site.
/// Empty when it has neither; otherwise a blank line, the trail's heading, and a `**Calls →**` and/or
/// `**Called by ←**` line.
pub fn format_trail(project: &IndexedProject, node: &Node) -> String {
    let traverser = GraphTraverser::new(project.graph());
    let callees: Vec<_> = traverser
        .get_call_sites(&node.id, CallSiteDirection::Callees)
        .into_iter()
        .filter(|row| !row.recursive)
        .collect();
    let callers = traverser.get_call_sites(&node.id, CallSiteDirection::Callers);
    if callees.is_empty() && callers.is_empty() {
        return String::new();
    }
    let mut lines = vec![
        String::new(),
        "**Trail — node any of these to follow it (no Read needed)**".to_string(),
    ];
    for (label, side, direction) in [
        ("**Calls →**", &callees, CallSiteDirection::Callees),
        ("**Called by ←**", &callers, CallSiteDirection::Callers),
    ] {
        if side.is_empty() {
            continue;
        }
        let shown: Vec<String> = side
            .iter()
            .take(TRAIL_CAP)
            .map(|row| entry(row, direction))
            .collect();
        let more = if side.len() > TRAIL_CAP {
            format!(", +{} more", side.len() - TRAIL_CAP)
        } else {
            String::new()
        };
        lines.push(format!("{label} {}{more}", shown.join(", ")));
    }
    lines.join("\n")
}

/// One trail entry: follow a callee to its definition, or a caller to the lines to edit.
fn entry(reached: &CallSiteRow, direction: CallSiteDirection) -> String {
    let at = match direction {
        CallSiteDirection::Callees => reached.node.start_line.to_string(),
        CallSiteDirection::Callers => {
            let sites = call_site_lines(&reached.edges);
            if sites.is_empty() {
                reached.node.start_line.to_string()
            } else {
                format_call_site_lines(&sites, TRAIL_CALL_SITES)
            }
        }
    };
    let recursive = if reached.recursive {
        ", calls itself"
    } else {
        ""
    };
    let base = format!(
        "{} ({}:{at}{recursive})",
        reached.node.name, reached.node.file_path
    );
    match reached.edges.first().and_then(synthesized_note) {
        Some(note) => format!("{base} [{note}]"),
        None => base,
    }
}

/// The fork's `synthEdgeNote` with no session focus: `dynamic: <summary>`, with ` @<wiring site>` when recorded.
fn synthesized_note(edge: &Edge) -> Option<String> {
    let hop = describe_synthesized_hop(Some(edge))?;
    let at = hop
        .registered_at
        .map(|at| format!(" @{at}"))
        .unwrap_or_default();
    Some(format!("dynamic: {}{at}", hop.summary))
}
