use super::incomplete_index::incomplete_index;
use std::path::Path;
use tool_support::completeness::completeness_json;

#[test]
fn incomplete_index_names_the_root() {
    assert_eq!(completeness_json(&incomplete_index(Path::new("/work"))), serde_json::json!({
        "complete": false, "reasons": [{"kind": "incomplete-index",
            "detail": "the index's last build or sync did not finish in /work, and a sync is finishing it"}]
    }));
}
