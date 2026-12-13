//! Merge lexical evidence with the store-owned dominant-file answer and multi-term corroboration.
use search::search::rank::SearchResult;
use search::search::scoring::{extract_search_terms, is_distinctive_identifier};
use shared::is_test_file;
use std::collections::HashSet;
use tool_support_project::IndexedProject;
pub(super) fn context_rerank(
    project: &IndexedProject,
    query: &str,
    symbols: &[String],
    exact: &[SearchResult],
    text: Vec<SearchResult>,
) -> Result<Vec<SearchResult>, String> {
    let mut results = exact.to_vec();
    for r in text {
        if let Some(old) = results.iter_mut().find(|e| e.node.id == r.node.id) {
            old.score = old.score.max(r.score);
        } else {
            results.push(r);
        }
    }
    let test = query.to_lowercase().contains("test") || query.to_lowercase().contains("spec");
    for r in &mut results {
        if !test && is_test_file(&r.node.file_path) {
            r.score *= 0.3;
        }
    }
    // Store owns all dominant-file filtering, floor, runner-up selection and memoization.
    if let Some(d) = project.graph().store().dominant_file().map_err(|e| e.to_string())? {
        if d.edge_count >= d.next_edge_count.saturating_mul(3) {
            if let Some((dir, _)) = d.file_path.rsplit_once('/').filter(|(dir, _)| !dir.is_empty()) {
                let prefix = format!("{dir}/");
                for r in &mut results {
                    if r.node.file_path.starts_with(&prefix) {
                        r.score += 25.0;
                    }
                }
            }
        }
    }
    let mut terms = extract_search_terms(query, true).into_iter().take(128).collect::<Vec<_>>();
    if terms.len() >= 2 {
        terms.sort_by_key(|t| std::cmp::Reverse(t.len()));
        let mut groups: Vec<Vec<String>> = Vec::new();
        let mut assigned = HashSet::new();
        for term in &terms {
            if !assigned.insert(term.clone()) {
                continue;
            }
            let mut group = vec![term.clone()];
            for other in &terms {
                if !assigned.contains(other) && (term.contains(other) || other.contains(term)) {
                    assigned.insert(other.clone());
                    group.push(other.clone());
                }
            }
            groups.push(group);
        }
        let exact_ids = exact.iter().map(|r| r.node.id.as_str()).collect::<HashSet<_>>();
        let distinctive = symbols
            .iter()
            .filter(|s| is_distinctive_identifier(s))
            .map(|s| s.to_lowercase())
            .collect::<HashSet<_>>();
        for r in &mut results {
            let name = r.node.name.to_lowercase();
            let dir = r.node.file_path.rsplit_once('/').map_or("", |(d, _)| d).to_lowercase();
            let hits = groups
                .iter()
                .filter(|g| g.iter().any(|t| name.contains(t) || dir.split('/').any(|s| s == t)))
                .count();
            if hits >= 2 {
                r.score *= 1.0 + hits as f64 * 0.5;
            } else if exact_ids.contains(r.node.id.as_str()) && distinctive.contains(&name) {
            } else if exact_ids.contains(r.node.id.as_str()) {
                r.score *= 0.3;
            } else {
                r.score *= 0.6;
            }
        }
    }
    results.sort_by(|a, b| b.score.total_cmp(&a.score));
    Ok(results)
}
