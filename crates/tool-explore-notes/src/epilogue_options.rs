//! Completeness candidates and ranked pointers sharing the response's remaining room.
#[derive(Clone, Debug)]
pub struct EpilogueOptions {
    pub room: i64,
    pub note_candidates: Vec<Vec<String>>,
    pub note_yields: bool,
    pub pointer_entries: Vec<String>,
    pub pointer_omitted: usize,
}
