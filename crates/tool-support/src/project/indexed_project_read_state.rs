//! `IndexedProject::read_state`: run a read of the project wholly within one state of its index.
//! No sibling test: it needs a real store whose stamps move. `zit_index_state_read_retries_after_a_write` and
//! `zit_index_state_unsettled_has_no_rows` (crates/tessera/tests/tools/tool_index_state.rs) prove it.

use ::store::{StateRead, StoreError};

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Run `read` on this project so every row it uses comes from one state of the index (SPEC-codegraph-server rule
    /// 54), through the graph's store's `read_one_state`; `read` may run up to `STATE_READ_TRIES` times. A try whose
    /// reads went through the graph and met a store error (its error slot, `take_error`) has that error as its
    /// outcome, so a store error on a try a write moved is tried again, and on a settled try it is returned.
    pub fn read_state<T>(
        &self,
        mut read: impl FnMut(&IndexedProject) -> Result<T, StoreError>,
    ) -> Result<StateRead<T>, StoreError> {
        self.graph().store().read_one_state(|store| {
            let _tests = store.test_scope()?;
            let outcome = read(self);
            match self.graph().take_error() {
                Some(error) => Err(error),
                None => outcome,
            }
        })
    }
}
