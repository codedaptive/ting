//! The shared synthesized-hop wording, withholding only wiring paths outside the session focus.
use graph::graph::synthesized_hop::describe_synthesized_hop;
use shared::Edge;
use tool_support_focus::in_focus;
pub(crate) fn synth_edge_note(edge: Option<&Edge>, prefixes: Option<&[String]>) -> Option<String> {
    let hop = describe_synthesized_hop(edge)?;
    let at = hop
        .registered_at
        .filter(|at| {
            let path = at.rsplit_once(':').map_or(at.as_str(), |(p, _)| p);
            in_focus(path, prefixes)
        })
        .map_or(String::new(), |at| format!(" @{at}"));
    Some(format!("dynamic: {}{at}", hop.summary))
}
