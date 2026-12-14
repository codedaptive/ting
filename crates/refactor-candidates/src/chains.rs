//! Reachability and test compilation across normal and test-only links.
use super::{Links, Model, Set};

pub(super) fn reachable(deps: &Links) -> Links {
    let mut reach = Links::new();
    for key in deps.keys() {
        let mut todo = vec![key];
        let mut seen = Set::new();
        while let Some(next) = todo.pop() {
            if seen.insert(next.clone()) {
                if let Some(children) = deps.get(next) {
                    todo.extend(children);
                }
            }
        }
        seen.remove(key);
        reach.insert(key.clone(), seen);
    }
    reach
}

impl Model {
    /// A test root compiles its own dev dependencies, then only their library dependencies.
    pub fn compilation(&mut self, reach: &Links) {
        for (unit, children) in &self.deps {
            for child in children {
                self.users.entry(child.clone()).or_default().insert(unit.clone());
            }
        }
        for (unit, children) in self.deps.iter().chain(&self.test_deps) {
            for child in children {
                for target in std::iter::once(child).chain(reach.get(child).into_iter().flatten()) {
                    if target != unit {
                        self.affected.entry(target.clone()).or_default().insert(unit.clone());
                    }
                }
            }
        }
    }

    pub fn fan(&self, unit: &str) -> usize {
        self.affected.get(unit).map_or(1, |u| u.len().max(1))
    }
}
