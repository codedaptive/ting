//! `SymbolId::parse`: an id string read back into its parts.

use crate::symbol_id::SymbolId;

impl SymbolId {
    /// Splits `id` at its first `::`, since a path never holds `::` and a qualified name may. None when `id` has no
    /// `::` or either side is empty.
    pub fn parse(id: &str) -> Option<SymbolId> {
        let (file, qualified_name) = id.split_once("::")?;
        if file.is_empty() || qualified_name.is_empty() {
            return None;
        }
        Some(SymbolId { file: file.into(), qualified_name: qualified_name.into() })
    }
}
