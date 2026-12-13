//! `CppBaseMemo::clear`.

use crate::cpp_base_memo::CppBaseMemo;

impl CppBaseMemo {
    /// Forgets every class's bases, so the next ask reads its declarations again (fork `clearCppTypeAliasMemos`,
    /// cpp-type-aliases.ts:396-401).
    pub fn clear(&mut self) {
        self.by_class.get_mut().clear();
    }
}
