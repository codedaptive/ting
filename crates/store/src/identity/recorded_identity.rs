use super::{GraphIdentityFields, OwnGeneration, OwnGenerationInputs};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordedIdentity {
    Graph { identity: String, fields: GraphIdentityFields },
    Own { generation: OwnGeneration, inputs: OwnGenerationInputs },
}
