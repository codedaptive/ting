//! Camel-infix and compound candidates use the store's substring API, not tools-owned SQL.
use crate::context_substring_matches;
use search::search::js_length;
use search::search::rank::SearchResult;
use search::search::scoring::PathRelevanceQuery;
use shared::is_test_file;
use std::collections::HashSet;
use tool_support_project::IndexedProject;
pub(super) fn context_camel_matches(
    project: &IndexedProject,
    query: &str,
    symbols: &[String],
    results: &mut Vec<SearchResult>,
    limit: usize,
) -> Result<(), String> {
    let test = query.to_lowercase().contains("test") || query.to_lowercase().contains("spec");
    let path = PathRelevanceQuery::new(query, None);
    let deprioritized = project.deprioritized_paths();
    let mut known = results.iter().map(|r| r.node.id.clone()).collect::<HashSet<_>>();
    let mut searched = HashSet::new();
    let mut accumulated: Vec<(SearchResult, usize)> = Vec::new();
    for sym in symbols {
        let title = format!(
            "{}{}",
            sym.chars().next().map_or(String::new(), |c| c.to_uppercase().to_string()),
            sym.chars().skip(1).collect::<String>().to_lowercase()
        );
        if js_length(&title) < 3 || !searched.insert(title.to_lowercase()) {
            continue;
        }
        let key = title.to_lowercase();
        let mut candidates = Vec::new();
        for r in context_substring_matches(project, &title, true)? {
            let Some(idx) = r.node.name.to_lowercase().find(&key).filter(|&i| i > 0) else {
                continue;
            };
            if !r.node.name.as_bytes().get(idx).is_some_and(u8::is_ascii_uppercase)
                || !r.node.name.as_bytes().get(idx - 1).is_some_and(u8::is_ascii_alphabetic)
                || known.contains(&r.node.id)
                || (!test && is_test_file(&r.node.file_path))
            {
                continue;
            }
            let score = 8.0
                + (6.0 - (js_length(&r.node.name) as f64 - js_length(&title) as f64) / 4.0).max(0.0)
                + path.score(
                    &r.node.file_path,
                    deprioritized.as_ref().is_some_and(|matches| matches(&r.node.file_path)),
                ) as f64;
            candidates.push(SearchResult { node: r.node, score });
        }
        candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
        for r in candidates.into_iter().take(limit.div_ceil(2).saturating_mul(4)) {
            if let Some((_, n)) = accumulated.iter_mut().find(|(e, _)| e.node.id == r.node.id) {
                *n += 1;
            } else {
                accumulated.push((r, 1));
            }
        }
    }
    let mut camel = accumulated
        .into_iter()
        .map(|(mut r, n)| {
            r.score = r.score * (1 + n) as f64 + (n - 1) as f64 * 30.0;
            r
        })
        .collect::<Vec<_>>();
    camel.sort_by(|a, b| b.score.total_cmp(&a.score));
    for r in camel.into_iter().take(limit) {
        known.insert(r.node.id.clone());
        results.push(r);
    }
    if symbols.len() >= 2 {
        let mut compound: Vec<(::shared::Node, HashSet<String>)> = Vec::new();
        for sym in symbols {
            let title = format!(
                "{}{}",
                sym.chars().next().map_or(String::new(), |c| c.to_uppercase().to_string()),
                sym.chars().skip(1).collect::<String>().to_lowercase()
            );
            if js_length(&title) < 3 {
                continue;
            }
            for r in context_substring_matches(project, &title, false)? {
                if known.contains(&r.node.id) || (!test && is_test_file(&r.node.file_path)) {
                    continue;
                }
                if let Some((_, terms)) = compound.iter_mut().find(|(n, _)| n.id == r.node.id) {
                    terms.insert(title.clone());
                } else {
                    compound.push((r.node, HashSet::from([title.clone()])));
                }
            }
        }
        let mut compounds = compound
            .into_iter()
            .filter(|(_, terms)| terms.len() >= 2)
            .map(|(node, terms)| SearchResult {
                score: 10.0
                    + (terms.len() - 1) as f64 * 20.0
                    + path.score(
                        &node.file_path,
                        deprioritized.as_ref().is_some_and(|matches| matches(&node.file_path)),
                    ) as f64
                    + (6.0 - js_length(&node.name) as f64 / 8.0).max(0.0),
                node,
            })
            .collect::<Vec<_>>();
        compounds.sort_by(|a, b| b.score.total_cmp(&a.score));
        results.extend(compounds.into_iter().take(limit.div_ceil(2)));
    }
    Ok(())
}
