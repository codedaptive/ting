//! Conventional exact names precede ranked candidates, all verified by normalized containment.
use crate::{BoundaryCandidate, BoundaryShortlist};
use graph::graph::reader::GraphReader;
use search::search::scoring::normalize_name_token;
use shared::{EdgeKind, Node, NodeKind};
use std::collections::HashSet;
use tool_support_project::IndexedProject;
pub(crate) fn shortlist_boundary_candidates(
    project: &IndexedProject,
    key: &str,
    typed: bool,
    named: &[Node],
    self_id: &str,
) -> Result<BoundaryShortlist, String> {
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    let norm = normalize_name_token(key);
    if norm.len() < 3 {
        return Ok(BoundaryShortlist { candidates: Vec::new(), note: None });
    }
    let mut cands: Vec<Node> = Vec::new();
    let mut consider = |n: Node| {
        if n.id == self_id
            || !matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Component | NodeKind::Class)
            || cands.iter().any(|e| e.id == n.id)
        {
            return;
        }
        let name = normalize_name_token(&n.name);
        if name.len() < 3 || (!name.contains(&norm) && !norm.contains(&name)) {
            return;
        }
        cands.push(n);
    };
    let cap = key
        .chars()
        .next()
        .map_or(String::new(), |c| format!("{}{}", c.to_uppercase(), key.chars().skip(1).collect::<String>()));
    let probes = if typed {
        vec![format!("{key}Handler"), key.into()]
    } else {
        vec![
            key.into(),
            format!("on{cap}"),
            format!("handle{cap}"),
            format!("{key}Handler"),
            format!("handle_{key}"),
        ]
    };
    for probe in probes {
        for n in project.graph().nodes_by_name(&probe) {
            consider(n);
        }
    }
    let hits = project.search_nodes(key, &[], 12)?;
    let raw = hits.len();
    for r in hits {
        consider(r.node);
    }
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    if cands.is_empty() {
        return Ok(BoundaryShortlist {
            candidates: Vec::new(),
            note: if raw >= 12 && key.len() < 5 {
                Some(format!("key `{key}` is too generic to shortlist ({raw}+ matches)"))
            } else {
                None
            },
        });
    }
    let classes = cands
        .iter()
        .filter(|n| n.kind == NodeKind::Class)
        .map(|n| (n.name.clone(), n.file_path.clone()))
        .collect::<HashSet<_>>();
    let is_named = |n: &Node| named.iter().any(|m| m.id == n.id || m.name == n.name);
    cands.retain(|n| n.kind == NodeKind::Class || !classes.contains(&(n.name.clone(), n.file_path.clone())));
    cands.sort_by_key(|n| std::cmp::Reverse(is_named(n)));
    cands.truncate(4);
    let candidates = cands
        .into_iter()
        .map(|n| {
            let mark = is_named(&n);
            if typed && n.kind == NodeKind::Class {
                for e in project.graph().outgoing_edges(&n.id, &[EdgeKind::Contains]) {
                    if let Some(method) = project.graph().node_by_id(&e.target) {
                        if method.kind == NodeKind::Method
                            && matches!(
                                method.name.to_ascii_lowercase().as_str(),
                                "handle"
                                    | "handleasync"
                                    | "execute"
                                    | "executeasync"
                                    | "consume"
                                    | "consumeasync"
                                    | "run"
                                    | "__invoke"
                            )
                        {
                            return BoundaryCandidate {
                                display: format!("{}.{}", n.name, method.name),
                                node: method,
                                named: mark,
                            };
                        }
                    }
                }
            }
            BoundaryCandidate {
                display: if n.qualified_name.is_empty() { n.name.clone() } else { n.qualified_name.clone() },
                node: n,
                named: mark,
            }
        })
        .collect();
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    Ok(BoundaryShortlist { candidates, note: None })
}
