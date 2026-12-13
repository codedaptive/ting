//! `field_filters_of`: the fork's `fieldFiltersOf` (queries.ts:238).

use crate::FieldFilters;
use crate::ParsedQuery;

/// The query's `path:`/`name:` filters with each value lowercased (Unicode folding, as JavaScript's
/// `toLowerCase`), or None when it has neither.
pub fn field_filters_of(parsed: &ParsedQuery) -> Option<FieldFilters> {
    if parsed.path_filters.is_empty() && parsed.name_filters.is_empty() {
        return None;
    }
    Some(FieldFilters {
        paths: parsed
            .path_filters
            .iter()
            .map(|p| p.to_lowercase())
            .collect(),
        names: parsed
            .name_filters
            .iter()
            .map(|n| n.to_lowercase())
            .collect(),
    })
}
