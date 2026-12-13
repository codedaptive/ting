//! `CppUsingMemo::clear`.

use crate::cpp_using_memo::CppUsingMemo;

impl CppUsingMemo {
    /// Forgets every file's `using`s and the project's namespace aliases, so the next ask reads the files again (fork
    /// `clearCppSupertypeMemos`, cpp-supertypes.ts:469-473, and `clearCppNamespaceMemos`, cpp-namespaces.ts:156-160).
    pub fn clear(&mut self) {
        self.records.get_mut().clear();
        *self.namespace_aliases.get_mut() = None;
    }
}
