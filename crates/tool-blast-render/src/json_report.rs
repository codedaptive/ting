//! `json_report`: a blast report as JSON.

use super::area_json::area_json;
use super::changed_file_json::changed_file_json;
use super::impacted_json::impacted_json;
use super::module_json::module_json;
use super::node_json::node_json;
use tool_blast_radius::{BlastReport, Module};
use serde_json::{json, Map, Value};

/// The fork's `jsonReport` (render.ts:58-66): the report itself, two-space indented, keys in the fork's object
/// order (blast.ts:404-416): `basis`, `depth` (null for the full closure), `changed`, `unindexed`, `deleted`,
/// `seeds`, `impacted`, `modules`, `testModules`, `areas`, then `strict: true` only for a strict report and
/// `outsideFocus` only under a session focus. Hunk lines carry only their number and sign, not their text; the
/// report given is not changed.
pub fn json_report(r: &BlastReport) -> String {
    let mut map = Map::new();
    map.insert("basis".into(), r.basis.clone().into());
    map.insert("depth".into(), r.depth.into());
    map.insert(
        "changed".into(),
        r.changed.iter().map(changed_file_json).collect(),
    );
    map.insert("unindexed".into(), r.unindexed.clone().into());
    map.insert("deleted".into(), r.deleted.clone().into());
    let seeds = r.seeds.iter().map(|s| {
        let mut seed = node_json(&s.node);
        seed.insert("wholeFile".into(), s.whole_file.into());
        Value::from(seed)
    });
    map.insert("seeds".into(), seeds.collect());
    map.insert(
        "impacted".into(),
        r.impacted.iter().map(impacted_json).collect(),
    );
    map.insert("modules".into(), modules(&r.modules));
    map.insert("testModules".into(), modules(&r.test_modules));
    map.insert("areas".into(), r.areas.iter().map(area_json).collect());
    if r.strict {
        map.insert("strict".into(), true.into());
    }
    if let Some(o) = &r.outside_focus {
        map.insert(
            "outsideFocus".into(),
            json!({ "dirs": o.dirs, "count": o.count, "modules": modules(&o.modules) }),
        );
    }
    // Serializing a `Value` cannot fail: every key is a string.
    serde_json::to_string_pretty(&Value::from(map)).unwrap_or_default()
}

/// `modules` as a JSON array.
fn modules(modules: &[Module]) -> Value {
    modules.iter().map(module_json).collect()
}
