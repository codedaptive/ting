use super::read_identity::read_identity;
use super::{Store, StoreError};
use crate::identity::RecordedIdentity;

impl Store {
    pub fn recorded_identity(&self) -> Result<Option<RecordedIdentity>, StoreError> {
        read_identity(self.rows().as_ref(), self.path())
    }
}
