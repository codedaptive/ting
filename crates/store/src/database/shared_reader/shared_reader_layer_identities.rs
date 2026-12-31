use super::shared_reader::SharedReader;
use crate::StoreError;
use crate::database::overlay::layer_identities::LayerIdentities;
use crate::layer_file::LayerIdentity;

impl LayerIdentities for SharedReader {
    fn layer_identities(&self) -> Result<Vec<LayerIdentity>, StoreError> {
        self.pick().layer_identities()
    }
}
