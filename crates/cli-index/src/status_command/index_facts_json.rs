use serde_json::{json, Value};
use std::path::Path;

pub(super) fn index_facts_json(
    report: &mut Value,
    root: &Path,
    index_path: &Path,
    facts: Option<&::index::IndexBuildFacts>,
) {
    report["initialized"] = json!(true);
    report["version"] = json!(env!("CARGO_PKG_VERSION"));
    report["projectPath"] = json!(root.display().to_string());
    report["indexPath"] = json!(index_path.display().to_string());
    if let Some(facts) = facts {
        report["index"] = json!({
            "builtWithVersion": facts.built_with_version,
            "builtWithExtractionVersion": facts.built_with_extraction_version,
            "currentExtractionVersion": ::extract_base::EXTRACTION_VERSION,
            "state": facts.state.map(::index::index_state_value),
        });
    }
}
