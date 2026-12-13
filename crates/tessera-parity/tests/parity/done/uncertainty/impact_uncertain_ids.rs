//! Which entries of one impact JSON definition rule 49 marks, worked out from its own edges.
use std::collections::HashSet;

use serde_json::Value;

/// The ids of the definition's `affected` entries that its `roots` reach only through marked edges (an edge that
/// carries `nameOnly`; SPEC-ting-server rule 49): every entry no root reaches through unmarked edges. An edge
/// leads from its `target` to its `source` (the dependent), a `contains` edge from its `source` (the container) to
/// its `target` (the member). None when the definition lacks `roots`, `edges` or `affected` as arrays.
pub fn impact_uncertain_ids(definition: &Value) -> Option<HashSet<String>> {
    let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
    let steps: Vec<(String, String)> = definition
        .get("edges")?
        .as_array()?
        .iter()
        .filter(|edge| edge.get("nameOnly").is_none())
        .filter_map(|edge| {
            let (source, target) = (text(edge, "source")?, text(edge, "target")?);
            Some(match edge.get("kind").and_then(Value::as_str) {
                Some("contains") => (source, target),
                _ => (target, source),
            })
        })
        .collect();
    let mut reached: HashSet<String> =
        definition.get("roots")?.as_array()?.iter().filter_map(|root| root.as_str().map(str::to_string)).collect();
    let mut frontier: Vec<String> = reached.iter().cloned().collect();
    while let Some(from) = frontier.pop() {
        for (_, to) in steps.iter().filter(|(step_from, _)| *step_from == from) {
            if reached.insert(to.clone()) {
                frontier.push(to.clone());
            }
        }
    }
    let affected = definition.get("affected")?.as_array()?;
    Some(affected.iter().filter_map(|entry| text(entry, "id")).filter(|id| !reached.contains(id)).collect())
}
