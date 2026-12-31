use std::path::Path;

use ::repo_state::SparseNotRead;
use ::store::StoreError;

pub(super) fn recorded_frameworks(recorded: Option<&str>, root: &Path) -> Result<Vec<String>, StoreError> {
    recorded.and_then(|value| serde_json::from_str(value).ok()).ok_or_else(|| StoreError::Unreadable {
        path: root.to_path_buf(),
        reason: SparseNotRead.to_string(),
    })
}
