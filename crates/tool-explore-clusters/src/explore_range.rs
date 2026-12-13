//! A definition, edge line or explicit line anchor participating in clustered source selection.
#[derive(Clone)]
pub(crate) struct ExploreRange {
    pub start: u32,
    pub end: u32,
    pub name: String,
    pub kind: String,
    pub importance: f64,
    pub spine: bool,
    pub spine_call_line: Option<u32>,
    pub qualified_name: Option<String>,
    pub named: bool,
    pub definition: bool,
}
