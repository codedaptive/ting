use std::collections::HashSet;

/// Port of grep-core.ts `PathChecks`: paths with stale spans and languages attributed by line only.
#[derive(Debug, Default)]
pub(crate) struct PathChecks {
    pub changed: HashSet<String>,
    pub line_only: HashSet<String>,
}
