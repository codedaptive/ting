//! `ExportWant`: what an importer asks of a module.

/// The export an import binds, as `find_exported_symbol` looks for it (the fork's `want` object).
#[derive(Debug, Clone, PartialEq)]
pub struct ExportWant {
    /// The default export (`import x from`, `require('m')`).
    pub is_default: bool,
    /// A member of the module through a namespace (`import * as ns`, then `ns.member`).
    pub is_namespace: bool,
    /// The exported name asked for (`default` for the default export).
    pub exported_name: String,
    /// For a namespace: the member, possibly dotted (`core.util.fn` through `export * as core`).
    pub member_name: Option<String>,
}
