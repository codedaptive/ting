use super::layer_identities::LayerIdentities;
use crate::layer_file::LayerIdentity;
use crate::{LayeredStore, StoreError};

impl LayerIdentities for LayeredStore {
    fn layer_identities(&self) -> Result<Vec<LayerIdentity>, StoreError> {
        LayeredStore::layer_identities(self)
    }
}
