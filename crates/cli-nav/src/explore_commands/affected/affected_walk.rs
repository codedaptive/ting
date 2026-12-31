//! `AffectedWalk`: what the affected command's walk from the changed files found.
//! No sibling test: a plain type. `zut_collect_affected_tests` (collect_affected_tests_tests.rs) proves the values
//! `collect_affected_tests` fills in.

/// The tests the walk reached, how far it went, which of them it reached only through uncertain edges and whether
/// the depth stopped it (SPEC-ting-server rules 46, 48 and 49).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct AffectedWalk {
    /// The test files reached, sorted: the changed files that are tests and the dependents that are.
    pub tests: Vec<String>,
    /// Declared levels of the listed tests. A path-only test has no entry.
    pub levels: std::collections::BTreeMap<String, String>,
    /// How many distinct dependents the walk met.
    pub traversed: usize,
    /// The entries of `tests` that no path of certain steps reaches within the depth, sorted: rule 49's
    /// `[reached only through uncertain edges]`.
    pub uncertain: Vec<String>,
    /// Whether the depth stopped the walk at a file with a dependent it had not visited: rule 46's `cut-short`.
    pub cut_short: bool,
}
