//! `FieldFilters`: a query's `path:` and `name:` filters, ready to test rows with (the fork's queries.ts:232).

/// Lowercased `path:` and `name:` values. A row passes when its lowercased file path contains any path value AND
/// its lowercased name contains any name value; each value is a literal substring, so `%` and `_` are plain.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldFilters {
    pub paths: Vec<String>,
    pub names: Vec<String>,
}
