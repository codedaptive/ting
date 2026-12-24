use super::layer_origin::LayerOrigin;
use crate::identity::RecordedIdentity;

impl LayerOrigin {
    pub(in crate::database) fn recorded(record: Option<&RecordedIdentity>) -> Option<LayerOrigin> {
        match record? {
            RecordedIdentity::Own { generation, .. } => Some(LayerOrigin::Own {
                generation: generation.generation,
            }),
            RecordedIdentity::Graph { .. } => None,
        }
    }
}
