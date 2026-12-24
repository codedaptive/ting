use store::location::KeptReason;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct TingRemoval {
    pub(crate) kept: Vec<(String, KeptReason)>,
    pub(crate) unlinked: Vec<String>,
}
