#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BuildAsk {
    pub(super) project_path: String,
    pub(super) anchor_root: Option<String>,
    pub(super) folder: Option<String>,
    pub(super) open: bool,
}
