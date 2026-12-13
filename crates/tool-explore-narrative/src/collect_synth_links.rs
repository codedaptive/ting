//! Incident synthesized links remain visible even when a two-node chain is too short for a Flow strip; each link's
//! line ends with its uncertainty marks (SPEC rule 49).
use crate::synth_edge_note;
use graph::graph::reader::GraphReader;
use shared::{Edge, Node, Provenance};
use std::collections::{HashMap, HashSet};
use tool_explore_flow::{flow_edge_marks, ExploreFlow};
use tool_explore_gather::is_low_value_file;
use tool_support_focus::in_focus;
use tool_support_project::IndexedProject;
use tool_support_text::follow_up_name;
pub(crate) fn collect_synth_links(
    project: &IndexedProject,
    flow: &ExploreFlow,
    has_main: bool,
    prefixes: Option<&[String]>,
) -> Vec<String> {
    let chain = if has_main {
        flow.chain.iter().map(|s| s.node.id.as_str()).collect::<HashSet<_>>()
    } else {
        HashSet::new()
    };
    let weight = |id: &str| {
        if flow.unique_ids.contains(id) || flow.dynamic_named.iter().any(|n| n.id == id) {
            3usize
        } else if flow.named.iter().any(|n| n.id == id) {
            1
        } else {
            0
        }
    };
    let line = |e: &Edge, src: &Node, tgt: &Node| {
        let same = src.name == tgt.name;
        let name = |n: &Node| {
            if same {
                follow_up_name(&n.name, &n.kind.to_string(), Some(&n.qualified_name))
            } else {
                n.name.clone()
            }
        };
        format!(
            "- {} → {}   [{}]{}",
            name(src),
            name(tgt),
            synth_edge_note(Some(e), prefixes).unwrap_or_else(|| e.kind.to_string()),
            flow_edge_marks(e, src, tgt)
        )
    };
    let mut seen = HashSet::new();
    let mut turns = HashMap::new();
    let mut links = Vec::new();
    for n in flow.named.iter().chain(&flow.dynamic_named) {
        for e in project
            .graph()
            .incoming_edges(&n.id, &[])
            .into_iter()
            .chain(project.graph().outgoing_edges(&n.id, &[]))
        {
            if e.provenance != Some(Provenance::Heuristic) {
                continue;
            }
            let other_id = if e.source == n.id { &e.target } else { &e.source };
            if other_id == &n.id
                || !seen.insert((e.source.clone(), e.target.clone()))
                || chain.contains(e.source.as_str()) && chain.contains(e.target.as_str())
            {
                continue;
            }
            let other = flow
                .named
                .iter()
                .chain(&flow.dynamic_named)
                .find(|m| &m.id == other_id)
                .cloned()
                .or_else(|| project.graph().node_by_id(other_id));
            let Some(other) = other.filter(|m| in_focus(&m.file_path, prefixes)) else {
                continue;
            };
            let low = weight(other_id) == 0 && is_low_value_file(&other.file_path);
            let score = weight(&n.id) + weight(other_id);
            let turn = turns.entry((n.id.clone(), low, score)).or_insert(0usize);
            let order = *turn;
            *turn += 1;
            let (src, tgt) = if e.source == n.id { (n.clone(), other) } else { (other, n.clone()) };
            links.push((low, score, order, e, src, tgt));
        }
    }
    links.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
    let mut shown = HashSet::new();
    if has_main {
        for pair in flow.chain.windows(2) {
            if let Some(e) = pair[1].edge.as_ref().filter(|e| e.provenance == Some(Provenance::Heuristic)) {
                shown.insert(line(e, &pair[0].node, &pair[1].node));
            }
        }
    }
    let mut out = Vec::new();
    for (_, _, _, e, src, tgt) in links {
        let text = line(&e, &src, &tgt);
        if shown.insert(text.clone()) {
            out.push(text);
            if out.len() >= 6 {
                break;
            }
        }
    }
    out
}
