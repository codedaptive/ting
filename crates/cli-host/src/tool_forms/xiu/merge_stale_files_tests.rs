// codechi:test zut
use super::merge_stale_files::merge_stale_files;
use serde_json::json;

#[test]
fn zut_merge_stale_files() {
    let stale = ["a.ts", "a.ts"].map(String::from);
    let merged = merge_stale_files(&stale, &json!({"staleFiles": ["a.ts", "c.ts"]}));
    assert_eq!(merged["staleFiles"], json!(["a.ts", "c.ts"]));
}
