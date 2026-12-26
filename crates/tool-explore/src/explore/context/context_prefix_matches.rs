//! Definition prefixes and rough stems are a separate candidate channel.
use ::shared::NodeKind;
use ::tool_support::project::IndexedProject;
use ::search::search::js_length;
use ::search::search::rank::SearchResult;
use ::search::search::scoring::stem_variants;
use std::collections::HashSet;
pub(super) fn context_prefix_matches(
    project: &IndexedProject,
    symbols: &[String],
    exact: &mut Vec<SearchResult>,
    limit: usize,
) -> Result<(), String> {
    let kinds = [
        NodeKind::Class,
        NodeKind::Interface,
        NodeKind::Struct,
        NodeKind::Union,
        NodeKind::Trait,
        NodeKind::Protocol,
        NodeKind::Enum,
        NodeKind::TypeAlias,
    ];
    let mut expanded = symbols.to_vec();
    let mut seen = symbols.iter().cloned().collect::<HashSet<_>>();
    for s in symbols {
        for v in stem_variants(s) {
            if seen.insert(v.clone()) {
                expanded.push(v);
            }
        }
    }
    for sym in expanded {
        let mut chars = sym.chars();
        let title = chars.next().map_or(String::new(), |first| {
            format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase())
        });
        if title == sym {
            continue;
        }
        let lower = title.to_lowercase();
        let mut matches = project
            .search_nodes(&title, &kinds, 30)?
            .into_iter()
            .filter(|r| r.node.name.to_lowercase().starts_with(&lower))
            .collect::<Vec<_>>();
        for r in &mut matches {
            r.score += 15.0
                + (10.0 - (js_length(&r.node.name) as f64 - js_length(&title) as f64) / 3.0)
                    .max(0.0);
        }
        matches.sort_by(|a, b| b.score.total_cmp(&a.score));
        for r in matches.into_iter().take(limit) {
            if !exact.iter().any(|e| e.node.id == r.node.id) {
                exact.push(r);
            }
        }
    }
    exact.sort_by(|a, b| b.score.total_cmp(&a.score));
    exact.truncate(limit.saturating_mul(3));
    Ok(())
}
