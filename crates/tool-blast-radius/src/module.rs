//! `Module`: the dependents of one directory, grouped for the report.

use super::Impacted;

/// The dependents the walk reached in one directory. Ting has no concept nodes, so a module is keyed by
/// directory and labelled from its symbols' names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    /// The label the report shows for the module.
    pub label: String,
    /// The directory that keys the module.
    pub key: String,
    /// The files of the module that hold a dependent, sorted.
    pub files: Vec<String>,
    /// The dependents in the module.
    pub symbols: Vec<Impacted>,
    /// Changed files whose walk reached a symbol of this module.
    pub from: Vec<String>,
}
