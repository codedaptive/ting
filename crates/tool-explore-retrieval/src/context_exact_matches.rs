//! Exact and segment-seeded candidates, with co-located names boosted before the cut.
use crate::FindRelevantContextOptions;
use search::search::rank::SearchResult;
use std::collections::{HashMap, HashSet};
use tool_support_project::IndexedProject;
pub(super) fn context_exact_matches(
    project: &IndexedProject,
    symbols: &[String],
    opts: &FindRelevantContextOptions,
) -> Result<Vec<SearchResult>, String> {
    let mut exact =
        project.context_exact_matches(symbols, opts.ordinary_node_kinds(), opts.search_limit.saturating_mul(5))?;
    if !opts.seed_names.is_empty() {
        let seeds = project.context_exact_matches(
            &opts.seed_names,
            opts.ordinary_node_kinds(),
            opts.search_limit.saturating_mul(3),
        )?;
        let mut known = exact.iter().map(|r| r.node.id.clone()).collect::<HashSet<_>>();
        for mut r in seeds {
            if known.insert(r.node.id.clone()) {
                r.score *= 0.6;
                exact.push(r);
            }
        }
    }
    let mut counts: HashMap<String, HashSet<String>> = HashMap::new();
    for r in &exact {
        counts.entry(r.node.file_path.clone()).or_default().insert(r.node.name.to_lowercase());
    }
    for r in &mut exact {
        r.score += counts.get(&r.node.file_path).map_or(0, |s| s.len().saturating_sub(1)) as f64 * 20.0;
    }
    exact.sort_by(|a, b| b.score.total_cmp(&a.score));
    exact.truncate(opts.search_limit.saturating_mul(2));
    Ok(exact)
}
