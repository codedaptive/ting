//! `passes_name_filters`: the fork's `passesNameFilters` (queries.ts:246).

use crate::FieldFilters;

/// Whether `name`, lowercased, contains any of the `name:` values; true when there are none.
pub fn passes_name_filters(name: &str, filters: &FieldFilters) -> bool {
    if filters.names.is_empty() {
        return true;
    }
    let lowered = name.to_lowercase();
    filters.names.iter().any(|n| lowered.contains(n.as_str()))
}
