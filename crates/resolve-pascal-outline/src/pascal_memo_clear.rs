//! `PascalMemo::clear`.

use crate::pascal_memo::PascalMemo;

impl PascalMemo {
    /// Forgets every index and answer, so the next reference reads the files again (the fork's
    /// `clearPascalScopeMemos`, pascal-scope.ts:688-691).
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
