use super::{Candidate, Links, Model, Set};
use serde_json::json;
/// The first shared dependency strictly below the owner. Incomparable choices have no unique answer.
pub(super) fn destination<'a>(
    owner: &str,
    callers: &Set<&'a str>,
    reach: &'a Links,
    deps: &Links,
) -> Option<&'a str> {
    if callers.contains(owner) {
        return None;
    }
    if callers.len() == 1 {
        return callers.first().copied().filter(|c| *c != owner);
    }
    let mut lower: Set<_> = reach
        .get(owner)?
        .iter()
        .filter(|u| !reach.get(*u).is_some_and(|s| s.contains(owner)))
        .collect();
    for &caller in callers {
        let mut todo = vec![caller];
        let mut seen = Set::new();
        while let Some(next) = todo.pop() {
            if next == owner || !seen.insert(next) {
                continue;
            }
            if let Some(edges) = deps.get(next) {
                todo.extend(edges.iter().map(String::as_str));
            }
        }
        lower.retain(|u| seen.contains(u.as_str()));
        if lower.is_empty() {
            return None;
        }
    }
    let mut nearest = lower.iter().filter(|u| {
        !lower
            .iter()
            .any(|v| v != *u && reach.get(*v).is_some_and(|s| s.contains(**u)))
    });
    let first = nearest.next()?;
    nearest.next().is_none().then_some(first.as_str())
}

impl Model {
    pub fn misplaced(&self, id: &str, reach: &Links) -> Option<Candidate> {
        let f = self.functions.get(id)?;
        let sites = self.callers.get(id)?;
        if f.test || self.blocked.contains(id) {
            return None;
        }
        let callers: Set<_> = sites.iter().map(|s| s.unit.as_str()).collect();
        let dest = destination(&f.unit, &callers, reach, &self.deps)?;
        let mut available = Set::new();
        let mut todo = vec![dest];
        while let Some(unit) = todo.pop() {
            if unit != f.unit && available.insert(unit) {
                todo.extend(self.deps.get(unit).into_iter().flatten().map(String::as_str));
            }
        }
        if self
            .requires
            .get(id)
            .is_some_and(|r| r.iter().any(|v| !available.contains(v.as_str())))
        {
            return None;
        }
        // Downstream tests compile the caller's library, never its tests.
        let mut affected = callers;
        for site in sites.iter().filter(|site| !site.test) {
            affected.extend(self.affected.get(&site.unit).into_iter().flatten().map(String::as_str));
        }
        Some(Candidate {
            kind: "misplaced",
            unit: f.unit.clone(),
            items: vec![f.item.clone()],
            evidence: json!({"callers":sites,"destination":dest}),
            weight: affected.len() * sites.len(),
            fix: format!("Move {} to {dest}.", f.item),
        })
    }
}
