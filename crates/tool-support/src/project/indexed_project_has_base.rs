//! `IndexedProject::has_base`: whether the project is an overlay over a base stack.
//! No sibling test: its true case needs an open overlay. The Xiu Part B integration tests read it on a plain index
//! through B2 (crates/ccting/tests/tools/xiu_reachable.rs, `zit_xiu_reachable_*`).

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// True on an overlay opened over its base stack (`open_overlay`), false on a plain index (`open`).
    pub fn has_base(&self) -> bool {
        self.base.is_some()
    }
}
