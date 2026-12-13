//! `Brackets::index_at`.

use crate::brackets::Brackets;

impl Brackets {
    /// The index of the bracket at offset `at` (fork `bracketIndexAt`, `:520-524`).
    pub fn index_at(&self, at: usize) -> Option<usize> {
        let k = self.first_from(at);
        (self.at.get(k) == Some(&at)).then_some(k)
    }
}
