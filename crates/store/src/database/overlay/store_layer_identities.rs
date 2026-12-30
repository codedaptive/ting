use super::layer_identities::LayerIdentities;
use crate::layer_file::LayerIdentity;
use crate::{Store, StoreError};

impl LayerIdentities for Store {
    fn layer_identities(&self) -> Result<Vec<LayerIdentity>, StoreError> {
        match &self.layer {
            Some(layer) => layer.layer_identities(),
            None => Ok(vec![LayerIdentity {
                recorded: self.recorded_identity()?,
                content_revision: self.content_revision()?,
            }]),
        }
    }
}
