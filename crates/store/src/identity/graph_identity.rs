use sha2::{Digest, Sha256};

use super::GraphIdentityFields;

pub fn graph_identity(fields: &GraphIdentityFields) -> String {
    let mut hash = Sha256::new();
    for field in [
        fields.store_format.to_string().as_str(),
        &fields.extraction_version.to_string(),
        &fields.repository,
        &fields.commit,
        &fields.scope_digest,
        fields.parent.as_deref().unwrap_or_default(),
        &fields.outside_inputs_digest,
    ] {
        hash.update((field.len() as u64).to_be_bytes());
        hash.update(field.as_bytes());
    }
    format!("{:x}", hash.finalize())
}
