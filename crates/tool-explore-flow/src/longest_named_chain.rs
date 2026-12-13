//! Explore's bounded named walk: at most one unnamed bridge, best equal-depth co-named route.
use crate::FlowStep;
use graph::graph::reader::GraphReader;
use graph::graph::traversal::GraphTraverser;
use shared::{EdgeKind, Node, NodeKind};
use std::collections::{HashMap, HashSet};
#[derive(Clone)]
struct WalkStep {
    step: FlowStep,
    previous: Option<usize>,
    depth: usize,
    streak: usize,
    named: usize,
}
pub(crate) fn longest_named_chain(
    graph: &dyn GraphReader,
    seeds: &[Node],
    named: &HashSet<String>,
) -> Vec<FlowStep> {
    let traverser = GraphTraverser::new(graph);
    let mut found = Vec::new();
    for seed in seeds.iter().take(8) {
        let mut parent = vec![WalkStep {
            step: FlowStep { node: seed.clone(), edge: None },
            previous: None,
            depth: 0,
            streak: 0,
            named: usize::from(named.contains(&seed.id)),
        }];
        let mut index: HashMap<String, usize> = HashMap::from([(seed.id.clone(), 0)]);
        let mut queue = vec![0usize];
        let mut head = 0usize;
        let mut reached = Vec::new();
        while head < queue.len() && parent.len() < 1500 {
            let at_index = queue[head];
            head += 1;
            let at = parent[at_index].clone();
            if at.step.node.id != seed.id && named.contains(&at.step.node.id) {
                reached.push(at_index);
            }
            if at.depth >= 6 {
                continue;
            }
            for c in traverser.get_callees(&at.step.node.id, 1) {
                if !matches!(c.edge.kind, EdgeKind::Calls | EdgeKind::Navigates) {
                    continue;
                }
                let is_named = named.contains(&c.node.id);
                let streak = if is_named {
                    0
                } else if c.node.kind == NodeKind::Route {
                    at.streak
                } else {
                    at.streak + 1
                };
                if streak > 1 {
                    continue;
                }
                let depth = at.depth + 1;
                let names = at.named + usize::from(is_named);
                let next = WalkStep {
                    step: FlowStep { node: c.node.clone(), edge: Some(c.edge) },
                    previous: Some(at_index),
                    depth,
                    streak,
                    named: names,
                };
                if let Some(&i) = index.get(&c.node.id) {
                    let prior = &parent[i];
                    if prior.depth != depth
                        || streak > prior.streak
                        || (streak == prior.streak && names <= prior.named)
                    {
                        continue;
                    }
                    parent[i] = next;
                } else {
                    let i = parent.len();
                    index.insert(c.node.id, i);
                    parent.push(next);
                    queue.push(i);
                }
            }
        }
        let deepest = reached.into_iter().fold(None, |best: Option<usize>, i| match best {
            Some(b)
                if parent[b].depth > parent[i].depth
                    || (parent[b].depth == parent[i].depth && parent[b].named >= parent[i].named) =>
            {
                Some(b)
            }
            _ => Some(i),
        });
        if let Some(mut i) = deepest {
            let mut chain = Vec::new();
            loop {
                chain.push(parent[i].step.clone());
                let Some(previous) = parent[i].previous else {
                    break;
                };
                i = previous;
            }
            chain.reverse();
            found.push(chain);
        }
    }
    found.sort_by_key(|c| std::cmp::Reverse(c.len()));
    found.into_iter().next().unwrap_or_default()
}
