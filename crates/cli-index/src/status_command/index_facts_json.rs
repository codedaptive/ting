use serde_json::{json, Value};
use std::path::Path;

pub(super) fn index_facts_json(
    report: &mut Value,
    root: &Path,
    index_path: &Path,
    facts: Option<&::index::IndexBuildFacts>,
    store_format: Option<i32>,
) {
    report["initialized"] = json!(true);
    report["version"] = json!(env!("CARGO_PKG_VERSION"));
    report["projectPath"] = json!(root.display().to_string());
    report["indexPath"] = json!(index_path.display().to_string());
    report["index"] = json!({
        "builtWithVersion": facts.and_then(|f| f.built_with_version.as_deref()),
        "builtWithExtractionVersion": facts.and_then(|f| f.built_with_extraction_version),
        "currentExtractionVersion": ::extract_base::EXTRACTION_VERSION,
        "storeFormat": store_format,
        "currentStoreFormat": ::store::schema::STORE_SCHEMA_VERSION,
        "state": facts.and_then(|f| f.state).map(::index::index_state_value),
    });
}
