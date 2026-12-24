#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProjectArgs {
    List { json: bool },
    Register,
    Remove(String),
    Help(String),
    Fail(String),
}
