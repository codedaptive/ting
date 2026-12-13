//! `field_filters_can_match`: the fork's `fieldFiltersCanMatch` (queries.ts:4455-4468).

use super::node_catalog::NodeCatalog;
use search_query::FieldFilters;

/// False when no node's name can pass the `name:` filters, or no node's file the `path:` ones, so that the search
/// answers nothing at once. A value is looked for in the newline-joined lowercased distinct names (or paths), as the
/// fork does, so true only means a match may exist.
pub fn field_filters_can_match(catalog: &NodeCatalog, filters: &FieldFilters) -> bool {
    let found =
        |values: &[String], joined: &str| values.iter().any(|v| joined.contains(v.as_str()));
    (filters.names.is_empty() || found(&filters.names, &catalog.lowered_names_joined))
        && (filters.paths.is_empty() || found(&filters.paths, &catalog.lowered_paths_joined))
}
