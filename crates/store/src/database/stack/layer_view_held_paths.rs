use std::collections::BTreeSet;

use super::visible_held::visible_held;
use super::LayerView;
use crate::database::index_state::read_settled::read_settled;
use crate::database::{StateRead, StoreError};

impl LayerView {
    pub fn held_paths(&self) -> Result<StateRead<Vec<BTreeSet<String>>>, StoreError> {
        read_settled(
            || self.top.layer_stamps(),
            || {
                let mut held = Vec::with_capacity(self.levels.above.len() + 1);
                for layer in self.levels.above.iter().rev() {
                    held.push(layer.held_paths()?);
                }
                held.push(self.levels.bottom.held_paths()?);
                Ok(visible_held(held))
            },
        )
    }
}
