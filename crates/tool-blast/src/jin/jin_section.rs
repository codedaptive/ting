//! Jin's tests in the blast radius report.

use super::JinTest;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// At most this many test names are listed.
const MAX_LISTED: usize = 20;

/// The report's lines for Jin's tests: how many tests Jin has registered on the changed files and how they last
/// ended there, then their names. Empty when there are none.
pub fn jin_lines(tests: &[JinTest]) -> Vec<String> {
    let names: BTreeSet<(&str, &str)> = tests.iter().map(|t| (t.test.as_str(), t.outcome.as_str())).collect();
    if names.is_empty() {
        return Vec::new();
    }
    let failing = names.iter().filter(|(_, o)| *o != "pass").count();
    let mut out = vec![
        String::new(),
        format!(
            "Jin: {} tests are registered on the changed files ({} last passed there, {failing} did not). `ccjin prove` runs the ones these edits affect.",
            names.len(),
            names.len() - failing
        ),
    ];
    out.extend(names.iter().take(MAX_LISTED).map(|(name, outcome)| format!("- `{name}` ({outcome})")));
    if names.len() > MAX_LISTED {
        out.push(format!("- …{} more", names.len() - MAX_LISTED));
    }
    out
}

/// The JSON for Jin's tests: `{"jin": {"tests": [{"test", "file", "outcome"}]}}` merged into the report object.
pub fn jin_json(report: &mut Value, tests: &[JinTest]) {
    if let Some(object) = report.as_object_mut() {
        let list: Vec<Value> = tests.iter().map(|t| json!({"test": t.test, "file": t.file, "outcome": t.outcome})).collect();
        object.insert("jin".into(), json!({ "tests": list }));
    }
}
