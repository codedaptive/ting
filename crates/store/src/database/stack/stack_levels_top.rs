use std::sync::Arc;

use super::StackLevels;
use crate::database::OverlayBase;

impl StackLevels {
    pub(in crate::database) fn top(&self) -> Arc<dyn OverlayBase> {
        match self.above.last() {
            Some(layer) => layer.clone(),
            None => self.bottom.clone(),
        }
    }
}
