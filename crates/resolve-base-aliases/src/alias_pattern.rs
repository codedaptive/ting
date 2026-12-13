//! `AliasPattern`: one `compilerOptions.paths` entry.

/// A single alias pattern from `compilerOptions.paths`.
#[derive(Debug, Clone, PartialEq)]
pub struct AliasPattern {
    /// The literal prefix before `*` (or the whole pattern when there is no `*`).
    pub prefix: String,
    /// The literal suffix after `*` (almost always empty).
    pub suffix: String,
    /// Whether the pattern contains a `*` wildcard.
    pub has_wildcard: bool,
    /// Replacement templates, in priority order. With a wildcard, the `*` in a replacement is filled with the
    /// captured part of the import path. Relative to the map's `base_url`.
    pub replacements: Vec<String>,
}
