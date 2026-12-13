//! Bounded per-file names, biased toward definitions cut out of its source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderSymbols {
    pub shown: Vec<String>,
    pub omitted: usize,
}
