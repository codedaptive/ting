use crate::database::now_millis::now_millis;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::search::new_content_epoch_suffix::new_content_epoch_suffix;
use crate::schema::CONTENT_EPOCH_KEY;

pub(super) fn content_epoch_sql() -> String {
    let content_epoch_key = CONTENT_EPOCH_KEY.replace('\'', "''");
    let content_revision_key = CONTENT_REVISION_KEY.replace('\'', "''");
    format!(
        "INSERT INTO project_metadata (key, value, updated_at) SELECT '{content_epoch_key}', value || '-{}', {} FROM project_metadata WHERE key = '{content_revision_key}' ON CONFLICT(key) DO NOTHING",
        new_content_epoch_suffix(),
        now_millis(),
    )
}
