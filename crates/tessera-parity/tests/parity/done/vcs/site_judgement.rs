//! Done 9's judgement of the source sites, with the lists it does not judge.
use crate::done::Assertion;

/// The source check's result: assertion 9a and the report lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteJudgement {
    /// 9a: PASS when no production site asks version control outside ccvcslib.
    pub assertion: Assertion,
    /// Production `.git` sites site_classes.tsv lists as name tests on a path: `path:line: text (<reason>; <why>)`.
    pub name_filters: Vec<String>,
    /// Sites in test code: `path:line <reason>: text`.
    pub tests: Vec<String>,
    /// Sites in build scripts: `path:line <reason>: text`.
    pub builds: Vec<String>,
    /// Class rows that matched no site: `<path> <needle>`, so the data file can be pruned.
    pub stale: Vec<String>,
}
