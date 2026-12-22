use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;

impl From<Box<LayeredStore>> for Arc<dyn OverlayBase> {
    fn from(base: Box<LayeredStore>) -> Self {
        Arc::<LayeredStore>::from(base)
    }
}
