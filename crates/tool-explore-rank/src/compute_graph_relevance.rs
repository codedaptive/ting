//! Twenty-five restart iterations over the already-selected undirected relevance graph.
use shared_model::{Edge, EdgeKind};
use std::collections::{HashMap, HashSet};
pub(crate) fn compute_graph_relevance(
    ids: &[String],
    edges: &[Edge],
    seeds: &HashSet<String>,
) -> HashMap<String, f64> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let index = ids.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect::<HashMap<_, _>>();
    let mut adj = vec![Vec::new(); ids.len()];
    for e in edges {
        if !matches!(
            e.kind,
            EdgeKind::Calls
                | EdgeKind::References
                | EdgeKind::Extends
                | EdgeKind::Implements
                | EdgeKind::Overrides
                | EdgeKind::Instantiates
                | EdgeKind::Returns
                | EdgeKind::TypeOf
                | EdgeKind::Imports
                | EdgeKind::Navigates
        ) {
            continue;
        }
        if let (Some(&i), Some(&j)) = (index.get(e.source.as_str()), index.get(e.target.as_str())) {
            if i != j {
                adj[i].push(j);
                adj[j].push(i);
            }
        }
    }
    let mut restart = ids.iter().map(|id| if seeds.contains(id) { 1.0 } else { 0.0 }).collect::<Vec<_>>();
    let mut sum: f64 = restart.iter().sum();
    if sum == 0.0 {
        restart.fill(1.0);
        sum = ids.len() as f64;
    }
    for r in &mut restart {
        *r /= sum;
    }
    let mut scores = restart.clone();
    for _ in 0..25 {
        let mut next = vec![0.0; ids.len()];
        for (i, &score) in scores.iter().enumerate() {
            if score == 0.0 {
                continue;
            }
            if adj[i].is_empty() {
                next[i] += score;
            } else {
                let share = score / adj[i].len() as f64;
                for &j in &adj[i] {
                    next[j] += share;
                }
            }
        }
        for i in 0..ids.len() {
            scores[i] = 0.75 * next[i] + 0.25 * restart[i];
        }
    }
    ids.iter().cloned().zip(scores).collect()
}
