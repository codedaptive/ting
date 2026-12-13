//! `CppMacroMemo::clear`.

use crate::cpp_macro_memo::CppMacroMemo;

impl CppMacroMemo {
    /// Forgets every file and walk read (fork `clearCppMacroVisibility`, cpp-macro-visibility.ts:63-65).
    pub fn clear(&mut self) {
        self.summaries.get_mut().clear();
        self.includes.get_mut().clear();
        *self.by_basename.get_mut() = None;
        self.watched.get_mut().clear();
    }
}
