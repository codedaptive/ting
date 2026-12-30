use crate::StoreError;
use crate::layer_file::LayerIdentity;

pub trait LayerIdentities {
    fn layer_identities(&self) -> Result<Vec<LayerIdentity>, StoreError>;
}
