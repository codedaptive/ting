use super::layer_origin::LayerOrigin;
use crate::identity::RecordedIdentity;

impl LayerOrigin {
    pub(in crate::database) fn recorded(
        record: Option<&RecordedIdentity>,
        previous: Option<LayerOrigin>,
    ) -> Option<LayerOrigin> {
        match record? {
            RecordedIdentity::Own { generation, .. } => Some(LayerOrigin::Own {
                generation: generation.generation,
            }),
            RecordedIdentity::Graph { identity, .. } => Some(LayerOrigin::Graph {
                branch: match previous {
                    Some(LayerOrigin::Graph { branch, identity: kept }) if kept == *identity => {
                        branch
                    }
                    _ => None,
                },
                identity: identity.clone(),
            }),
        }
    }
}
