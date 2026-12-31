use super::index_facts_json::index_facts_json;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn zut_index_facts_json_store_format() {
    for (recorded, expected) in [(Some(15), json!(15)), (Some(12), json!(12)), (None, Value::Null)] {
        let mut report = json!({});
        index_facts_json(&mut report, Path::new("/repo"), Path::new("/repo/.data"), None, recorded);
        assert_eq!(report["index"].get("storeFormat"), Some(&expected), "{recorded:?}");
        assert_eq!(report["index"]["currentStoreFormat"], 15, "{recorded:?}");
    }
}
