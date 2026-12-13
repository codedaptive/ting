//! `CppIncluderMemo::clear`.

use crate::cpp_includer_memo::CppIncluderMemo;

impl CppIncluderMemo {
    /// Forgets every include read, so the next ask reads them again (fork `clearCppIncluderMemos`, cpp-includers.ts:46-48).
    pub fn clear(&mut self) {
        *self.by_name.get_mut() = None;
        self.targets.get_mut().clear();
        self.includers.get_mut().clear();
    }
}
