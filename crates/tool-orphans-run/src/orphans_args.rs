//! `OrphansArgs`: one orphans call's inputs once their types are checked.

/// The inputs `run_orphans` reads (fork index.ts `runOrphans`'s options), each as the call gave it; `None` is absent
/// (a JSON null included). Their values are checked by `run_orphans`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OrphansArgs {
    /// Git ref whose merge base with HEAD the additions are counted from; required.
    pub base: Option<String>,
    /// `text` or `json`; absent is text.
    pub format: Option<String>,
}
