//! `OutsideFocus`: the dependents outside a session's focus.

use super::Module;

/// The dependents outside the focus of the session that asked, grouped as the report's modules are. Empty
/// (`count` 0) when the focus holds the whole index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideFocus {
    /// The focus, named as a sentence names it.
    pub dirs: String,
    /// The number of dependent symbols outside the focus (symbols, not modules).
    pub count: usize,
    /// The modules of the dependents outside the focus.
    pub modules: Vec<Module>,
}
