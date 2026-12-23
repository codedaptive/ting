use ::store::{StateRead, StoreError};

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn read_state<T>(
        &self,
        mut read: impl FnMut(&IndexedProject) -> Result<T, StoreError>,
    ) -> Result<StateRead<T>, StoreError> {
        self.graph().store().read_one_state(|store| {
            let _tests = ::store::FileReads::test_scope(store)?;
            let outcome = read(self);
            match self.graph().take_error() {
                Some(error) => Err(error),
                None => outcome,
            }
        })
    }
}
