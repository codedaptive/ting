use super::put_newest::put_newest;
use super::{BranchNewest, Registry};
use crate::StoreError;

impl Registry {
    pub fn set_branch_newest(&self, newest: &BranchNewest) -> Result<(), StoreError> {
        self.transaction(|rows| put_newest(rows, newest))
    }
}
