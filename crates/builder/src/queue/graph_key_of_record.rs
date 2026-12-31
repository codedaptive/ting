use super::GraphKey;
use ::store::registry::GraphRecord;

impl GraphKey {
    pub fn of_record(record: &GraphRecord) -> GraphKey {
        GraphKey {
            repository: record.repository.clone(),
            commit: record.commit.clone(),
            parent: record.parent.clone(),
            scope_digest: record.scope_digest.clone(),
        }
    }
}
