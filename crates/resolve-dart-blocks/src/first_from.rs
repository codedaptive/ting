//! `Brackets::first_from`.

use crate::brackets::Brackets;

impl Brackets {
    /// The index of the first bracket at or after offset `from` (fork `firstBracketFrom`, `:508-518`).
    pub fn first_from(&self, from: usize) -> usize {
        self.at.partition_point(|&at| at < from)
    }
}
