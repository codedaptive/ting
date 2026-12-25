use ::store::identity::{IdentityRecord, OwnGeneration, OwnGenerationInputs};
use ::store::layer_file::LayerBelow;
use ::store::registry::{GraphRecord, OwnLayerKey};

pub(super) fn own_generation_record(
    key: &OwnLayerKey,
    generation: u64,
    inputs: OwnGenerationInputs,
    pins: &[(&str, &GraphRecord)],
) -> IdentityRecord {
    IdentityRecord::Own {
        generation: OwnGeneration {
            folder: key.folder.clone(),
            index_folder: key.index_folder.clone(),
            generation,
        },
        inputs,
        layers_below: (1..)
            .zip(pins)
            .map(|(depth, (identity, graph))| LayerBelow {
                depth,
                identity: (*identity).to_owned(),
                commit: graph.commit.clone(),
                scope_digest: graph.scope_digest.clone(),
            })
            .collect(),
    }
}
