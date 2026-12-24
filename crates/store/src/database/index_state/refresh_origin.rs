use std::sync::PoisonError;

use super::layer_origin::LayerOrigin;
use crate::database::base::store::Store;
use crate::identity::RecordedIdentity;

impl Store {
    pub(in crate::database) fn refresh_origin(&self, record: Option<&RecordedIdentity>) {
        let mut origin = self.origin.lock().unwrap_or_else(PoisonError::into_inner);
        *origin = LayerOrigin::recorded(record, origin.take());
    }
}
