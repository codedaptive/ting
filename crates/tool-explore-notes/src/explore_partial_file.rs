//! A final source section with some intended source still undelivered.
use crate::ExploreWantedSpan;
#[derive(Clone, Debug, PartialEq)]
pub struct ExplorePartialFile {
    pub file_path: String,
    pub elided: Vec<ExploreWantedSpan>,
}
