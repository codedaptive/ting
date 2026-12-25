use crate::GraphTarget;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum GraphNeed {
    Ready,
    Prepare(GraphTarget, bool),
}
