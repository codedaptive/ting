//! `NodeCatalog::from_rows`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::node_catalog::NodeCatalog;
use ::graph_data::CatalogNode;

impl NodeCatalog {
    /// The catalog of `rows`, which are in row order, and the segment vocabulary `segment_vocab`, both read at
    /// `revision`, with every lookup built.
    pub(super) fn from_rows(
        rows: Vec<CatalogNode>,
        segment_vocab: BTreeMap<String, Vec<String>>,
        revision: Option<u64>,
    ) -> NodeCatalog {
        let mut by_id = HashMap::with_capacity(rows.len());
        let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
        let mut by_lower_name: HashMap<String, Vec<usize>> = HashMap::new();
        let mut paths = BTreeSet::new();
        let mut qualified = BTreeSet::new();
        for (at, row) in rows.iter().enumerate() {
            by_id.insert(row.id.clone(), at);
            by_name.entry(row.name.clone()).or_default().push(at);
            by_lower_name
                .entry(row.name.to_ascii_lowercase())
                .or_default()
                .push(at);
            paths.insert(row.file_path.as_str());
            qualified.insert(row.qualified_name.as_str());
        }
        let mut names: Vec<String> = by_name.keys().cloned().collect();
        names.sort_unstable();
        let lowered_names: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
        let lowered_names_joined = joined(lowered_names.iter().map(String::as_str));
        let lowered_paths: Vec<String> = paths.iter().map(|p| p.to_lowercase()).collect();
        let lowered_paths_joined = joined(lowered_paths.iter().map(String::as_str));
        let runs: BTreeSet<String> = qualified
            .iter()
            .flat_map(|q| {
                q.to_lowercase()
                    .split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit())
                    .filter(|run| !run.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect();
        let qualified_runs_joined = joined(runs.iter().map(String::as_str));
        NodeCatalog {
            segment_vocab,
            revision,
            rows,
            by_id,
            by_name,
            by_lower_name,
            names,
            lowered_names,
            lowered_names_joined,
            lowered_paths_joined,
            qualified_runs_joined,
        }
    }
}

/// Each item followed by a newline, so that a value without one is found in the result exactly when it is inside
/// one item.
fn joined<'a>(items: impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(item);
        out.push('\n');
    }
    out
}
