//! Done 6 (c): after the work lands, the base index's write touches only the landed files.
use std::collections::{BTreeMap, BTreeSet};

use crate::done::Assertion;

use super::restamped_paths;

/// Judges the base db after the landing's sync, from its file stamps `before` and `after` the sync (path ->
/// (indexed_at, content_hash)), the paths the landing changed, its head commit, and the base's metadata after.
/// "6c1": PASS when `indexed_at_commit` is `landed_head`: the write recorded the landed revision.
/// "6c2": PASS when the restamped paths (restamped_paths) are the landed paths, as sets; the evidence lists the extra
/// and the missing ones.
/// "6c3": PASS when `fold_in_under_way` is present and empty: a finished fold clears the row to "" and keeps it, so
/// an absent row means no fold ran, and a non-empty one is a fold left under way.
pub fn judge_fold(
    before: &BTreeMap<String, (String, String)>,
    after: &BTreeMap<String, (String, String)>,
    landed: &[String],
    landed_head: &str,
    meta_after: &BTreeMap<String, String>,
) -> Vec<Assertion> {
    let recorded = meta_after.get("indexed_at_commit").map_or("", String::as_str);
    let restamped = restamped_paths(before, after);
    let landed: BTreeSet<String> = landed.iter().cloned().collect();
    let (fold_done, fold_evidence) = match meta_after.get("fold_in_under_way") {
        None => (false, "fold_in_under_way absent: no fold ran".to_string()),
        Some(under_way) => (under_way.is_empty(), format!("fold_in_under_way {under_way:?}")),
    };
    vec![
        assertion("6c1", recorded == landed_head, format!("indexed_at_commit {recorded:?}, landed head {landed_head:?}")),
        assertion(
            "6c2",
            restamped == landed,
            format!(
                "{} paths restamped for {} landed; extra {:?}; missing {:?}",
                restamped.len(),
                landed.len(),
                restamped.difference(&landed).collect::<Vec<_>>(),
                landed.difference(&restamped).collect::<Vec<_>>()
            ),
        ),
        assertion("6c3", fold_done, fold_evidence),
    ]
}

fn assertion(id: &str, pass: bool, evidence: String) -> Assertion {
    Assertion { id: id.into(), pass, evidence, owner: "sync".into(), site: "crates/index/src/overlay/fold_in.rs:56".into() }
}
