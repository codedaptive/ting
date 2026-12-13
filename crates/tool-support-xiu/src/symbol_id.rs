//! `SymbolId`: the id Xiu's answers give a symbol.

/// A symbol's id, written `<repo-relative path>::<stored qualified_name>` (server spec rule 34). Stored qualified
/// names join their parts with `::` (`Widget::work`), so the Xiu contract's `pkg/mod.py::Class.method` example reads
/// `pkg/mod.py::Class::method`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolId {
    pub file: String,
    pub qualified_name: String,
}
