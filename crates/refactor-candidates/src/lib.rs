//! Rank structural changes over a single index revision.
mod chains;
mod collect;
mod deep;
mod definitions;
mod findings;
mod placement;
use index_data::units::UnitIndex;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap as Map, BTreeSet as Set};

type Links = Map<String, Set<String>>;

#[derive(Serialize)]
struct Candidate {
    kind: &'static str,
    unit: String,
    items: Vec<String>,
    evidence: Value,
    fix: String,
    weight: usize,
}

#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Serialize)]
struct Site {
    file: String,
    line: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    column: Option<u32>,
    unit: String,
    item: String,
    test: bool,
}

#[derive(Default)]
struct Model {
    deps: Links,
    users: Links,
    uses: Map<(String, String), Set<Site>>,
    wrappers: Map<(String, String), Set<Site>>,
    requires: Links,
    blocked: Set<String>,
    evidence: Map<(String, String), Set<Site>>,
    affected: Links,
    test_deps: Links,
    callers: Map<String, Set<Site>>,
    functions: Map<String, Site>,
    guesses: usize,
}

/// Read indexed uses, then select requested units after computing whole-project dependencies.
/// Empty selection means every unit. The default page stops after fifty findings.
pub fn candidates(index: &UnitIndex, selection: &[String], all: bool) -> Value {
    let units = &index.units;
    let selected = |u: &str| {
        selection.is_empty()
            || selection.iter().any(|s| {
                let name = s.trim_end_matches('/');
                name == u || units.names.get(u).is_some_and(|names| names.contains(name))
            })
    };
    if !units.names.keys().any(|u| selected(u)) {
        if let Some((_, lang)) = units.unsupported.iter().find(|(u, _)| selected(u)) {
            return json!({"unsupported":format!("not supported for {lang} yet")});
        }
    }
    let mut reasons = units.reasons.clone();
    let mut model = collect::collect(index);
    let mut rows = model.findings(units);
    rows.retain(|c| {
        selected(&c.unit)
            || c.evidence["places"]
                .as_array()
                .is_some_and(|places| places.iter().any(|p| p["unit"].as_str().is_some_and(selected)))
            || c.evidence["cycle"]
                .as_array()
                .is_some_and(|cycle| cycle.iter().any(|p| p.as_str().is_some_and(selected)))
    });
    rows.sort_by(|a, b| {
        b.weight
            .cmp(&a.weight)
            .then_with(|| (&a.kind, &a.unit, &a.items).cmp(&(&b.kind, &b.unit, &b.items)))
    });
    if model.guesses > 0 {
        reasons.push((
            "name-only".into(),
            format!("{} edges bound by name only", model.guesses),
        ));
    }
    let total = rows.len();
    if !all && total > 50 {
        rows.truncate(50);
        reasons.push((
            "cut-short".into(),
            format!("Showing 50 of {total} candidates; pass --all to show all."),
        ));
    }
    let reasons: Vec<_> = reasons
        .into_iter()
        .map(|(kind, detail)| json!({"kind":kind,"detail":detail}))
        .collect();
    let mut completeness = json!({"complete": reasons.is_empty(), "reasons":reasons});
    if units.data_files > 0 {
        completeness["dataFiles"] = json!(units.data_files);
    }
    json!({"candidates": rows,"shown":rows.len(),"total":total,"completeness":completeness})
}
