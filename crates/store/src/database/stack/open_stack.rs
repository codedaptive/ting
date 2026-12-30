use std::sync::Arc;

use super::{open_stack_levels, StackLayer, StackOpen};
use crate::database::{OverlayBase, StoreError};
use crate::registry::Registry;

impl Registry {
    pub fn open_stack(
        &self,
        layers: &[StackLayer],
        how: StackOpen,
    ) -> Result<Arc<dyn OverlayBase>, StoreError> {
        Ok(open_stack_levels(self, layers, how)?.top())
    }
}
