//! One query-time runtime dispatch site, without any claim of a static edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryMatch {
    pub form: String,
    pub label: String,
    pub snippet: String,
    pub line: u32,
    pub key: Option<String>,
    pub key_is_type: Option<bool>,
    pub more_sites: Option<usize>,
}
