//! `AliasMap`: a project's import-path aliases.

use super::alias_pattern::AliasPattern;

/// The aliases of one tsconfig/jsconfig, with its `extends` chain folded in.
#[derive(Debug, Clone, PartialEq)]
pub struct AliasMap {
    /// The directory `paths` targets are rooted at, project-relative (`""` is the root); it may start with `../`
    /// when the config points outside the project.
    pub base_url: String,
    /// Whether the config (or one it extends) sets `compilerOptions.baseUrl`: a non-relative specifier is then also
    /// read from `base_url`, after `paths`, the way tsc reads it.
    pub declares_base_url: bool,
    /// Patterns by specificity: longer prefix first, then literal before wildcard. Empty for a config that sets
    /// only `baseUrl`.
    pub patterns: Vec<AliasPattern>,
    /// The project root the map was loaded under, against which a target that climbs out with `../` and comes back
    /// is re-rooted. `None` when the context knows no root: an escaping target is then dropped.
    pub project_root: Option<std::path::PathBuf>,
}
