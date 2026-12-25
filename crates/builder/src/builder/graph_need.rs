use crate::GraphTarget;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum GraphNeed {
    Ready(Vec<String>),
    Prepare(GraphTarget, bool),
    Unread(String),
}
