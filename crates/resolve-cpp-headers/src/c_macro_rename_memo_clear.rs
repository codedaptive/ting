//! `CMacroRenameMemo::clear`.

use crate::c_macro_rename_memo::CMacroRenameMemo;

impl CMacroRenameMemo {
    /// Forgets the header pass, every source file's names and every answer, so the next ask reads them again (fork
    /// `clearCMacroRenames`, c-macro-renames.ts:33-35).
    pub fn clear(&mut self) {
        *self.headers.get_mut() = None;
        self.sources.get_mut().clear();
        self.answers.get_mut().clear();
    }
}
