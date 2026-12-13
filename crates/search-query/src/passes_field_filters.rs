//! `passes_field_filters`: the fork's `passesFieldFilters` (queries.ts:252).

use crate::passes_name_filters;
use crate::FieldFilters;

/// Whether a row with this `name` and `file_path` passes: its lowercased path contains any `path:` value (or there
/// are none) and its name passes `passes_name_filters`.
pub fn passes_field_filters(name: &str, file_path: &str, filters: &FieldFilters) -> bool {
    if !filters.paths.is_empty() {
        let lowered = file_path.to_lowercase();
        if !filters.paths.iter().any(|p| lowered.contains(p.as_str())) {
            return false;
        }
    }
    passes_name_filters(name, filters)
}
