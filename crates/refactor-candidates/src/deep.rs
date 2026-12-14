//! Mutual reachability partitions the units. Only the resulting DAG contributes to depth.
use super::{Candidate, Links, Map, Model, Set};
use serde_json::json;

impl Model {
    pub fn deep(&self, reach: &Links, out: &mut Vec<Candidate>) {
        let mut component = Map::new();
        let mut groups = Links::new();
        for u in self.deps.keys().chain(self.deps.values().flatten()) {
            if component.contains_key(u) {
                continue;
            }
            let mut group = Set::from([u.clone()]);
            group.extend(
                reach
                    .get(u)
                    .into_iter()
                    .flatten()
                    .filter(|v| reach.get(*v).is_some_and(|r| r.contains(u)))
                    .cloned(),
            );
            let key = group.first().unwrap().clone();
            for v in &group {
                component.insert(v.clone(), key.clone());
            }
            if group.len() > 1 {
                out.push(self.cycle(&key, &group));
            }
            groups.insert(key, group);
        }
        let mut dag = Links::new();
        for (a, children) in &self.deps {
            for b in children {
                if component[a] != component[b] {
                    dag.entry(component[a].clone())
                        .or_default()
                        .insert(component[b].clone());
                }
            }
        }
        // Strict descendants have fewer reachable units, so every suffix is already known.
        let mut order: Vec<_> = groups.keys().collect();
        order.sort_by_key(|u| reach.get(*u).map_or(0, Set::len));
        let mut paths: Map<&str, Vec<&str>> = Map::new();
        for key in order {
            let mut chain = vec![key.as_str()];
            if let Some(best) = dag
                .get(key)
                .into_iter()
                .flatten()
                .map(|u| &paths[u.as_str()])
                .max_by_key(|p| p.len())
            {
                chain.extend(best);
            }
            if chain.len() > 4 {
                let members: Map<_, _> = chain
                    .iter()
                    .filter(|k| groups[**k].len() > 1)
                    .map(|k| (k, &groups[*k]))
                    .collect();
                out.push(Candidate {
                    kind: "deep",
                    unit: key.clone(),
                    items: vec![chain[1].into()],
                    weight: self.fan(key) * (chain.len() - 1),
                    evidence: json!({"chain":chain,"components":members}),
                    fix: format!("Have {key} depend on an interface implemented by {}.", chain[1]),
                });
            }
            paths.insert(key, chain);
        }
    }

    fn cycle(&self, key: &str, group: &Set<String>) -> Candidate {
        let mut parent = Map::new();
        let mut todo = std::collections::VecDeque::from([key]);
        let mut seen = Set::from([key]);
        let mut chain = vec![key];
        while let Some(u) = todo.pop_front() {
            if self.deps[u].contains(key) {
                let mut p = u;
                while p != key {
                    chain.push(p);
                    p = parent[p];
                }
                chain.push(key);
                chain.reverse();
                break;
            }
            for child in self.deps[u].intersection(group) {
                if seen.insert(child) {
                    parent.insert(child.as_str(), u);
                    todo.push_back(child);
                }
            }
        }
        let from = chain[chain.len() - 2];
        let closing = self.evidence.get(&(from.into(), key.into())).and_then(|s| s.first());
        let evidence = match closing {
            Some(site) => json!({"from":from,"to":key,"site":site}),
            None => json!({"from":from,"to":key,"manifest":format!("{from}/Cargo.toml")}),
        };
        Candidate {
            kind: "deep",
            unit: key.into(),
            items: group.iter().cloned().collect(),
            weight: self.fan(key) * (chain.len() - 1),
            evidence: json!({"cycle":group,"chain":chain,"closing":evidence}),
            fix: format!("Route {from} → {key} through an interface owned by the lower unit."),
        }
    }
}
