use super::LayerView;
use crate::database::OverlayBase;

impl LayerView {
    pub fn stack(&self) -> &dyn OverlayBase {
        &*self.top
    }
}
