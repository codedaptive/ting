use crate::identity::RecordedIdentity;
use crate::layer_file::LayerBelow;
use crate::IndexCompletion;

pub(in crate::database) struct StoreFileRecord {
    pub(in crate::database) recorded: Option<RecordedIdentity>,
    pub(in crate::database) layers_below: Vec<LayerBelow>,
    pub(in crate::database) completion: IndexCompletion,
}
