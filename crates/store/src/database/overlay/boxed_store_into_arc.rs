use std::sync::Arc;

use crate::database::base::store::Store;
use super::overlay_base::OverlayBase;

impl From<Box<Store>> for Arc<dyn OverlayBase> {
    fn from(base: Box<Store>) -> Self {
        Arc::<Store>::from(base)
    }
}
