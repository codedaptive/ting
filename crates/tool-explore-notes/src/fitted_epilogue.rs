//! Only the completeness and pointer blocks that fit the final remaining envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FittedEpilogue {
    pub note: Vec<String>,
    pub pointers: Vec<String>,
    pub room: i64,
}
