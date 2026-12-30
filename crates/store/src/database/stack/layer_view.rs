use std::sync::Arc;

use super::view_lease::ViewLease;
use super::StackLevels;
use crate::database::OverlayBase;
use crate::registry::View;

pub struct LayerView {
    pub(super) levels: StackLevels,
    pub(super) top: Arc<dyn OverlayBase>,
    pub(super) view: View,
    pub(super) _lease: ViewLease,
}
