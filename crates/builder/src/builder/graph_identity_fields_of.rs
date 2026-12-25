use crate::GraphTarget;
use ::index::EXTRACTION_VERSION;
use ::store::identity::GraphIdentityFields;
use ::store::schema::STORE_SCHEMA_VERSION;

pub(super) fn graph_identity_fields_of(target: &GraphTarget, outside_inputs_digest: &str) -> GraphIdentityFields {
    GraphIdentityFields {
        store_format: STORE_SCHEMA_VERSION,
        extraction_version: EXTRACTION_VERSION,
        repository: target.repository.clone(),
        commit: target.commit.clone(),
        scope_digest: target.scope_digest.clone(),
        parent: target.parent.clone(),
        outside_inputs_digest: outside_inputs_digest.into(),
    }
}
