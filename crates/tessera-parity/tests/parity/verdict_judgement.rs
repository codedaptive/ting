//! How one golden scenario verdict compares with the other side's transcript.

/// One verdict line of a fork golden scenario transcript (`<label>: yes|no`), judged against the other side:
/// equal, a different yes/no, not run (with the side's reason), or absent with no reason given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerdictJudgement {
    Equal,
    Different { golden: String, side: String },
    NotRun(String),
    Missing,
}
