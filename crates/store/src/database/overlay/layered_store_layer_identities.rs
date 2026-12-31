use crate::layer_file::{LayerFileReads, LayerIdentity};
use crate::{LayeredStore, StoreError};

impl LayeredStore {
    pub fn layer_identities(&self) -> Result<Vec<LayerIdentity>, StoreError> {
        let mut identities = vec![LayerFileReads::layer_identity(self)?];
        identities.extend(self.base.layer_identities()?);
        Ok(identities)
    }
}
