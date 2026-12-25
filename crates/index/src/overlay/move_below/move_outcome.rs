use super::MoveWork;

#[derive(Debug, PartialEq)]
pub(crate) enum MoveOutcome {
    Current,
    BuildAgain,
    Recorded,
    Reached(MoveWork),
}
