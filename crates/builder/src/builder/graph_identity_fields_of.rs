use crate::GraphKey;
use ::index::EXTRACTION_VERSION;
use ::store::identity::GraphIdentityFields;
use ::store::schema::STORE_SCHEMA_VERSION;

pub(super) fn graph_identity_fields_of(key: &GraphKey, outside_inputs_digest: &str) -> GraphIdentityFields {
    GraphIdentityFields {
        store_format: STORE_SCHEMA_VERSION,
        extraction_version: EXTRACTION_VERSION,
        repository: key.repository.clone(),
        commit: key.commit.clone(),
        scope_digest: key.scope_digest.clone(),
        parent: key.parent.clone(),
        outside_inputs_digest: outside_inputs_digest.into(),
    }
}
