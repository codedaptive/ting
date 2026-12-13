//! `Brackets::innermost`.

use crate::brackets::Brackets;

impl Brackets {
    /// The index of the innermost open bracket around offset `at` (fork `innermostBracket`, `:526-532`): the last
    /// bracket before it when that one opens, else the one around that.
    pub fn innermost(&self, code: &[u8], at: usize) -> Option<usize> {
        let k = self.first_from(at).checked_sub(1)?;
        if matches!(code[self.at[k]], b'(' | b'[' | b'{') {
            return Some(k);
        }
        self.parent[k]
    }
}
