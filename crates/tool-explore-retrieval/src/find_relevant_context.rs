//! Hybrid retrieval in the pinned channel order, followed by bounded graph expansion.
use crate::{
    context_camel_matches, context_exact_matches, context_prefix_matches, context_rerank, context_special_matches,
    context_text_matches, expand_context, extract_symbols_from_query, resolve_context_imports,
    FindRelevantContextOptions, RelevantContext,
};
use graph::graph::traversal::Subgraph;
use search::search::scoring::{extract_search_terms, is_distinctive_identifier};
use std::collections::HashSet;
use tool_support_project::IndexedProject;
pub fn find_relevant_context(
    project: &IndexedProject,
    query: &str,
    opts: &FindRelevantContextOptions,
) -> Result<RelevantContext, String> {
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    if query.trim().is_empty() || opts.search_limit == 0 || opts.max_nodes == 0 {
        return Ok(RelevantContext { subgraph: Subgraph::default(), low_confidence: false });
    }
    let mut options = opts.clone();
    if options.seed_names.is_empty() {
        options.seed_names = project.context_segment_seeds(query)?;
    }
    let opts = &options;
    let symbols =
        extract_symbols_from_query(query).map_err(|e| e.to_string())?.into_iter().take(64).collect::<Vec<_>>();
    let special = context_special_matches(project, query, opts.node_kinds.as_deref())?;
    let mut exact = context_exact_matches(project, &symbols, opts)?;
    context_prefix_matches(project, &symbols, &mut exact, opts.search_limit)?;
    let text = context_text_matches(project, query, &special.members, opts)?;
    let mut results = context_rerank(project, query, &symbols, &exact, text)?;
    context_camel_matches(project, query, &symbols, &mut results, opts.search_limit)?;
    results.sort_by(|a, b| b.score.total_cmp(&a.score));
    results.truncate(opts.search_limit.saturating_mul(3));
    results.retain(|r| r.score >= opts.min_score);
    let mut results = resolve_context_imports(project, results);
    if !special.files.is_empty() {
        let ids = special.files.iter().map(|r| r.node.id.clone()).collect::<HashSet<_>>();
        results.retain(|r| !ids.contains(&r.node.id));
        let mut files = special.files;
        files.extend(results);
        results = files;
    }
    let copy_ids = special.copybooks.iter().map(|r| r.node.id.clone()).collect::<HashSet<_>>();
    let mut leaf = Vec::new();
    if !special.copybooks.is_empty() {
        let matched = results.iter().map(|r| r.node.id.clone()).collect::<HashSet<_>>();
        let others = results.into_iter().filter(|r| !copy_ids.contains(&r.node.id)).collect::<Vec<_>>();
        let files = others.iter().map(|r| r.node.file_path.clone()).collect::<HashSet<_>>();
        let mut ordered = special.copybooks;
        ordered.sort_by_key(|r| {
            if r.node.kind != ::shared::NodeKind::Import {
                0
            } else if files.contains(&r.node.file_path) {
                1
            } else {
                2
            }
        });
        if !others.is_empty() {
            ordered.truncate(opts.search_limit.div_ceil(2));
        }
        for r in &ordered {
            if !matched.contains(&r.node.id) {
                leaf.push(r.node.id.clone());
            }
        }
        ordered.extend(others);
        results = ordered;
    }
    results.truncate(opts.search_limit);
    let terms = extract_search_terms(query, false).into_iter().filter(|t| t.len() >= 3).collect::<Vec<_>>();
    let distinctive =
        symbols.iter().filter(|s| is_distinctive_identifier(s)).map(|s| s.to_lowercase()).collect::<HashSet<_>>();
    let strong = results.iter().any(|r| {
        if copy_ids.contains(&r.node.id) || distinctive.contains(&r.node.name.to_lowercase()) {
            return true;
        }
        let name = r.node.name.to_lowercase();
        let dir = r.node.file_path.rsplit_once('/').map_or("", |(d, _)| d).to_lowercase();
        terms.iter().filter(|t| name.contains(t.as_str()) || dir.split('/').any(|s| s == t.as_str())).count() >= 2
    });
    let low_confidence = terms.len() >= 2 && !results.is_empty() && !strong;
    let mut opts = opts.clone();
    let lower = query.to_lowercase();
    opts.is_test_query = lower.contains("test") || lower.contains("spec");
    let entries = results.into_iter().map(|r| r.node).collect::<Vec<_>>();
    let subgraph = expand_context(project.graph(), &entries, &leaf, &opts);
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    Ok(RelevantContext { subgraph, low_confidence })
}
