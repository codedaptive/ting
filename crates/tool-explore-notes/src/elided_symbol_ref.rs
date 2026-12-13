//! A definition name and location used to name a source gap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElidedSymbolRef {
    pub name: String,
    pub kind: String,
    pub start_line: u32,
}
