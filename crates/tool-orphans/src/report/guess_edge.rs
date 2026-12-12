#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuessEdge {
    pub source: String,
    pub source_name: String,
    pub source_path: String,
    pub line: u32,
    pub kind: String,
    pub type_qualified: bool,
    pub resolved_by: Option<String>,
    pub confidence: Option<f64>,
}
