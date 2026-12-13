//! `Display for SymbolId`: an id written as its string.

use crate::symbol_id::SymbolId;
use std::fmt;

impl fmt::Display for SymbolId {
    /// Writes `{file}::{qualified_name}`, the form `SymbolId::parse` reads.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}::{}", self.file, self.qualified_name)
    }
}
