//! `CppTemplateMemo::clear`.

use crate::cpp_template_memo::CppTemplateMemo;

impl CppTemplateMemo {
    /// Forgets every declaration's parameters, so the next ask reads its file again (fork `clearCppTypeAliasMemos`,
    /// cpp-type-aliases.ts:396-401).
    pub fn clear(&mut self) {
        self.by_node.get_mut().clear();
    }
}
