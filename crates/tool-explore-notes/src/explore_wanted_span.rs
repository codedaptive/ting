//! One symbol a source section intended to deliver, before its size cuts.
#[derive(Clone, Debug, PartialEq)]
pub struct ExploreWantedSpan {
    pub name: String,
    /// A node kind, edge kind or explicit anchored range, as the source planner names it.
    pub kind: String,
    pub start: u32,
    pub end: u32,
    pub importance: f64,
    pub spine: bool,
    pub qualified_name: Option<String>,
}
