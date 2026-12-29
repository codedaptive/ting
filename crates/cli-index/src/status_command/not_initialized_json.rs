use serde_json::{json, Value};
use std::path::Path;

pub(super) fn not_initialized_json(project: &Path, index_path: &Path) -> Value {
    json!({
        "initialized": false,
        "version": env!("CARGO_PKG_VERSION"),
        "projectPath": project.display().to_string(),
        "indexPath": index_path.display().to_string(),
        "lastIndexed": null,
    })
}
