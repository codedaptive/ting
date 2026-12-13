//! `OrphanEntry`: one added symbol with no callers found.

/// The fork's `OrphanEntry`: an added symbol with its node id, kind, file and `L<start>-L<end>` span.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OrphanEntry {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub path: String,
    pub span: String,
    /// The protocols or traits outside the index the symbol's type conforms to; `None` when there are none to name.
    pub external_conformances: Option<Vec<String>>,
}
