use ::store::{StateRead, StoreError};

use super::IndexedProject;
use crate::completeness::{counted_value, split_counted};

impl IndexedProject {
    pub fn read_state_counted<T>(
        &self,
        mut read: impl FnMut(&IndexedProject) -> Result<T, StoreError>,
    ) -> Result<(StateRead<T>, usize), StoreError> {
        self.read_state(|p| Ok(counted_value(p.graph().store(), read(p)?))).map(split_counted)
    }
}
