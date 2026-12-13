//! `SymbolsInAnswer`: Xiu's A2 answer, the symbols of one file.

use crate::symbol_answer::SymbolAnswer;

/// A file's symbols as A2 answers them: the file, its disk hash, whether it is stale, why it has no symbols when
/// Tessera does not index it, and its symbols. The file-level hash and stale flag cover every symbol.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolsInAnswer {
    pub file: String,
    pub hash: String,
    pub stale: bool,
    /// The plain-words reason a file Tessera does not index has no symbols (server spec rule 35); None for an
    /// indexed file.
    pub not_indexed: Option<String>,
    pub symbols: Vec<SymbolAnswer>,
}
