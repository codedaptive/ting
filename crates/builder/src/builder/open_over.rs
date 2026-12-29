use std::path::Path;

use super::layer_open_mode::LayerOpenMode;
use ::store::registry::GenerationRecord;
use ::store::{LayeredStore, StoreError};

impl LayerOpenMode {
    pub(super) fn open_over(
        self,
        state_dir: &Path,
        current: &GenerationRecord,
        branches: &[String],
        on_chain_open: &dyn Fn(),
    ) -> Result<LayeredStore, StoreError> {
        let pins: Vec<(String, String)> = current.pins.iter().rev().cloned().zip(branches.iter().cloned()).collect();
        let below = self.open_pinned_chain(state_dir, &pins, on_chain_open)?;
        match self {
            Self::Waiting => LayeredStore::open_reader(&current.file, below),
            Self::Status => LayeredStore::open_status_reader(&current.file, below),
        }
    }
}
