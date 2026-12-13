use shared::Node;
use store_handle::Store;
use store_kit::StoreError;
use store_shadow::ShadowedReads;
use store_graph_adapter::native::OverlayBase;
use store_types::NameSubstringMatch;
use store_types::NameSubstringOptions;

/// `nodes_by_name_prefix` over the stack: at most `limit` nodes, by name, ties base rows first. The base is asked
/// for `limit` plus every base node row the overlay hides, so after those are dropped it still holds the first
/// `limit` it can show; the overlay for `limit`. Never fewer rows than one index holding the merged rows would answer.
pub fn merged_prefix_matches(
    shadow: &ShadowedReads,
    base: &dyn OverlayBase,
    overlay: &Store,
    prefix: &str,
    limit: usize,
) -> Result<Vec<Node>, StoreError> {
    let wanted = limit.saturating_add(shadow.nodes.len() + shadow.replaced.len());
    let mut nodes: Vec<Node> = base
        .nodes_by_name_prefix(prefix, wanted)?
        .into_iter()
        .filter(|node| !shadow.hides_node_row(&node.id))
        .collect();
    nodes.extend(overlay.nodes_by_name_prefix(prefix, limit)?);
    nodes.sort_by(|a, b| a.name.cmp(&b.name));
    nodes.truncate(limit);
    Ok(nodes)
}

/// `nodes_by_name_substring` over the stack: shorter names first, equal lengths base rows first, each layer's rows in
/// its own order, cut to `options.limit` (negative: no limit). The base is asked for the limit plus every base node
/// row the overlay hides, so it still holds the first rows it can show.
pub fn merged_substring_matches(
    shadow: &ShadowedReads,
    base: &dyn OverlayBase,
    overlay: &Store,
    substring: &str,
    options: &NameSubstringOptions,
) -> Result<Vec<NameSubstringMatch>, StoreError> {
    let hidden = i64::try_from(shadow.nodes.len() + shadow.replaced.len()).unwrap_or(i64::MAX);
    let base_options = NameSubstringOptions {
        limit: if options.limit < 0 { options.limit } else { options.limit.saturating_add(hidden) },
        ..options.clone()
    };
    let mut matches: Vec<NameSubstringMatch> = base
        .nodes_by_name_substring(substring, &base_options)?
        .into_iter()
        .filter(|hit| !shadow.hides_node_row(&hit.node.id))
        .collect();
    matches.extend(overlay.nodes_by_name_substring(substring, options)?);
    matches.sort_by_key(|hit| sqlite_length(&hit.node.name));
    if let Ok(limit) = usize::try_from(options.limit) {
        matches.truncate(limit);
    }
    Ok(matches)
}

/// SQLite's `length` of a text: Unicode scalars up to the first NUL, the length `Store::nodes_by_name_substring`
/// orders by.
fn sqlite_length(name: &str) -> usize {
    name.chars().take_while(|c| *c != '\0').count()
}

/// `(value, rows)` for each of `values` the stack holds at least once, in the order of `values` (the order
/// `value_counts` answers in): the `base` counts, less one for each value in `removed`, plus the `overlay` counts. A
/// value not in `values` is ignored, and a count that would go below zero stops at zero.
pub fn merged_value_counts<E: Copy + PartialEq>(
    values: &[E],
    base: Vec<(E, usize)>,
    removed: impl IntoIterator<Item = E>,
    overlay: Vec<(E, usize)>,
) -> Vec<(E, usize)> {
    let mut totals = vec![0usize; values.len()];
    let slot = |value: E| values.iter().position(|known| *known == value);
    for (value, count) in base {
        if let Some(at) = slot(value) {
            totals[at] += count;
        }
    }
    for value in removed {
        if let Some(at) = slot(value) {
            totals[at] = totals[at].saturating_sub(1);
        }
    }
    for (value, count) in overlay {
        if let Some(at) = slot(value) {
            totals[at] += count;
        }
    }
    values.iter().copied().zip(totals).filter(|(_, count)| *count > 0).collect()
}
