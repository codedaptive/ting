/// Port of grep-core.ts `GrepOptions`.
#[derive(Debug, Clone)]
pub struct GrepOptions {
    pub in_prefix: Option<String>,
    pub fixed: bool,
    pub ignore_case: bool,
    pub max_hits: usize,
    pub strict: bool,
    pub focus: Option<Vec<String>>,
}
