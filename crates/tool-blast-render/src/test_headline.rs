//! `test_headline`: the markdown report's sentence on the diff's tests.

use super::plural::plural;
use tool_blast_radius::{Area, AreaTests, BlastReport};

/// The fork's `testHeadline` (render.ts:116-131): one sentence on whether the diff brought its tests, leading
/// with the areas no test reaches, then those whose tests the diff did not touch, then those that updated
/// theirs. `None` with no area, or when every area's signal is `Na`.
pub(crate) fn test_headline(r: &BlastReport) -> Option<String> {
    let labels = |tests: AreaTests| -> Vec<&str> {
        r.areas
            .iter()
            .filter(|a: &&Area| a.tests == tests)
            .map(|a| a.label.as_str())
            .collect()
    };
    let (none, stale, changed) = (
        labels(AreaTests::Untested),
        labels(AreaTests::Stale),
        labels(AreaTests::Changed),
    );
    let mut parts = Vec::new();
    if !none.is_empty() {
        parts.push(format!("**no test reaches {}**", none.join(", ")));
    }
    if !stale.is_empty() {
        let verb = if stale.len() == 1 {
            "has tests"
        } else {
            "have tests"
        };
        parts.push(format!(
            "{} {verb} the diff did not touch",
            stale.join(", ")
        ));
    }
    if !changed.is_empty() {
        let whose = if changed.len() == 1 { "its" } else { "their" };
        parts.push(format!(
            "{} updated {whose} tests",
            plural(changed.len(), "area")
        ));
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!("Tests: {}.", parts.join("; ")))
}
