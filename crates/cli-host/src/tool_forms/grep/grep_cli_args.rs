#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct GrepCliArgs {
    pub pattern: String,
    pub in_prefix: Option<String>,
    pub fixed: bool,
    pub ignore_case: bool,
    pub strict: bool,
    pub json: bool,
    pub limit: Option<usize>,
    pub project_path: Option<String>,
}
