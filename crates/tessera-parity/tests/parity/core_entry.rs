//! One entry of a core answer (ADR 0029): a symbol, the file it is in and its line.

/// What a core answer (definition, callers, callees, reach) shows for one symbol. Two answers match when their
/// entry sets are equal, whatever else their text says. Ordered by symbol, file, then line, so a list of entries
/// prints the same way every run.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CoreEntry {
    pub symbol: String,
    pub file: String,
    pub line: u32,
}
